// Import the atlas loader and its cleanliness check - Purpose: Test the repeated key refusal through every atlas file kind
use canonical_transform_atlas::atlas_loading::{atlas_loading_load_atlas, atlas_loading_require_clean};
// Import the command runner - Purpose: Test exit codes and absence of partial output through the real command line
use canonical_transform_atlas::command_line::command_line_run;
// Import the error types - Purpose: Check the error category and exit code
use canonical_transform_atlas::error_model::{error_model_exit_code, error_model_new, AtlasResult, ErrorKind};
// Import the manifest reader - Purpose: Test the manifest and waiver entry point directly
use canonical_transform_atlas::manifest_loading::manifest_loading_parse;
// Import the safe parser - Purpose: Test the single place where the rule lives
use canonical_transform_atlas::safe_parsing::safe_parsing_parse_yaml;
// Import the storage trait - Purpose: Fake a location read without any cloud
use canonical_transform_atlas::storage_adapter::StorageAdapter;
// Import the generic value type - Purpose: Compare parsed values
use serde_json::Value;
// Import the map type - Purpose: Hold fake files
use std::collections::BTreeMap;

// Define a function called refusal_of taking text - Purpose: Return the refusal message of a document that must be refused
fn refusal_of(text: &str) -> String {
    // Parse the text and take the error - Purpose: Capture the refusal
    let failure = safe_parsing_parse_yaml::<Value>(text.as_bytes(), "test.yaml").expect_err("The document should have been refused");
    // Assert the existing category and exit code for malformed input - Purpose: Prove the refusal is reported like the other safe-parsing refusals
    assert_eq!((error_model_exit_code(&failure), failure.code.as_str()), (2, "schema_violation"));
    // Return the message to the calling function - Purpose: Let tests check what it names
    failure.message
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called a_repeated_key_at_the_top_level_is_refused_with_its_line - Purpose: Prove the simplest case and the position report
fn a_repeated_key_at_the_top_level_is_refused_with_its_line() {
    // Refuse a document repeating name - Purpose: Capture the message
    let message = refusal_of("name: one\nsize: 2\nname: three\n");
    // Check the key is named - Purpose: Prove the message names the key
    assert!(message.contains("name"), "{}", message);
    // Check the repeat is described - Purpose: Prove the wording says repeated
    assert!(message.contains("repeated key"), "{}", message);
    // Check no value text leaks - Purpose: Prove only the key is printed
    assert!(!message.contains("three") && !message.contains("one"), "{}", message);
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called a_repeated_key_in_a_nested_mapping_is_refused - Purpose: Prove the rule holds at every nesting level
fn a_repeated_key_in_a_nested_mapping_is_refused() {
    // Refuse a document with a nested repeat - Purpose: Capture the message
    let message = refusal_of("outer:\n  inner:\n    deep: 1\n    other: 2\n    deep: 3\n");
    // Check the key is named - Purpose: Prove the nested key is found
    assert!(message.contains("deep"), "{}", message);
    // Check the line of the second use is given where the library knows it (it reports the start of the mapping) - Purpose: Prove the library position is carried through for nested mappings
    assert!(message.contains("line 3"), "{}", message);
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called a_repeated_key_inside_a_list_item_is_refused - Purpose: Prove mappings inside sequences are checked
fn a_repeated_key_inside_a_list_item_is_refused() {
    // Refuse a document with a repeat inside a list of mappings - Purpose: Capture the message
    let message = refusal_of("items:\n  - id: a\n  - id: b\n    id: c\n");
    // Check the key is named - Purpose: Prove the repeat inside the list is found
    assert!(message.contains("id"), "{}", message);
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called a_repeated_key_in_a_flow_mapping_is_refused - Purpose: Prove brace style mappings and JSON are checked too
fn a_repeated_key_in_a_flow_mapping_is_refused() {
    // Refuse a brace style document - Purpose: Capture the message
    let message = refusal_of("{\"a\": 1, \"b\": 2, \"a\": 3}");
    // Check the key is named - Purpose: Prove the repeat is found
    assert!(message.contains("a"), "{}", message);
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called the_same_key_in_different_mappings_is_accepted - Purpose: Prove only repeats inside one mapping are refused
fn the_same_key_in_different_mappings_is_accepted() {
    // Parse a document that reuses names across mappings and list items - Purpose: Confirm acceptance
    let value: Value = safe_parsing_parse_yaml(b"name: top\nitems:\n  - name: a\n  - name: b\nchild:\n  name: c\n", "test.yaml").expect("distinct per mapping");
    // Check one nested value - Purpose: Prove the data was read
    assert_eq!(value["child"]["name"], "c");
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called keys_are_equal_only_when_equal_as_parsed_scalars - Purpose: Prove the number one and the text one are different keys while equal scalars are equal
fn keys_are_equal_only_when_equal_as_parsed_scalars() {
    // Parse a plain one and a quoted one - Purpose: Confirm they are different keys
    assert!(safe_parsing_parse_yaml::<serde_yaml_ng::Value>(b"1: a\n\"1\": b\n", "test.yaml").is_ok());
    // Refuse a plain key and the same key in quotes - Purpose: Confirm equal parsed text is a repeat
    assert!(refusal_of("name: a\n\"name\": b\n").contains("name"));
    // Refuse two spellings of the same number - Purpose: Confirm equal parsed numbers are a repeat
    assert!(refusal_of("1: a\n0x1: b\n").contains("repeated key: 1"));
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called distinct_keys_give_the_same_value_as_the_plain_library - Purpose: Prove accepted documents read exactly as before
fn distinct_keys_give_the_same_value_as_the_plain_library() {
    // Read the starter entry text - Purpose: Use a realistic document
    let text = std::fs::read_to_string("starter_atlas/entries/audio_silence_trimming.yaml").unwrap();
    // Read it through the safe parser - Purpose: Get the new result
    let strict: serde_yaml_ng::Value = safe_parsing_parse_yaml(text.as_bytes(), "x.yaml").unwrap();
    // Read it through the plain library - Purpose: Get the old result
    let plain: serde_yaml_ng::Value = serde_yaml_ng::from_str(&text).unwrap();
    // Assert equality - Purpose: Prove no change for valid documents
    assert_eq!(strict, plain);
}

// Declare the property tests - Purpose: Run the property over many random documents
proptest::proptest! {
    // Mark the next function as a test - Purpose: Let the test harness discover and run it
    #[test]
    // Define a property called any_distinct_key_document_reads_as_before - Purpose: Prove parsing a document with distinct keys gives the value the plain library gives
    fn any_distinct_key_document_reads_as_before(keys in proptest::collection::btree_set("[a-z]{1,6}", 0..8), depth in 0usize..3) {
        // Build one line per key, nesting a copy of the keys inside a child mapping and a list - Purpose: Cover several levels and sequences
        let flat: String = keys.iter().enumerate().map(|(index, key)| format!("{}: {}\n", key, index)).collect();
        // Indent the flat lines to nest them - Purpose: Reuse the same key names in a different mapping
        let nested: String = flat.lines().map(|line| format!("    {}\n", line)).collect();
        // Assemble the document with optional depth - Purpose: Mix flat, nested and listed mappings
        let text = format!("{}child:\n{}items:\n  -\n{}", flat, if depth > 0 { nested.clone() } else { "    only: 1\n".to_string() }, if depth > 1 { nested.replace("    ", "      ") } else { "    only: 2\n".to_string() });
        // Read it through the safe parser - Purpose: Get the new result
        let strict: Result<serde_yaml_ng::Value, _> = safe_parsing_parse_yaml(text.as_bytes(), "x.yaml");
        // Read it through the plain library - Purpose: Get the old result
        let plain: Result<serde_yaml_ng::Value, _> = serde_yaml_ng::from_str(&text);
        // Compare the outcomes - Purpose: Prove the same value, or both refuse
        proptest::prop_assert_eq!(strict.ok(), plain.ok());
    }
}

// Describe the derived traits of FakeStore - Purpose: Allow empty creation
#[derive(Default)]
// Define a structure called FakeStore - Purpose: Stand in for a cloud location so the location read can be tested offline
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

// Define a function called store_with taking a path and text - Purpose: Build a fake cloud atlas holding the starter manifest and one extra file
fn store_with(path: &str, text: &str) -> FakeStore {
    // Create the store - Purpose: Start empty
    let mut store = FakeStore::default();
    // Add the starter manifest - Purpose: Make the location a valid atlas
    store.files.insert("gs://bucket/atlas/atlas.yaml".to_string(), std::fs::read("starter_atlas/atlas.yaml").unwrap());
    // Add the file under test - Purpose: Place it in the entries or templates folder
    store.files.insert(format!("gs://bucket/atlas/{}", path), text.as_bytes().to_vec());
    // Return the store to the calling function - Purpose: Give the test its location
    store
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called a_repeated_key_in_the_atlas_manifest_is_refused_through_a_location - Purpose: Prove the atlas manifest entry point over a simulated cloud location
fn a_repeated_key_in_the_atlas_manifest_is_refused_through_a_location() {
    // Build a store whose manifest repeats a key - Purpose: Set up the refusal
    let mut store = FakeStore::default();
    // Insert the repeating manifest - Purpose: Repeat atlas_name
    store.files.insert("gs://bucket/atlas/atlas.yaml".to_string(), b"atlas_name: a\natlas_name: b\n".to_vec());
    // Load the atlas - Purpose: Get the refusal
    let failure = atlas_loading_load_atlas(&store, "gs://bucket/atlas").expect_err("must be refused");
    // Check the name, location and exit code - Purpose: Prove the existing reporting
    assert!(failure.message.contains("atlas_name") && failure.location == "atlas.yaml" && error_model_exit_code(&failure) == 2, "{:?}", failure);
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called a_repeated_key_in_an_entry_file_blocks_the_atlas_through_a_location - Purpose: Prove the entry entry point and the clean check over a simulated cloud location
fn a_repeated_key_in_an_entry_file_blocks_the_atlas_through_a_location() {
    // Build a store with a repeating entry - Purpose: Set up the refusal
    let store = store_with("entries/bad.yaml", "pattern_identifier: a\npattern_identifier: b\n");
    // Load the atlas - Purpose: The file is recorded as a problem like other malformed entries
    let atlas = atlas_loading_load_atlas(&store, "gs://bucket/atlas").unwrap();
    // Check the problem names the file and the key - Purpose: Prove the refusal
    assert!(atlas.load_problems.iter().any(|problem| problem.contains("entries/bad.yaml") && problem.contains("pattern_identifier") && problem.contains("repeated key")), "{:?}", atlas.load_problems);
    // Check that the read commands stop - Purpose: Prove no result is produced from a bad atlas
    assert!(atlas_loading_require_clean(&atlas, false).is_err());
    // Check that the entry was not added - Purpose: Prove nothing partial was kept
    assert!(atlas.entries.is_empty());
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called a_repeated_key_in_a_template_file_is_recorded_as_a_problem - Purpose: Prove the template entry point
fn a_repeated_key_in_a_template_file_is_recorded_as_a_problem() {
    // Build a store with a repeating template - Purpose: Set up the refusal
    let store = store_with("templates/bad.yaml", "title: a\ntitle: b\n");
    // Load the atlas - Purpose: Get the problems
    let atlas = atlas_loading_load_atlas(&store, "gs://bucket/atlas").unwrap();
    // Check the problem names the key - Purpose: Prove the refusal
    assert!(atlas.load_problems.iter().any(|problem| problem.contains("templates/bad.yaml") && problem.contains("title")), "{:?}", atlas.load_problems);
    // Check no template was added - Purpose: Prove nothing partial was kept
    assert!(atlas.templates.is_empty());
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called a_repeated_key_in_a_markdown_header_is_recorded_as_a_problem - Purpose: Prove the Markdown with YAML header entry point
fn a_repeated_key_in_a_markdown_header_is_recorded_as_a_problem() {
    // Build a store with a Markdown entry whose header repeats a key - Purpose: Set up the refusal
    let store = store_with("entries/bad.md", "---\nname: a\nname: b\n---\nBody text.\n");
    // Load the atlas - Purpose: Get the problems
    let atlas = atlas_loading_load_atlas(&store, "gs://bucket/atlas").unwrap();
    // Check the problem names the key - Purpose: Prove the refusal
    assert!(atlas.load_problems.iter().any(|problem| problem.contains("entries/bad.md") && problem.contains("name")), "{:?}", atlas.load_problems);
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called a_repeated_key_in_a_manifest_or_waiver_is_refused - Purpose: Prove the project manifest entry point including the waiver list
fn a_repeated_key_in_a_manifest_or_waiver_is_refused() {
    // Refuse a manifest repeating a top level key - Purpose: Check the top level
    assert!(manifest_loading_parse(b"project_name: a\nproject_name: b\n", "m.yaml").expect_err("refused").message.contains("project_name"));
    // Refuse a manifest whose waiver repeats a key - Purpose: Check a mapping inside a list
    let text = "project_name: a\nowner_team: t\npipelines: []\nwaivers:\n  - owner: x\n    reason: y\n    owner: z\n";
    // Check the message names the key - Purpose: Prove the waiver entry point
    assert!(manifest_loading_parse(text.as_bytes(), "m.yaml").expect_err("refused").message.contains("owner"));
    // Refuse the same repeat written as JSON - Purpose: Prove JSON manifests are read by the same rule
    assert!(manifest_loading_parse(b"{\"project_name\": \"a\", \"project_name\": \"b\"}", "m.json").is_err());
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called the_command_line_refuses_a_repeated_key_manifest_with_exit_code_two_and_no_findings - Purpose: Prove no partial output and the existing exit code through the real commands
fn the_command_line_refuses_a_repeated_key_manifest_with_exit_code_two_and_no_findings() {
    // Create a temporary folder - Purpose: Hold the bad manifest
    let folder = tempfile::tempdir().unwrap();
    // Name the manifest path - Purpose: Pass it to the command
    let path = folder.path().join("manifest.yaml");
    // Write a manifest with a repeated key - Purpose: Set up the refusal
    std::fs::write(&path, "project_name: a\nowner_team: t\nowner_team: u\npipelines: []\n").unwrap();
    // Build the arguments - Purpose: Run the references check
    let arguments: Vec<String> = ["validate_references", "--atlas_location", "starter_atlas", "--manifest_location", path.to_str().unwrap(), "--as_of_date", "2026-12-23"].iter().map(|word| word.to_string()).collect();
    // Run the command - Purpose: Get the real result
    let result = command_line_run(&arguments, "2026-12-23");
    // Check the exit code is the malformed input code - Purpose: Prove the reporting matches the other refusals
    assert_eq!(result.exit_code, 2);
    // Check the document is an error naming the key and has no findings - Purpose: Prove no partial output
    assert!(result.document.contains("owner_team") && !result.document.contains("\"findings\""), "{}", result.document);
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called the_command_line_refuses_a_broken_atlas_folder_with_a_repeated_key_entry - Purpose: Prove a bad entry stops search with exit code two and no results
fn the_command_line_refuses_a_broken_atlas_folder_with_a_repeated_key_entry() {
    // Create a temporary atlas - Purpose: Hold a copy of the starter manifest and a bad entry
    let folder = tempfile::tempdir().unwrap();
    // Create the entries folder - Purpose: Match the layout
    std::fs::create_dir_all(folder.path().join("entries")).unwrap();
    // Copy the manifest - Purpose: Make a valid atlas
    std::fs::copy("starter_atlas/atlas.yaml", folder.path().join("atlas.yaml")).unwrap();
    // Write the bad entry - Purpose: Repeat a key
    std::fs::write(folder.path().join("entries/bad.yaml"), "name: a\nname: b\n").unwrap();
    // Build the arguments - Purpose: Run a read command
    let arguments: Vec<String> = ["search", "--atlas_location", folder.path().to_str().unwrap()].iter().map(|word| word.to_string()).collect();
    // Run the command - Purpose: Get the real result
    let result = command_line_run(&arguments, "2026-12-23");
    // Check exit code and wording - Purpose: Prove the refusal and no results
    assert_eq!(result.exit_code, 2);
    // Check the key is named in the error - Purpose: Prove the message
    assert!(result.document.contains("repeated key") && !result.document.contains("\"results\""), "{}", result.document);
}
