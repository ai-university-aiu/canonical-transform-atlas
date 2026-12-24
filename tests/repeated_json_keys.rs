// Import the atlas loader - Purpose: Test the bundle entry point through a location the way the commands reach it
use canonical_transform_atlas::atlas_loading::atlas_loading_load_atlas;
// Import the bundle reader - Purpose: Test the one entry point that reads JSON with the JSON library
use canonical_transform_atlas::bundle_compilation::bundle_compilation_parse_bundle;
// Import the command runner - Purpose: Test exit codes and absence of partial output through the real command line
use canonical_transform_atlas::command_line::command_line_run;
// Import the error types - Purpose: Check the error category and exit code
use canonical_transform_atlas::error_model::{error_model_exit_code, error_model_new, AtlasResult, ErrorKind};
// Import the manifest reader - Purpose: Confirm that JSON read through the YAML reader is already covered
use canonical_transform_atlas::manifest_loading::manifest_loading_parse;
// Import the checker under test - Purpose: Test the single place where the rule lives
use canonical_transform_atlas::repeated_json_key_checking::repeated_json_key_checking_find;
// Import the safe parser - Purpose: Confirm the YAML reader refuses repeated keys written as JSON
use canonical_transform_atlas::safe_parsing::safe_parsing_parse_yaml;
// Import the storage trait - Purpose: Fake a cloud location read without any cloud
use canonical_transform_atlas::storage_adapter::StorageAdapter;
// Import the generic value type - Purpose: Compare parsed values
use serde_json::Value;
// Import the map type - Purpose: Hold fake files
use std::collections::BTreeMap;

// Define a function called bundle_text - Purpose: Read the recorded starter bundle used as a realistic valid document
fn bundle_text() -> String {
    // Return the file text to the calling function - Purpose: Give tests a valid bundle
    std::fs::read_to_string("tests/conformance/starter_atlas_bundle.json").unwrap()
}

// Define a function called inject_after taking a marker and extra text - Purpose: Put extra members right after the first occurrence of a marker in the valid bundle
fn inject_after(marker: &str, extra: &str) -> String {
    // Read the bundle - Purpose: Start from a valid document
    let text = bundle_text();
    // Find the marker - Purpose: Know where to insert
    let at = text.find(marker).expect("marker present") + marker.len();
    // Return the new text to the calling function - Purpose: Give the test its document
    format!("{}{}{}", &text[..at], extra, &text[at..])
}

// Define a function called refusal_of taking bytes - Purpose: Run the bundle reader on a document that must be refused and return the message
fn refusal_of(text: &str) -> String {
    // Read the bundle - Purpose: Capture the refusal
    let failure = bundle_compilation_parse_bundle(text.as_bytes(), "bundle.json").expect_err("The document should have been refused");
    // Assert the existing category and exit code for malformed input - Purpose: Prove the refusal is reported like the other bundle refusals
    assert_eq!((error_model_exit_code(&failure), failure.code.as_str()), (2, "schema_violation"));
    // Return the message to the calling function - Purpose: Let tests check what it names
    failure.message
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called the_checker_refuses_a_repeated_key_at_the_top_level_and_gives_line_and_column - Purpose: Prove the simplest case and the position report
fn the_checker_refuses_a_repeated_key_at_the_top_level_and_gives_line_and_column() {
    // Check a small document - Purpose: Capture the message
    let message = repeated_json_key_checking_find(b"{\n  \"name\": \"one\",\n  \"name\": \"three\"\n}").expect("refused");
    // Check the key is named - Purpose: Prove the message names the key
    assert!(message.contains("repeated key: name"), "{}", message);
    // Check the position is given - Purpose: Prove line and column are reported
    assert!(message.contains("line 3") && message.contains("column"), "{}", message);
    // Check no value text leaks - Purpose: Prove only the key is printed
    assert!(!message.contains("one") && !message.contains("three"), "{}", message);
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called the_checker_refuses_nested_and_array_repeats_and_escaped_equal_keys - Purpose: Prove every nesting level is walked and keys compare as decoded text
fn the_checker_refuses_nested_and_array_repeats_and_escaped_equal_keys() {
    // Repeat inside a nested object - Purpose: Prove nesting
    assert!(repeated_json_key_checking_find(br#"{"a": {"b": {"c": 1, "c": 2}}}"#).unwrap().contains("repeated key: c"));
    // Repeat inside an object inside an array - Purpose: Prove arrays are walked
    assert!(repeated_json_key_checking_find(br#"{"list": [1, {"k": 1}, [{"id": 1, "id": 2}]]}"#).unwrap().contains("repeated key: id"));
    // Repeat written once plainly and once with a unicode escape - Purpose: Prove decoded comparison
    assert!(repeated_json_key_checking_find(br#"{"a": 1, "\u0061": 2}"#).unwrap().contains("repeated key: a"));
    // Repeat with an escaped slash - Purpose: Prove other escapes also decode
    assert!(repeated_json_key_checking_find(br#"{"a/b": 1, "a\/b": 2}"#).is_some());
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called the_checker_accepts_the_same_key_in_different_objects_and_passes_malformed_text_through - Purpose: Prove only repeats inside one object are refused and that malformed text is left to the existing parser
fn the_checker_accepts_the_same_key_in_different_objects_and_passes_malformed_text_through() {
    // Same key in sibling objects, nested objects and array items - Purpose: Prove separate key sets
    assert!(repeated_json_key_checking_find(br#"{"a": {"a": {"a": 1}}, "list": [{"a": 1}, {"a": 2}]}"#).is_none());
    // Empty and scalar documents - Purpose: Prove nothing to check is fine
    assert!(repeated_json_key_checking_find(b"{}").is_none() && repeated_json_key_checking_find(b"[]").is_none() && repeated_json_key_checking_find(b"7").is_none());
    // Malformed documents - Purpose: Prove the checker returns nothing and lets the real parser report
    for malformed in [&b"{\"a\": "[..], b"{\"a\" 1}", b"", b"\xff\xfe", b"{\"a\": 1} trailing", b"{\"a\": 1,}"] {
        // Check this one - Purpose: Prove it passes through
        assert!(repeated_json_key_checking_find(malformed).is_none(), "{:?}", malformed);
    }
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called deeply_nested_input_does_not_overflow_the_checker - Purpose: Prove hostile nesting is passed through instead of crashing
fn deeply_nested_input_does_not_overflow_the_checker() {
    // Build nesting far beyond the library limit - Purpose: Try to exhaust the stack
    let text = format!("{}{}", "[".repeat(100_000), "]".repeat(100_000));
    // Check it - Purpose: Prove it returns without a repeat finding
    assert!(repeated_json_key_checking_find(text.as_bytes()).is_none());
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called the_bundle_reader_refuses_a_repeated_key_at_the_top_level - Purpose: Prove the bundle entry point refuses a top level repeat
fn the_bundle_reader_refuses_a_repeated_key_at_the_top_level() {
    // Add a second schema_version member - Purpose: Repeat a top level key
    let message = refusal_of(&inject_after("{", "\"schema_version\": \"9\","));
    // Check the key and position are named - Purpose: Prove the message
    assert!(message.contains("repeated key: schema_version") && message.contains("line") && message.contains("column"), "{}", message);
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called the_bundle_reader_refuses_repeats_in_nested_objects_and_array_items - Purpose: Prove nested and array repeats in a bundle are refused
fn the_bundle_reader_refuses_repeats_in_nested_objects_and_array_items() {
    // Repeat inside the manifest object - Purpose: Prove a nested object
    assert!(refusal_of(&inject_after("\"atlas_manifest\": {", "\"atlas_name\": \"x\",")).contains("repeated key: atlas_name"));
    // Repeat inside the first object of the entries array - Purpose: Prove an object inside an array
    let text = bundle_text();
    // Find the first entry object - Purpose: Know where it starts
    let start = text.find("\"entries\": [").unwrap();
    // Find its opening brace - Purpose: Insert right inside it
    let brace = text[start..].find('{').unwrap() + start + 1;
    // Build the document - Purpose: Repeat a key in the array item
    let doc = format!("{}\"pattern_identifier\": \"x\",\"pattern_identifier\": \"y\",{}", &text[..brace], &text[brace..]);
    // Check the refusal - Purpose: Prove it names the key
    assert!(refusal_of(&doc).contains("repeated key: pattern_identifier"));
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called the_bundle_reader_refuses_an_escaped_equal_key_pair - Purpose: Prove decoded comparison at the entry point
fn the_bundle_reader_refuses_an_escaped_equal_key_pair() {
    // Add a key and its unicode escaped twin - Purpose: Repeat a key in disguise
    let message = refusal_of(&inject_after("{", "\"zz\": 1, \"\\u007az\": 2,"));
    // Check the decoded key is named - Purpose: Prove the repeat was found
    assert!(message.contains("repeated key: zz"), "{}", message);
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called a_valid_bundle_is_accepted_and_keys_may_repeat_across_objects - Purpose: Prove the recorded bundle reads as before although many objects share key names
fn a_valid_bundle_is_accepted_and_keys_may_repeat_across_objects() {
    // Read the bundle - Purpose: Get the atlas
    let atlas = bundle_compilation_parse_bundle(bundle_text().as_bytes(), "bundle.json").expect("valid bundle");
    // Check content was read - Purpose: Prove the data came through
    assert!(!atlas.entries.is_empty() && !atlas.manifest.atlas_name.is_empty());
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called malformed_bundles_keep_their_original_error_text - Purpose: Prove malformed input reports exactly what it reported before
fn malformed_bundles_keep_their_original_error_text() {
    // Choose a malformed text - Purpose: Break the JSON
    let text = "{\"a\": 1, \"b\": ";
    // Compute the library error the old code would have shown - Purpose: Know the expected text
    let expected = format!("The bundle is not valid JSON: {}", serde_json::from_slice::<Value>(text.as_bytes()).unwrap_err());
    // Read the bundle - Purpose: Get the actual text
    assert_eq!(refusal_of(text), expected);
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called a_bundle_with_a_wrong_hash_still_reports_the_hash_problem - Purpose: Prove schema-invalid input keeps its original message
fn a_bundle_with_a_wrong_hash_still_reports_the_hash_problem() {
    // Read a bundle whose content differs from its hash - Purpose: Trigger the old refusal
    let message = refusal_of(&bundle_text().replace("starter_atlas", "starter_atlaz"));
    // Check the old wording - Purpose: Prove unchanged
    assert!(message.contains("bundle_hash does not match"), "{}", message);
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called json_read_through_the_yaml_reader_is_already_refused - Purpose: Confirm the second JSON entry point (manifests, atlas files, entries, templates) with line, column and escapes
fn json_read_through_the_yaml_reader_is_already_refused() {
    // Repeat at the top level - Purpose: Prove the plain case
    let top = safe_parsing_parse_yaml::<Value>(b"{\n \"a\": 1,\n \"a\": 2}", "m.json").unwrap_err().message;
    // Check the message - Purpose: Prove key and line
    assert!(top.contains("repeated key: a") && top.contains("line"), "{}", top);
    // Repeat inside an object in an array - Purpose: Prove nesting
    assert!(safe_parsing_parse_yaml::<Value>(br#"{"l": [{"k": 1, "k": 2}]}"#, "m.json").is_err());
    // Repeat in escaped form - Purpose: Prove decoded comparison
    assert!(safe_parsing_parse_yaml::<Value>(br#"{"a": 1, "\u0061": 2}"#, "m.json").is_err());
    // Same key in different objects - Purpose: Prove acceptance
    assert!(safe_parsing_parse_yaml::<Value>(br#"{"a": {"a": 1}, "l": [{"a": 1}, {"a": 2}]}"#, "m.json").is_ok());
    // Manifest entry point with the JSON repeated - Purpose: Prove the manifest reader refuses it
    assert!(manifest_loading_parse(b"{\"project_name\": \"a\", \"project_name\": \"b\"}", "m.json").is_err());
}

// Describe the derived traits of FakeStore - Purpose: Allow empty creation
#[derive(Default)]
// Define a structure called FakeStore - Purpose: Stand in for a cloud location so the bundle read can be tested offline
struct FakeStore {
    // Define the field files - Purpose: Hold the fake files by path
    files: BTreeMap<String, Vec<u8>>,
}

// Describe the storage trait for the fake - Purpose: Let the loader read from it
impl StorageAdapter for FakeStore {
    // Define the read operation - Purpose: Return fake bytes
    fn read_file(&self, location: &str) -> AtlasResult<Vec<u8>> {
        // Return the bytes or a storage error to the calling function - Purpose: Behave like a store
        self.files.get(location).cloned().ok_or_else(|| error_model_new(ErrorKind::Storage, "missing", "missing", "none", location))
    }
    // Define the list operation - Purpose: Return sorted matching paths
    fn list_files(&self, location: &str) -> AtlasResult<Vec<String>> {
        // Return the paths under the location to the calling function - Purpose: Behave like a store
        Ok(self.files.keys().filter(|path| path.starts_with(&format!("{}/", location))).cloned().collect())
    }
    // Define the write operation - Purpose: Accept and ignore writes
    fn write_file(&self, _location: &str, _bytes: &[u8]) -> AtlasResult<()> {
        // Return success to the calling function - Purpose: Satisfy the trait
        Ok(())
    }
    // Define the existence check - Purpose: Answer from the fake files
    fn file_exists(&self, location: &str) -> bool {
        // Return whether the file is present to the calling function - Purpose: Behave like a store
        self.files.contains_key(location)
    }
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called a_repeated_key_bundle_is_refused_through_a_simulated_cloud_location - Purpose: Prove the bundle entry point offline through a fake store, and that the clean bundle loads
fn a_repeated_key_bundle_is_refused_through_a_simulated_cloud_location() {
    // Create the store with a bad bundle - Purpose: Set up the refusal
    let mut store = FakeStore::default();
    // Insert the bad bundle - Purpose: Repeat a key
    store.files.insert("gs://bucket/atlas.json".to_string(), inject_after("{", "\"schema_version\": \"9\",").into_bytes());
    // Load it - Purpose: Get the refusal
    let failure = atlas_loading_load_atlas(&store, "gs://bucket/atlas.json").expect_err("must be refused");
    // Check name, location and exit code - Purpose: Prove the existing reporting
    assert!(failure.message.contains("schema_version") && failure.location == "gs://bucket/atlas.json" && error_model_exit_code(&failure) == 2, "{:?}", failure);
    // Replace the bundle by the valid one - Purpose: Prove acceptance through the same path
    store.files.insert("gs://bucket/atlas.json".to_string(), bundle_text().into_bytes());
    // Load it - Purpose: Prove it loads
    assert!(atlas_loading_load_atlas(&store, "gs://bucket/atlas.json").is_ok());
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called the_command_line_refuses_a_repeated_key_bundle_with_exit_code_two_and_no_results - Purpose: Prove the existing exit code and no partial output through the real command
fn the_command_line_refuses_a_repeated_key_bundle_with_exit_code_two_and_no_results() {
    // Create a temporary folder - Purpose: Hold the bad bundle
    let folder = tempfile::tempdir().unwrap();
    // Name the bundle path - Purpose: Pass it to the command
    let path = folder.path().join("bundle.json");
    // Write the bad bundle - Purpose: Set up the refusal
    std::fs::write(&path, inject_after("{", "\"schema_version\": \"9\",")).unwrap();
    // Build the arguments - Purpose: Run a read command
    let arguments: Vec<String> = ["search", "--atlas_location", path.to_str().unwrap()].iter().map(|word| word.to_string()).collect();
    // Run the command - Purpose: Get the real result
    let result = command_line_run(&arguments, "2026-12-23");
    // Check the exit code - Purpose: Prove the malformed input code
    assert_eq!(result.exit_code, 2);
    // Check the key is named and nothing partial is printed - Purpose: Prove no results
    assert!(result.document.contains("repeated key: schema_version") && !result.document.contains("\"results\""), "{}", result.document);
}

// Declare the property tests - Purpose: Run the property over many random documents
proptest::proptest! {
    // Mark the next function as a test - Purpose: Let the test harness discover and run it
    #[test]
    // Define a property called any_distinct_key_document_passes_and_parses_as_before - Purpose: Prove valid documents with distinct keys pass the checker and read to the same value
    fn any_distinct_key_document_passes_and_parses_as_before(value in json_value()) {
        // Write the value compactly and prettily - Purpose: Cover both layouts
        for text in [serde_json::to_string(&value).unwrap(), serde_json::to_string_pretty(&value).unwrap()] {
            // Check the checker passes - Purpose: Prove no false refusal
            proptest::prop_assert!(repeated_json_key_checking_find(text.as_bytes()).is_none());
            // Parse again - Purpose: Prove the value is the same as the plain library gives
            proptest::prop_assert_eq!(serde_json::from_str::<Value>(&text).unwrap(), value.clone());
        }
    }
}

// Import the strategy trait - Purpose: Use combinators in the generator
use proptest::prelude::Strategy;

// Define a function called json_value - Purpose: Generate random JSON values whose objects have distinct keys by construction
fn json_value() -> impl Strategy<Value = Value> {
    // Build leaves - Purpose: Cover every scalar kind
    let leaf = proptest::prop_oneof![proptest::strategy::Just(Value::Null), proptest::prelude::any::<bool>().prop_map(Value::from), proptest::prelude::any::<i32>().prop_map(Value::from), "[a-z\\\\\"\u{e9} ]{0,6}".prop_map(Value::from)];
    // Build containers - Purpose: Nest arrays and objects (a map has distinct keys by construction)
    leaf.prop_recursive(4, 40, 6, |inner| proptest::prop_oneof![proptest::collection::vec(inner.clone(), 0..5).prop_map(Value::Array), proptest::collection::btree_map("[a-c\\\\\"\u{e9}]{0,3}", inner, 0..5).prop_map(|map| Value::Object(map.into_iter().collect()))])
}
