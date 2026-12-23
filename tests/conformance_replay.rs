// Import the command runner - Purpose: Replay every conformance case in process
use canonical_transform_atlas::command_line::command_line_run;
// Import the file system module - Purpose: Read cases and golden files
use std::fs;

// Define a constant called FIXED_DATE - Purpose: Make every date comparison repeatable
const FIXED_DATE: &str = "2026-12-23";

// Describe the derived traits of ConformanceCase - Purpose: Allow printing when a case fails
#[derive(Debug)]
// Define a structure called ConformanceCase - Purpose: Hold one line of cases.txt
struct ConformanceCase {
    // Define the field name - Purpose: Name the case and its golden file
    name: String,
    // Define the field expected_exit - Purpose: Hold the exit code the case must produce
    expected_exit: i32,
    // Define the field arguments - Purpose: Hold the command-line arguments
    arguments: Vec<String>,
}

// Define a function called load_cases - Purpose: Read cases.txt into structures
fn load_cases() -> Vec<ConformanceCase> {
    // Read the file text - Purpose: Get the case lines
    let text = fs::read_to_string("tests/conformance/cases.txt").expect("cases.txt must exist");
    // Return one case per non-empty line to the calling function, leaving out the not-built case when a cloud feature makes it untrue - Purpose: Give the tests their input
    text.lines().filter(|line| !line.trim().is_empty()).filter(|line| !(cfg!(any(feature = "google_cloud", feature = "amazon_web_services", feature = "microsoft_azure")) && line.starts_with("cloud_location_not_built|"))).map(|line| { let parts: Vec<&str> = line.splitn(3, '|').collect(); ConformanceCase { name: parts[0].to_string(), expected_exit: parts[1].parse().unwrap(), arguments: parts[2].split_whitespace().map(|word| word.to_string()).collect() } }).collect()
}

// Define a function called golden_path taking a case name - Purpose: Name the golden file of a case
fn golden_path(name: &str) -> String {
    // Return the path to the calling function - Purpose: Keep golden files in one folder
    format!("tests/conformance/golden/{}.txt", name)
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called every_case_matches_its_golden_file - Purpose: Prove byte-exact output and exit codes for every command and format
fn every_case_matches_its_golden_file() {
    // Read whether goldens should be rewritten - Purpose: Allow a reviewed refresh of expected output
    let update = std::env::var("UPDATE_GOLDEN").is_ok();
    // Loop block: For each case, repeat the following steps - Purpose: Check them all
    for case in load_cases() {
        // Run the command in process - Purpose: Get the real output
        let result = command_line_run(&case.arguments, FIXED_DATE);
        // Assert that the exit code is the expected one - Purpose: Prove the exit code rules
        assert_eq!(result.exit_code, case.expected_exit, "exit code of {}", case.name);
        // Conditional block: If goldens are being refreshed, then perform the following actions - Purpose: Write the new expected output
        if update {
            // Write the golden file - Purpose: Record the output for review
            fs::write(golden_path(&case.name), &result.document).unwrap();
        }
        // Read the golden file - Purpose: Compare byte for byte
        let golden = fs::read_to_string(golden_path(&case.name)).expect("golden file must exist");
        // Assert that the output equals the golden file - Purpose: Prove deterministic, byte-identical output
        assert_eq!(result.document, golden, "output of {}", case.name);
    }
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called repeated_runs_are_byte_identical - Purpose: Prove that the same input always gives the same bytes
fn repeated_runs_are_byte_identical() {
    // Loop block: For each case, repeat the following steps - Purpose: Run each one twice
    for case in load_cases() {
        // Run the command twice - Purpose: Compare two independent runs
        let (first, second) = (command_line_run(&case.arguments, FIXED_DATE), command_line_run(&case.arguments, FIXED_DATE));
        // Assert that the documents are equal - Purpose: Prove repeatability
        assert_eq!(first.document, second.document, "repeat of {}", case.name);
    }
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called json_outputs_validate_against_published_schemas - Purpose: Prove that every golden JSON document follows its published schema
fn json_outputs_validate_against_published_schemas() {
    // Create a counter variable called checked with initial value zero - Purpose: Make sure the loop really checked documents
    let mut checked = 0;
    // Loop block: For each case, repeat the following steps - Purpose: Pick its schema
    for case in load_cases() {
        // Conditional block: If the case does not print JSON, then perform the following actions - Purpose: Skip other formats
        if case.arguments.iter().any(|word| word == "--output_format") || case.arguments[0] == "schemas" {
            // Skip to the next iteration of the loop - Purpose: Leave non-JSON cases alone
            continue;
        }
        // Choose the schema name by exit code and command - Purpose: Errors use the envelope
        let schema_name = match (case.expected_exit, case.arguments[0].as_str()) { (2, _) | (3, _) | (1, "show") => "error_envelope", (_, "search") => "search_result", (_, "match") => "match_result", (_, "show") => "show_result", (_, "checklist") => "checklist_document", (_, "validate_references") | (_, "validate_atlas") => "validation_report", (_, "ownership_map") => "ownership_map", _ => continue };
        // Read the schema and the document - Purpose: Prepare validation
        let schema: serde_json::Value = serde_json::from_str(canonical_transform_atlas::schema_publication::schema_publication_get(schema_name).unwrap()).unwrap();
        // Parse the golden output - Purpose: Prepare the instance
        let instance: serde_json::Value = serde_json::from_str(&fs::read_to_string(golden_path(&case.name)).unwrap()).unwrap();
        // Compile the schema - Purpose: Build the validator
        let compiled = jsonschema::JSONSchema::compile(&schema).expect("schema compiles");
        // Assert that the document validates - Purpose: Prove the schema matches the output
        assert!(compiled.validate(&instance).is_ok(), "{} violates {}", case.name, schema_name);
        // Add one to the counter - Purpose: Count the check
        checked += 1;
    }
    // Assert that many documents were checked - Purpose: Guard against an empty loop
    assert!(checked >= 25, "only {} documents were checked", checked);
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called a_broken_document_fails_its_schema - Purpose: Prove that schema validation can fail
fn a_broken_document_fails_its_schema() {
    // Read the validation report schema - Purpose: Prepare validation
    let schema: serde_json::Value = serde_json::from_str(canonical_transform_atlas::schema_publication::schema_publication_get("validation_report").unwrap()).unwrap();
    // Compile the schema - Purpose: Build the validator
    let compiled = jsonschema::JSONSchema::compile(&schema).unwrap();
    // Assert that a document without a verdict fails - Purpose: Prove that required fields are enforced
    assert!(compiled.validate(&serde_json::json!({"schema_version": "1.0.0", "summary": {}, "findings": []})).is_err());
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called matching_finds_the_right_entry_in_the_top_three - Purpose: Measure the matching success criterion on the planned descriptions
fn matching_finds_the_right_entry_in_the_top_three() {
    // Read the descriptions file - Purpose: Get descriptions with their expected entries
    let text = fs::read_to_string("tests/conformance/matching_descriptions.txt").unwrap();
    // Create counters called hits and total - Purpose: Compute the rate
    let (mut hits, mut total) = (0, 0);
    // Loop block: For each description line, repeat the following steps - Purpose: Match each one
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        // Split the line into description and expected identifier - Purpose: Know the right answer
        let (description, expected) = line.split_once('|').unwrap();
        // Run the match command - Purpose: Get the answer
        let result = command_line_run(&["match".to_string(), "--atlas_location".to_string(), "starter_atlas".to_string(), "--description_text".to_string(), description.to_string()], FIXED_DATE);
        // Parse the answer - Purpose: Read the identifiers
        let document: serde_json::Value = serde_json::from_str(&result.document).unwrap();
        // Collect the best and alternates identifiers - Purpose: Check the top three
        let mut identifiers: Vec<String> = document["alternates"].as_array().unwrap().iter().map(|item| item["pattern_identifier"].as_str().unwrap().to_string()).collect();
        // Add the best identifier - Purpose: Include the first place
        identifiers.extend(document["best_match"]["pattern_identifier"].as_str().map(|text| text.to_string()));
        // Count the hit - Purpose: Measure the rate
        hits += identifiers.iter().any(|name| name == expected) as i32;
        // Count the description - Purpose: Measure the rate
        total += 1;
    }
    // Assert that at least nine in ten are found - Purpose: Hold the target of the Demonstration
    assert!(hits * 10 >= total * 9, "only {} of {} found", hits, total);
}
