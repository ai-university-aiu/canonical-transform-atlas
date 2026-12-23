// Import the atlas types - Purpose: Build small atlases in memory
use canonical_transform_atlas::atlas_model::{Atlas, AtlasEntry, AtlasManifest, ImplementationReference, Pipeline, ProjectManifest, SkewRisk, Team, TemplateItem, ChecklistTemplate, TransformReference, Waiver};
// Import the validator - Purpose: Test atlas rules
use canonical_transform_atlas::atlas_validation::atlas_validation_validate_atlas;
// Import the bundle functions - Purpose: Test hashing and parsing
use canonical_transform_atlas::bundle_compilation::{bundle_compilation_compile_bundle, bundle_compilation_parse_bundle};
// Import the checklist functions - Purpose: Test checklists
use canonical_transform_atlas::checklist_generation::{checklist_generation_build_checklist, checklist_generation_parse_modalities, checklist_generation_remove_duplicate_items};
// Import the date functions - Purpose: Test date arithmetic
use canonical_transform_atlas::date_arithmetic::{date_arithmetic_format, date_arithmetic_parse};
// Import the reference checker - Purpose: Test reference rules
use canonical_transform_atlas::deprecation_tracking::deprecation_tracking_check_manifest;
// Import the matching functions - Purpose: Test scoring
use canonical_transform_atlas::pattern_matching::{pattern_matching_match_description, pattern_matching_score_entry, MatchOptions};
// Import the text functions - Purpose: Test normalization
use canonical_transform_atlas::text_normalization::{text_normalization_split_into_terms, text_normalization_stem};
// Import the waiver functions - Purpose: Test waiver rules
use canonical_transform_atlas::waiver_handling::{waiver_handling_validate_waiver, WaiverStatus};
// Import the report renderers - Purpose: Test escaping
use canonical_transform_atlas::report_rendering::{report_rendering_html_escape, report_rendering_render};
// Import the JSON macro - Purpose: Build expected values
use serde_json::json;

// Define a function called sample_entry taking an identifier, a name, and a status - Purpose: Build a valid entry quickly
fn sample_entry(identifier: &str, name: &str, status: &str) -> AtlasEntry {
    // Return the entry to the calling function - Purpose: Give tests a valid base entry
    AtlasEntry { pattern_identifier: identifier.to_string(), name: name.to_string(), modality: "tabular".to_string(), summary: "Does a sample thing.".to_string(), aliases: vec!["sample alias".to_string()], problem_tags: vec!["missing_values".to_string()], owner_team: "team_a".to_string(), lifecycle_status: status.to_string(), canonical_implementation_reference: ImplementationReference { repository_location: "r".to_string(), version_tag: "v1".to_string(), commit_hash: "abcdef1".to_string() }, known_skew_risks: vec![SkewRisk { risk_identifier: "r1".to_string(), description: "Bad.".to_string(), severity: "high".to_string(), detection_hint: "Look.".to_string() }], recommended_tool: "tool".to_string(), review_questions: vec!["Question one?".to_string()], last_verified_on: "2026-12-01".to_string(), deprecated_on: if status == "deprecated" { Some("2026-09-01".to_string()) } else { None }, ..AtlasEntry::default() }
}

// Define a function called sample_atlas taking entries - Purpose: Wrap entries in an atlas with one team
fn sample_atlas(entries: Vec<AtlasEntry>) -> Atlas {
    // Return the atlas to the calling function - Purpose: Give tests a small atlas
    Atlas { manifest: AtlasManifest { atlas_name: "a".to_string(), atlas_version: "1".to_string(), teams: vec![Team { team_name: "team_a".to_string(), ..Team::default() }], ..AtlasManifest::default() }, entries, templates: Vec::new(), load_problems: Vec::new() }
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called terms_drop_fillers_punctuation_and_plurals - Purpose: Check the normalization table
fn terms_drop_fillers_punctuation_and_plurals() {
    // Assert the terms of a sample sentence - Purpose: Prove lowercase, punctuation, filler, and plural rules
    assert_eq!(text_normalization_split_into_terms("The Values, of the VALUES; and Dogs!"), vec!["value", "dog"]);
    // Assert that short words keep their final s - Purpose: Prove the length rule
    assert_eq!(text_normalization_stem("bus"), "bus");
    // Assert that accented letters survive - Purpose: Prove the stated non-English rule
    assert_eq!(text_normalization_split_into_terms("Café déjà"), vec!["café", "déjà"]);
    // Assert that an empty text gives no terms - Purpose: Prove the empty edge case
    assert!(text_normalization_split_into_terms("   ").is_empty());
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called score_equals_the_hand_calculated_number - Purpose: Check the scoring arithmetic exactly
fn score_equals_the_hand_calculated_number() {
    // Create an entry named Missing Value Imputation - Purpose: Provide a known name
    let entry = sample_entry("p", "Missing Value Imputation", "approved");
    // Score two words, one in the name and one in the problem tags - Purpose: Mix weights
    let scored = pattern_matching_score_entry(&entry, &["missing".to_string(), "unknownword".to_string()]);
    // Assert the score is thirty times one thousand divided by sixty - Purpose: Prove integer arithmetic: 30 * 1000 / (30 * 2) = 500
    assert_eq!(scored.score, 500);
    // Assert that exactly one word matched - Purpose: Prove explanations list only matches
    assert_eq!(scored.matches.len(), 1);
    // Assert the field and weight of the match - Purpose: Prove the explanation content
    assert_eq!((scored.matches[0].field.as_str(), scored.matches[0].weight), ("name_or_alias", 30));
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called ties_break_by_identifier_and_status_is_reported - Purpose: Check ordering, ambiguity, and no_match
fn ties_break_by_identifier_and_status_is_reported() {
    // Create two identical-scoring entries in reverse order - Purpose: Test the tie rule
    let atlas = sample_atlas(vec![sample_entry("b_entry", "Same Name", "approved"), sample_entry("a_entry", "Same Name", "approved")]);
    // Match a description that hits both equally - Purpose: Force a tie
    let result = pattern_matching_match_description(&atlas, "same name", &MatchOptions { threshold: 100, ambiguity_margin: 50, limit: 3 });
    // Assert that the alphabetically first entry wins - Purpose: Prove the tie rule
    assert_eq!(result["best_match"]["pattern_identifier"], "a_entry");
    // Assert that the status is ambiguous - Purpose: Prove the ambiguity rule
    assert_eq!(result["match_status"], "ambiguous");
    // Match an unrelated description - Purpose: Force no_match
    let none = pattern_matching_match_description(&atlas, "zebra", &MatchOptions { threshold: 100, ambiguity_margin: 50, limit: 3 });
    // Assert the no_match status - Purpose: Prove the threshold rule
    assert_eq!(none["match_status"], "no_match");
    // Assert that a deprecated entry is never matched - Purpose: Prove that retired patterns are not recommended
    let retired = sample_atlas(vec![sample_entry("old", "Same Name", "deprecated")]);
    // Match against the retired atlas - Purpose: Exercise the rule
    assert_eq!(pattern_matching_match_description(&retired, "same name", &MatchOptions { threshold: 1, ambiguity_margin: 1, limit: 3 })["match_status"], "no_match");
}

// Define a function called manifest_with taking pattern identifiers and a modality - Purpose: Build a one-pipeline manifest quickly
fn manifest_with(identifiers: &[&str], modality: &str, version: Option<&str>) -> ProjectManifest {
    // Return the manifest to the calling function - Purpose: Give tests a project
    ProjectManifest { project_name: "p".to_string(), pipelines: vec![Pipeline { pipeline_name: "pl".to_string(), modality: modality.to_string(), transforms: identifiers.iter().map(|name| TransformReference { transform_name: name.to_string(), pattern_identifier: name.to_string(), version_tag: version.map(|text| text.to_string()), description: String::new() }).collect() }], ..ProjectManifest::default() }
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called each_rule_fires_only_for_its_planted_fault - Purpose: Check reference rules one at a time
fn each_rule_fires_only_for_its_planted_fault() {
    // Build an atlas with approved, deprecated, and unapproved entries - Purpose: Provide every status
    let mut old = sample_entry("old", "Old", "deprecated");
    // Name a replacement - Purpose: Test the replacement message
    old.replacement_pattern_identifier = Some("good".to_string());
    // Create the atlas - Purpose: Combine entries
    let atlas = sample_atlas(vec![sample_entry("good", "Good", "approved"), old, sample_entry("never", "Never", "unapproved")]);
    // Check a clean manifest - Purpose: Expect no findings
    assert!(deprecation_tracking_check_manifest(&atlas, &manifest_with(&["good"], "tabular", Some("v1")), "m", "2026-12-23", false).is_empty());
    // Check a manifest with all three bad references plus a wrong modality - Purpose: Expect the matching rules
    let findings = deprecation_tracking_check_manifest(&atlas, &manifest_with(&["old", "never", "ghost"], "text", None), "m", "2026-12-23", false);
    // Collect the rule names - Purpose: Compare them
    let mut rules: Vec<String> = findings.iter().map(|finding| finding.rule_identifier.clone()).collect();
    // Sort the rule names - Purpose: Compare without order
    rules.sort();
    // Assert the exact rule list - Purpose: Prove each rule fires for its fault only
    assert_eq!(rules, vec!["reference_deprecated", "reference_missing", "reference_modality_mismatch", "reference_modality_mismatch", "reference_unapproved"]);
    // Assert that the deprecated finding names the replacement - Purpose: Prove the Should-have requirement
    assert!(findings.iter().any(|finding| finding.rule_identifier == "reference_deprecated" && finding.message.contains("good")));
    // Check a version mismatch in strict mode - Purpose: Prove the severity switch
    assert_eq!(deprecation_tracking_check_manifest(&atlas, &manifest_with(&["good"], "tabular", Some("v2")), "m", "2026-12-23", true)[0].severity, "error");
    // Check it in normal mode - Purpose: Prove the warning
    assert_eq!(deprecation_tracking_check_manifest(&atlas, &manifest_with(&["good"], "tabular", Some("v2")), "m", "2026-12-23", false)[0].severity, "warning");
}

// Define a function called waiver_for taking dates and an owner - Purpose: Build a deprecated-rule waiver quickly
fn waiver_for(created: &str, expires: &str, owner: &str) -> Waiver {
    // Return the waiver to the calling function - Purpose: Give tests a waiver
    Waiver { pattern_identifier: "old".to_string(), rule_identifier: "reference_deprecated".to_string(), pipeline_name: "pl".to_string(), owner: owner.to_string(), reason: "Because we need time.".to_string(), created_on: created.to_string(), expires_on: expires.to_string() }
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called waivers_follow_the_waiver_rules - Purpose: Check valid, expired, invalid, and boundary waivers
fn waivers_follow_the_waiver_rules() {
    // Read today as a day count - Purpose: Compare dates
    let today = date_arithmetic_parse("2026-12-23").unwrap();
    // Assert that a good waiver is valid - Purpose: Prove the happy path
    assert_eq!(waiver_handling_validate_waiver(&waiver_for("2026-12-01", "2027-01-15", "ann"), today, 90), WaiverStatus::Valid);
    // Assert that a waiver expiring today is still valid - Purpose: Prove the boundary edge case
    assert_eq!(waiver_handling_validate_waiver(&waiver_for("2026-12-01", "2026-12-23", "ann"), today, 90), WaiverStatus::Valid);
    // Assert that a waiver that expired yesterday is expired - Purpose: Prove the expiry rule
    assert_eq!(waiver_handling_validate_waiver(&waiver_for("2026-12-01", "2026-12-22", "ann"), today, 90), WaiverStatus::Expired);
    // Assert that a waiver without an owner is invalid - Purpose: Prove the owner rule
    assert!(matches!(waiver_handling_validate_waiver(&waiver_for("2026-12-01", "2027-01-15", ""), today, 90), WaiverStatus::Invalid(_)));
    // Assert that created after expiry is invalid - Purpose: Prove the order rule
    assert!(matches!(waiver_handling_validate_waiver(&waiver_for("2027-02-01", "2027-01-15", "ann"), today, 90), WaiverStatus::Invalid(_)));
    // Assert that a waiver longer than the maximum is invalid - Purpose: Prove the length rule
    assert!(matches!(waiver_handling_validate_waiver(&waiver_for("2026-12-01", "2027-06-15", "ann"), today, 90), WaiverStatus::Invalid(_)));
    // Assert that a waiver of reference_missing is invalid - Purpose: Prove that missing patterns can never be waived
    let mut missing = waiver_for("2026-12-01", "2027-01-15", "ann");
    // Change the rule - Purpose: Test the forbidden rule
    missing.rule_identifier = "reference_missing".to_string();
    // Assert invalid - Purpose: Prove the rule
    assert!(matches!(waiver_handling_validate_waiver(&missing, today, 90), WaiverStatus::Invalid(_)));
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called a_valid_waiver_marks_the_finding_but_an_expired_one_restores_it - Purpose: Check waiver application end to end
fn a_valid_waiver_marks_the_finding_but_an_expired_one_restores_it() {
    // Build the atlas with one deprecated entry - Purpose: Provide a finding to waive
    let atlas = sample_atlas(vec![sample_entry("old", "Old", "deprecated")]);
    // Build a manifest with a valid waiver - Purpose: Test waiving
    let mut manifest = manifest_with(&["old"], "tabular", None);
    // Add the waiver - Purpose: Cover the deprecated finding
    manifest.waivers = vec![waiver_for("2026-12-01", "2027-01-15", "ann")];
    // Check the manifest - Purpose: Get findings
    let findings = deprecation_tracking_check_manifest(&atlas, &manifest, "m", "2026-12-23", false);
    // Assert that the finding is waived with owner and expiry - Purpose: Prove the waived marking
    assert!(findings[0].waived && findings[0].waiver_owner.as_deref() == Some("ann") && findings[0].waiver_expires_on.as_deref() == Some("2027-01-15"));
    // Check later than the expiry - Purpose: Test the expiry
    let later = deprecation_tracking_check_manifest(&atlas, &manifest, "m", "2027-02-01", false);
    // Assert that the original finding is back as an unwaived error and the expiry is reported - Purpose: Prove the restoration
    assert!(later.iter().any(|finding| finding.rule_identifier == "reference_deprecated" && !finding.waived) && later.iter().any(|finding| finding.rule_identifier == "waiver_expired"));
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called planted_atlas_defects_give_their_rules - Purpose: Check the atlas validator
fn planted_atlas_defects_give_their_rules() {
    // Build an atlas with a duplicate, a stranger team, a missing replacement, and a loop - Purpose: Plant defects
    let mut stranger = sample_entry("stranger", "Stranger", "approved");
    // Set an unknown owner - Purpose: Plant the unknown team
    stranger.owner_team = "nobody".to_string();
    // Create a deprecated entry with a missing replacement - Purpose: Plant the dangling successor
    let mut dangling = sample_entry("dangling", "Dangling", "deprecated");
    // Name the missing replacement - Purpose: Plant the defect
    dangling.replacement_pattern_identifier = Some("nowhere".to_string());
    // Create the atlas - Purpose: Combine entries
    let atlas = sample_atlas(vec![sample_entry("same", "A", "approved"), sample_entry("same", "B", "approved"), stranger, dangling]);
    // Collect the rule names - Purpose: Compare them
    let rules: Vec<String> = atlas_validation_validate_atlas(&atlas).iter().map(|finding| finding.rule_identifier.clone()).collect();
    // Assert each rule is present - Purpose: Prove each defect is caught
    for expected in ["duplicate_pattern_identifier", "unknown_owner_team", "replacement_missing"] {
        // Assert the rule is present - Purpose: Prove detection
        assert!(rules.iter().any(|rule| rule == expected), "missing {}", expected);
    }
    // Assert that a clean atlas has no findings - Purpose: Prove no false alarms
    assert!(atlas_validation_validate_atlas(&sample_atlas(vec![sample_entry("fine", "Fine", "approved")])).is_empty());
    // Assert that an entry with every optional field missing is invalid but does not crash - Purpose: Prove the edge case
    assert!(!atlas_validation_validate_atlas(&sample_atlas(vec![AtlasEntry::default()])).is_empty());
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called checklists_differ_by_audience_and_remove_duplicates - Purpose: Check checklist generation
fn checklists_differ_by_audience_and_remove_duplicates() {
    // Create an atlas with two templates for two audiences - Purpose: Provide audience differences
    let mut atlas = sample_atlas(vec![sample_entry("good", "Good", "approved")]);
    // Define the template item shape - Purpose: Reuse it
    let item = |text: &str| TemplateItem { item_identifier: text.to_string(), text: text.to_string(), severity: "required".to_string(), applies_to_modalities: vec![] };
    // Add a reviewer template and a student template - Purpose: Give each audience its own items
    atlas.templates = vec![ChecklistTemplate { template_identifier: "r".to_string(), target_audience: "reviewer".to_string(), title: "R".to_string(), items: vec![item("Reviewer only?"), item("Question one?")] }, ChecklistTemplate { template_identifier: "s".to_string(), target_audience: "student".to_string(), title: "S".to_string(), items: vec![item("Student only?")] }];
    // Build both checklists - Purpose: Compare them
    let reviewer = checklist_generation_build_checklist(&atlas, &["tabular".to_string()], "reviewer", None).unwrap();
    // Build the student checklist - Purpose: Compare it
    let student = checklist_generation_build_checklist(&atlas, &["tabular".to_string()], "student", None).unwrap();
    // Assert that the reviewer duplicate of the entry question appears once - Purpose: Prove duplicate removal (3 items: reviewer only, question one, skew risk)
    assert_eq!(reviewer["item_count"], 3);
    // Assert that the student list differs - Purpose: Prove the audience rule
    assert_ne!(reviewer["sections"], student["sections"]);
    // Assert that a modality without entries is reported - Purpose: Prove the strict input
    assert_eq!(checklist_generation_build_checklist(&atlas, &["video".to_string()], "student", None).unwrap()["modalities_without_entries"], json!(["video"]));
    // Assert that an unknown audience is a usage error - Purpose: Prove validation
    assert!(checklist_generation_build_checklist(&atlas, &["tabular".to_string()], "pirate", None).is_err());
    // Assert the modality parser orders and validates - Purpose: Prove the fixed section order
    assert_eq!(checklist_generation_parse_modalities("video, tabular").unwrap(), vec!["tabular", "video"]);
    // Assert that a bad modality is rejected - Purpose: Prove validation
    assert!(checklist_generation_parse_modalities("smell").is_err());
    // Assert that duplicates differing in case and spacing collapse - Purpose: Prove the duplicate key rule
    assert_eq!(checklist_generation_remove_duplicate_items(vec![json!({"text": "A  b"}), json!({"text": "a B"})]).len(), 1);
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called dates_round_trip_and_reject_impossible_days - Purpose: Check date arithmetic
fn dates_round_trip_and_reject_impossible_days() {
    // Assert the epoch is day zero - Purpose: Prove the origin
    assert_eq!(date_arithmetic_parse("1970-01-01"), Some(0));
    // Assert that a known date formats back - Purpose: Prove the round trip
    assert_eq!(date_arithmetic_format(date_arithmetic_parse("2028-02-29").unwrap()), "2028-02-29");
    // Assert that February thirtieth is rejected - Purpose: Prove calendar checks
    assert_eq!(date_arithmetic_parse("2026-02-30"), None);
    // Assert that a non-leap year rejects February twenty-ninth - Purpose: Prove the leap rule
    assert_eq!(date_arithmetic_parse("2026-02-29"), None);
    // Assert that sloppy shapes are rejected - Purpose: Prove strictness
    assert_eq!(date_arithmetic_parse("2026-1-5"), None);
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called bundles_hash_the_same_and_detect_damage - Purpose: Check bundle compilation
fn bundles_hash_the_same_and_detect_damage() {
    // Create an atlas - Purpose: Provide content
    let atlas = sample_atlas(vec![sample_entry("b", "B", "approved"), sample_entry("a", "A", "approved")]);
    // Compile twice - Purpose: Prove repeatability
    let (first, second) = (bundle_compilation_compile_bundle(&atlas).unwrap(), bundle_compilation_compile_bundle(&atlas).unwrap());
    // Assert that the bundles are equal - Purpose: Prove determinism
    assert_eq!(first, second);
    // Assert that the bundle round trips into an atlas with two entries - Purpose: Prove loading
    assert_eq!(bundle_compilation_parse_bundle(first.to_string().as_bytes(), "b.json").unwrap().entries.len(), 2);
    // Damage the bundle - Purpose: Test the hash check
    let damaged = first.to_string().replace("\"A\"", "\"Z\"");
    // Assert that damage is detected - Purpose: Prove the hash check
    assert!(bundle_compilation_parse_bundle(damaged.as_bytes(), "b.json").is_err());
    // Assert that an atlas with errors refuses to compile - Purpose: Prove the gate
    assert!(bundle_compilation_compile_bundle(&sample_atlas(vec![AtlasEntry::default()])).is_err());
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called html_output_escapes_atlas_text - Purpose: Check that atlas text cannot inject scripts
fn html_output_escapes_atlas_text() {
    // Assert the escape of the dangerous characters - Purpose: Prove the helper
    assert_eq!(report_rendering_html_escape("<script>\"&'"), "&lt;script&gt;&quot;&amp;&#39;");
    // Render a document holding a script tag as HTML - Purpose: Prove the whole page is safe
    let page = report_rendering_render(&json!({"summary": "<script>alert(1)</script>"}), "html").unwrap();
    // Assert that no raw script tag remains - Purpose: Prove escaping end to end
    assert!(!page.contains("<script>") && page.contains("&lt;script&gt;"));
    // Assert that an unknown format is a usage error - Purpose: Prove format validation
    assert!(report_rendering_render(&json!({}), "pdf").is_err());
}
