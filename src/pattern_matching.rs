// Import the atlas types and the JSON macro - Purpose: Score entries and build result documents
use crate::atlas_model::{atlas_model_to_value, Atlas, AtlasEntry, ATLAS_SCHEMA_VERSION};
// Import the term splitter - Purpose: Turn descriptions and entry text into comparable words
use crate::text_normalization::text_normalization_split_into_terms;
// Import the JSON value type and macro - Purpose: Build result documents
use serde_json::{json, Value};

// Define a constant called NAME_WEIGHT - Purpose: Give the strongest weight to words found in the name or an alias
const NAME_WEIGHT: i64 = 30;
// Define a constant called PROBLEM_WEIGHT - Purpose: Give a middle weight to words found in the problem tags
const PROBLEM_WEIGHT: i64 = 20;
// Define a constant called SUMMARY_WEIGHT - Purpose: Give the lowest weight to words found in the summary or recommended tool
const SUMMARY_WEIGHT: i64 = 10;

// Describe the derived traits of TermMatch - Purpose: Allow copying and printing in tests
#[derive(Debug, Clone)]
// Define a structure called TermMatch - Purpose: Record which word matched in which field with which weight
pub struct TermMatch {
    // Define the field term - Purpose: Hold the matched word
    pub term: String,
    // Define the field field - Purpose: Hold the name of the entry field it was found in
    pub field: String,
    // Define the field weight - Purpose: Hold the weight it earned
    pub weight: i64,
}

// Describe the derived traits of EntryScore - Purpose: Allow copying and printing in tests
#[derive(Debug, Clone)]
// Define a structure called EntryScore - Purpose: Hold the score of one entry and the reasons for it
pub struct EntryScore {
    // Define the field score - Purpose: Hold the whole number from zero to one thousand
    pub score: i64,
    // Define the field matches - Purpose: Hold the matched words, for explanations
    pub matches: Vec<TermMatch>,
}

// Describe the derived traits of MatchOptions - Purpose: Allow copying and printing in tests
#[derive(Debug, Clone)]
// Define a structure called MatchOptions - Purpose: Gather the tunable numbers of the match command
pub struct MatchOptions {
    // Define the field threshold - Purpose: Hold the lowest score that counts as a match
    pub threshold: i64,
    // Define the field ambiguity_margin - Purpose: Hold the score gap below which two entries are called ambiguous
    pub ambiguity_margin: i64,
    // Define the field limit - Purpose: Hold the most entries to report, best plus alternates
    pub limit: usize,
}

// Describe the derived traits of SearchFilters - Purpose: Allow copying and printing in tests
#[derive(Debug, Clone, Default)]
// Define a structure called SearchFilters - Purpose: Gather the options of the search command
pub struct SearchFilters {
    // Define the field modality - Purpose: Hold the exact modality filter
    pub modality: Option<String>,
    // Define the field problem - Purpose: Hold the exact problem tag filter
    pub problem: Option<String>,
    // Define the field text - Purpose: Hold the ranking text
    pub text: Option<String>,
    // Define the field limit - Purpose: Hold the most results to return
    pub limit: usize,
    // Define the field include_deprecated - Purpose: Say whether retired entries are shown
    pub include_deprecated: bool,
}

// Define a function called pattern_matching_score_entry taking an entry and description terms - Purpose: Score how well an entry covers a description using whole numbers only
pub fn pattern_matching_score_entry(entry: &AtlasEntry, terms: &[String]) -> EntryScore {
    // Create a list variable called strong_terms from the name and aliases - Purpose: Hold the words that earn the highest weight
    let strong_terms = text_normalization_split_into_terms(&format!("{} {}", entry.name, entry.aliases.join(" ")));
    // Create a list variable called problem_terms from the problem tags - Purpose: Hold the words that earn the middle weight
    let problem_terms = text_normalization_split_into_terms(&entry.problem_tags.join(" "));
    // Create a list variable called weak_terms from the summary and recommended tool - Purpose: Hold the words that earn the lowest weight
    let weak_terms = text_normalization_split_into_terms(&format!("{} {}", entry.summary, entry.recommended_tool));
    // Create a list variable called matches with initial value empty list - Purpose: Collect the explained matches
    let mut matches: Vec<TermMatch> = Vec::new();
    // Loop block: For each term of the description, repeat the following steps - Purpose: Find the best field for every word
    for term in terms {
        // Create a pair variable called found with the field and weight of the best field containing the term - Purpose: Give each word only its strongest weight
        let found = if strong_terms.contains(term) { Some(("name_or_alias", NAME_WEIGHT)) } else if problem_terms.contains(term) { Some(("problem_tags", PROBLEM_WEIGHT)) } else if weak_terms.contains(term) { Some(("summary_or_recommended_tool", SUMMARY_WEIGHT)) } else { None };
        // Conditional block: If a field was found, then perform the following actions - Purpose: Record the explained match
        if let Some((field, weight)) = found {
            // Add the match to the end of matches - Purpose: Keep the reason for the score
            matches.push(TermMatch { term: term.clone(), field: field.to_string(), weight });
        }
    }
    // Create a number variable called total_weight with the sum of the weights - Purpose: Prepare the score arithmetic
    let total_weight: i64 = matches.iter().map(|found| found.weight).sum();
    // Create a number variable called score with the total weight times one thousand divided by thirty times the term count - Purpose: Scale to zero through one thousand without floating point
    let score = if terms.is_empty() { 0 } else { total_weight * 1000 / (NAME_WEIGHT * terms.len() as i64) };
    // Return the score and matches to the calling function - Purpose: Give callers the number and its explanation
    EntryScore { score, matches }
}

// Define a function called pattern_matching_rank taking an atlas, terms, and an include flag - Purpose: Score and order every eligible entry from best to worst
fn pattern_matching_rank<'a>(atlas: &'a Atlas, terms: &[String], include_retired: bool) -> Vec<(&'a AtlasEntry, EntryScore)> {
    // Create a list variable called ranked from every eligible entry with its score - Purpose: Prepare the ordering
    let mut ranked: Vec<(&AtlasEntry, EntryScore)> = atlas.entries.iter().filter(|entry| include_retired || entry.lifecycle_status == "approved").map(|entry| (entry, pattern_matching_score_entry(entry, terms))).collect();
    // Sort the list by score descending, then pattern identifier, then source path - Purpose: Break ties the same way on every machine
    ranked.sort_by(|left, right| right.1.score.cmp(&left.1.score).then_with(|| left.0.pattern_identifier.cmp(&right.0.pattern_identifier)).then_with(|| left.0.source_path.cmp(&right.0.source_path)));
    // Return the ranked list to the calling function - Purpose: Give search and match their ordering
    ranked
}

// Define a function called pattern_matching_explain taking matches - Purpose: Write the plain-English reason for a score
fn pattern_matching_explain(matches: &[TermMatch]) -> String {
    // Conditional block: If nothing matched, then perform the following actions - Purpose: Say so plainly
    if matches.is_empty() {
        // Return the no-overlap sentence to the calling function - Purpose: Never leave an explanation blank
        return "No word of the description appears in any approved pattern.".to_string();
    }
    // Create a list variable called lines with one sentence per matched word - Purpose: Name each word, its field, and its weight
    let lines: Vec<String> = matches.iter().map(|found| format!("The word {} was found in {} with weight {}.", found.term, found.field, found.weight)).collect();
    // Return the sentences joined by spaces to the calling function - Purpose: Give one readable explanation
    lines.join(" ")
}

// Define a function called pattern_matching_match_description taking an atlas, a description, and options - Purpose: Map a described setup to the closest approved entry with reasons
pub fn pattern_matching_match_description(atlas: &Atlas, description: &str, options: &MatchOptions) -> Value {
    // Create a list variable called terms from the description - Purpose: Compare words, not raw text
    let terms = text_normalization_split_into_terms(description);
    // Create a list variable called ranked with approved entries ordered by score - Purpose: Find the best and the alternates
    let ranked = pattern_matching_rank(atlas, &terms, false);
    // Conditional block: If there is no entry or the best score is below the threshold, then perform the following actions - Purpose: Report no_match instead of guessing
    if ranked.is_empty() || ranked[0].1.score < options.threshold {
        // Return the no_match document to the calling function - Purpose: Fail visibly when nothing fits
        return json!({"schema_version": ATLAS_SCHEMA_VERSION, "match_status": "no_match", "best_match": null, "alternates": [], "explanation": "No approved pattern scored at or above the match threshold."});
    }
    // Create a text variable called status with the value matched or ambiguous - Purpose: Warn when the second entry is nearly as good
    let status = if ranked.len() > 1 && ranked[0].1.score - ranked[1].1.score < options.ambiguity_margin { "ambiguous" } else { "matched" };
    // Create a list variable called alternates with up to limit minus one further entries - Purpose: Show the runners-up
    let alternates: Vec<Value> = ranked.iter().skip(1).take(options.limit.saturating_sub(1)).map(|(entry, scored)| json!({"pattern_identifier": entry.pattern_identifier, "name": entry.name, "score": scored.score})).collect();
    // Return the match document to the calling function - Purpose: Give the best entry with its risks and reasons
    json!({"schema_version": ATLAS_SCHEMA_VERSION, "match_status": status, "best_match": pattern_matching_best_value(ranked[0].0, &ranked[0].1), "alternates": alternates, "explanation": pattern_matching_explain(&ranked[0].1.matches)})
}

// Define a function called pattern_matching_best_value taking an entry and its score - Purpose: Build the best_match part of a match document
fn pattern_matching_best_value(entry: &AtlasEntry, scored: &EntryScore) -> Value {
    // Create a list variable called matched_terms as documents - Purpose: Show every matched word with its field and weight
    let matched_terms: Vec<Value> = scored.matches.iter().map(|found| json!({"term": found.term, "field": found.field, "weight": found.weight})).collect();
    // Return the best match document to the calling function - Purpose: Surface the skew risks and review questions next to the match
    json!({"pattern_identifier": entry.pattern_identifier, "name": entry.name, "modality": entry.modality, "owner_team": entry.owner_team, "recommended_tool": entry.recommended_tool, "score": scored.score, "matched_terms": matched_terms, "known_skew_risks": atlas_model_to_value(&entry.known_skew_risks), "review_questions": entry.review_questions})
}

// Define a function called pattern_matching_search_entries taking an atlas and filters - Purpose: Filter entries exactly and rank them by relevance
pub fn pattern_matching_search_entries(atlas: &Atlas, filters: &SearchFilters) -> Value {
    // Create a list variable called terms from the text filter - Purpose: Rank by words when text is given
    let terms = text_normalization_split_into_terms(filters.text.as_deref().unwrap_or(""));
    // Create a list variable called ranked with every eligible entry ordered by score - Purpose: Prepare the ordering before filtering
    let ranked = pattern_matching_rank(atlas, &terms, filters.include_deprecated);
    // Create a list variable called results from the entries that pass the exact filters - Purpose: Apply the modality and problem filters
    let results: Vec<Value> = ranked.iter().filter(|(entry, _)| filters.modality.as_ref().is_none_or(|wanted| &entry.modality == wanted) && filters.problem.as_ref().is_none_or(|wanted| entry.problem_tags.contains(wanted))).take(filters.limit).map(|(entry, scored)| pattern_matching_search_value(entry, scored, filters.text.is_some())).collect();
    // Return the search document to the calling function - Purpose: Give the search command its output
    json!({"schema_version": ATLAS_SCHEMA_VERSION, "query": {"modality": filters.modality, "problem": filters.problem, "text": filters.text, "limit": filters.limit, "include_deprecated": filters.include_deprecated}, "result_count": results.len(), "results": results})
}

// Define a function called pattern_matching_search_value taking an entry, its score, and a text flag - Purpose: Build one result row of a search document
fn pattern_matching_search_value(entry: &AtlasEntry, scored: &EntryScore, has_text: bool) -> Value {
    // Create a list variable called fields with the distinct matched field names, sorted - Purpose: Say where the text matched
    let mut fields: Vec<String> = scored.matches.iter().map(|found| found.field.clone()).collect();
    // Sort and deduplicate the field names - Purpose: Keep output stable and short
    fields.sort();
    // Remove repeated field names - Purpose: Keep output short
    fields.dedup();
    // Create a number variable called relevance that is one thousand when no text was given - Purpose: Give filter-only searches a constant score
    let relevance = if has_text { scored.score } else { 1000 };
    // Return the row to the calling function - Purpose: Provide the fields required by the Specification
    json!({"pattern_identifier": entry.pattern_identifier, "name": entry.name, "modality": entry.modality, "lifecycle_status": entry.lifecycle_status, "owner_team": entry.owner_team, "relevance_score": relevance, "matched_fields": fields, "summary": entry.summary, "recommended_tool": entry.recommended_tool, "known_skew_risk_count": entry.known_skew_risks.len()})
}
