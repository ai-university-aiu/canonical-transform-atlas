// Import the atlas types - Purpose: Check every entry and the manifest
use crate::atlas_model::{atlas_model_find_entry, atlas_model_new_finding, Atlas, AtlasEntry, Finding, ATLAS_MODALITIES};
// Import the date parser - Purpose: Check date fields
use crate::date_arithmetic::date_arithmetic_parse;

// Define a function called atlas_validation_is_snake_case taking a text - Purpose: Check that a text is lowercase snake_case words
fn atlas_validation_is_snake_case(text: &str) -> bool {
    // Return whether the text is non-empty and holds only lowercase letters, digits, and single underscores to the calling function - Purpose: Enforce identifier style
    !text.is_empty() && text.chars().all(|letter| letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == '_') && !text.starts_with('_') && !text.ends_with('_') && !text.contains("__")
}

// Define a function called atlas_validation_entry_problems taking an entry - Purpose: List every way an entry breaks the entry schema
pub fn atlas_validation_entry_problems(entry: &AtlasEntry) -> Vec<String> {
    // Create a list variable called problems with initial value empty list - Purpose: Collect the problems
    let mut problems: Vec<String> = Vec::new();
    // Create a list of checks as pairs of a failing condition and its message - Purpose: Keep the rules in one readable table
    let checks: Vec<(bool, &str)> = vec![
        // Check that pattern_identifier is snake_case - Purpose: Require a snake_case identifier so references are predictable
        (!atlas_validation_is_snake_case(&entry.pattern_identifier), "pattern_identifier must be lowercase snake_case words"),
        // Check that name is present - Purpose: Require a human title
        (entry.name.trim().is_empty(), "name is required"),
        // Check that modality is one of the five kinds - Purpose: Restrict modality to the five known kinds
        (!ATLAS_MODALITIES.contains(&entry.modality.as_str()), "modality must be tabular, text, audio, image, or video"),
        // Check that summary is present - Purpose: Require a plain-language summary
        (entry.summary.trim().is_empty(), "summary is required"),
        // Check that problem_tags are present and snake_case - Purpose: Require problem tags in snake_case so search filters work
        (entry.problem_tags.is_empty() || !entry.problem_tags.iter().all(|tag| atlas_validation_is_snake_case(tag)), "problem_tags must be a non-empty list of snake_case words"),
        // Check that owner_team is present - Purpose: Require an owner so ownership is never unknown
        (entry.owner_team.trim().is_empty(), "owner_team is required"),
        // Check that lifecycle_status is one of three values - Purpose: Restrict the lifecycle status to its three values
        (!["approved", "deprecated", "unapproved"].contains(&entry.lifecycle_status.as_str()), "lifecycle_status must be approved, deprecated, or unapproved"),
        // Check that a deprecated entry has a valid deprecated_on date - Purpose: Require a deprecation date for deprecated entries
        (entry.lifecycle_status == "deprecated" && entry.deprecated_on.as_deref().and_then(date_arithmetic_parse).is_none(), "deprecated_on must be a valid date when the status is deprecated"),
        // Check that the implementation reference is complete - Purpose: Require the exact code reference so versions can be verified
        (entry.canonical_implementation_reference.repository_location.is_empty() || entry.canonical_implementation_reference.version_tag.is_empty() || entry.canonical_implementation_reference.commit_hash.is_empty(), "canonical_implementation_reference needs repository_location, version_tag, and commit_hash"),
        // Check that recommended_tool is present - Purpose: Require a recommended tool so the pattern is actionable
        (entry.recommended_tool.trim().is_empty(), "recommended_tool is required"),
        // Check that review_questions is not empty - Purpose: Require at least one reviewer question
        (entry.review_questions.is_empty(), "review_questions needs at least one question"),
        // Check that last_verified_on is a valid date - Purpose: Require a verification date so staleness can be measured
        (date_arithmetic_parse(&entry.last_verified_on).is_none(), "last_verified_on must be a valid date"),
        // Check that every skew risk has an identifier and severity - Purpose: Require valid skew risk severities so risks can be ranked
        (entry.known_skew_risks.iter().any(|risk| !["low", "medium", "high"].contains(&risk.severity.as_str()) || risk.risk_identifier.is_empty()), "each skew risk needs a risk_identifier and a severity of low, medium, or high"),
    ];
    // Loop block: For each failing check, repeat the following steps - Purpose: Record its message
    for (failed, message) in checks {
        // Conditional block: If the check failed, then perform the following actions - Purpose: Keep only real problems
        if failed {
            // Add the message to problems - Purpose: Report it
            problems.push(message.to_string());
        }
    }
    // Return the problems to the calling function - Purpose: Give the validator its list
    problems
}

// Define a function called atlas_validation_finding taking a rule, message, location, and pattern - Purpose: Build an atlas validation finding
fn atlas_validation_finding(rule: &str, message: &str, location: &str, pattern: &str) -> Finding {
    // Create a finding with the rule and message - Purpose: Start the finding
    let mut finding = atlas_model_new_finding(rule, "error", message, "Correct the atlas file through a reviewed edit.");
    // Set the location of the finding - Purpose: Point at the file
    finding.location = location.to_string();
    // Set the pattern identifier of the finding - Purpose: Say which entry is meant
    finding.pattern_identifier = pattern.to_string();
    // Return the finding to the calling function - Purpose: Give the caller the finished finding
    finding
}

// Define a function called atlas_validation_replacement_cycle taking an atlas and an entry - Purpose: Detect a replacement chain that loops back on itself without hanging
fn atlas_validation_replacement_cycle(atlas: &Atlas, entry: &AtlasEntry) -> bool {
    // Create a list variable called visited with the starting identifier - Purpose: Remember the chain so far
    let mut visited: Vec<String> = vec![entry.pattern_identifier.clone()];
    // Create a variable called current with the entry - Purpose: Walk the chain
    let mut current = entry;
    // Loop block: While the current entry names a replacement that exists, repeat the following steps - Purpose: Follow the chain, bounded by its length
    while let Some(next) = current.replacement_pattern_identifier.as_deref().and_then(|name| atlas_model_find_entry(atlas, name)) {
        // Conditional block: If the next identifier was already visited, then perform the following actions - Purpose: Report the loop
        if visited.contains(&next.pattern_identifier) {
            // Return true to the calling function - Purpose: Signal the cycle
            return true;
        }
        // Add the next identifier to visited - Purpose: Remember it
        visited.push(next.pattern_identifier.clone());
        // Set current to the next entry - Purpose: Continue walking
        current = next;
    }
    // Return false to the calling function - Purpose: Signal no cycle
    false
}

// Define a function called atlas_validation_validate_atlas taking an atlas - Purpose: Check the atlas itself and return every finding
pub fn atlas_validation_validate_atlas(atlas: &Atlas) -> Vec<Finding> {
    // Create a list variable called findings from the files that could not be read - Purpose: Report unreadable entries as entry_invalid
    let mut findings: Vec<Finding> = atlas.load_problems.iter().map(|problem| atlas_validation_finding("entry_invalid", problem, problem.split(':').next().unwrap_or(""), "")).collect();
    // Conditional block: If the atlas manifest lacks a name, version, or any team, then perform the following actions - Purpose: Report an unusable manifest
    if atlas.manifest.atlas_name.is_empty() || atlas.manifest.atlas_version.is_empty() || atlas.manifest.teams.is_empty() {
        // Add the atlas_manifest_invalid finding - Purpose: Report it
        findings.push(atlas_validation_finding("atlas_manifest_invalid", "atlas.yaml needs atlas_name, atlas_version, and at least one team.", "atlas.yaml", ""));
    }
    // Create a list variable called seen with initial value empty list - Purpose: Detect repeated identifiers
    let mut seen: Vec<&str> = Vec::new();
    // Loop block: For each entry, repeat the following steps - Purpose: Apply every entry rule
    for entry in &atlas.entries {
        // Add one entry_invalid finding per schema problem - Purpose: Report each problem
        findings.extend(atlas_validation_entry_problems(entry).iter().map(|problem| atlas_validation_finding("entry_invalid", problem, &entry.source_path, &entry.pattern_identifier)));
        // Conditional block: If the identifier was seen before, then perform the following actions - Purpose: Report the duplicate
        if seen.contains(&entry.pattern_identifier.as_str()) {
            // Add the duplicate_pattern_identifier finding - Purpose: Report it
            findings.push(atlas_validation_finding("duplicate_pattern_identifier", "The pattern_identifier is used by more than one entry.", &entry.source_path, &entry.pattern_identifier));
        }
        // Add the identifier to seen - Purpose: Remember it
        seen.push(&entry.pattern_identifier);
        // Add the ownership and replacement findings - Purpose: Apply the cross-entry rules
        findings.extend(atlas_validation_relationship_findings(atlas, entry));
    }
    // Sort the findings - Purpose: Keep output repeatable
    crate::atlas_model::atlas_model_sort_findings(&mut findings);
    // Return the findings to the calling function - Purpose: Give the validator its result
    findings
}

// Define a function called atlas_validation_relationship_findings taking an atlas and an entry - Purpose: Check owner team and replacement rules for one entry
fn atlas_validation_relationship_findings(atlas: &Atlas, entry: &AtlasEntry) -> Vec<Finding> {
    // Create a list variable called findings with initial value empty list - Purpose: Collect the problems
    let mut findings: Vec<Finding> = Vec::new();
    // Conditional block: If the owner team is not a team of the atlas manifest, then perform the following actions - Purpose: Insist that every owner is a known team
    if !entry.owner_team.is_empty() && !atlas.manifest.teams.iter().any(|team| team.team_name == entry.owner_team) {
        // Add the unknown_owner_team finding - Purpose: Report it
        findings.push(atlas_validation_finding("unknown_owner_team", &format!("The owner team {} is not listed in atlas.yaml.", entry.owner_team), &entry.source_path, &entry.pattern_identifier));
    }
    // Create a text variable called replacement from the optional replacement - Purpose: Check the successor
    let replacement = entry.replacement_pattern_identifier.clone().unwrap_or_default();
    // Conditional block: If a replacement is named but not in the atlas, then perform the following actions - Purpose: Catch dangling successors
    if !replacement.is_empty() && atlas_model_find_entry(atlas, &replacement).is_none() {
        // Add the replacement_missing finding - Purpose: Report it
        findings.push(atlas_validation_finding("replacement_missing", &format!("The replacement pattern {} is not in the atlas.", replacement), &entry.source_path, &entry.pattern_identifier));
    }
    // Conditional block: If the replacement chain loops, then perform the following actions - Purpose: Report loops instead of hanging
    if atlas_validation_replacement_cycle(atlas, entry) {
        // Add the replacement_cycle finding - Purpose: Report it
        findings.push(atlas_validation_finding("replacement_cycle", "The replacement chain loops back on itself.", &entry.source_path, &entry.pattern_identifier));
    }
    // Return the findings to the calling function - Purpose: Give the validator its list
    findings
}
