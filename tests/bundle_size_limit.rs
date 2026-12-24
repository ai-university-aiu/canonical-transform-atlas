// Import the atlas loader - Purpose: Test the size limit through a location the way the commands reach it
use canonical_transform_atlas::atlas_loading::atlas_loading_load_atlas;
// Import the bundle reader and the limit - Purpose: Test the one entry point that reads a bundle and the constant it checks
use canonical_transform_atlas::bundle_compilation::{bundle_compilation_check_size, bundle_compilation_parse_bundle, MAXIMUM_BUNDLE_BYTES};
// Import the command runner - Purpose: Test exit codes and absence of partial output through the real command line
use canonical_transform_atlas::command_line::command_line_run;
// Import the error types - Purpose: Check the error category and exit code
use canonical_transform_atlas::error_model::{error_model_exit_code, error_model_new, AtlasResult, ErrorKind};
// Import the storage trait and the other limits - Purpose: Fake a store with a recording and prove no other limit moved
use canonical_transform_atlas::storage_adapter::{LocalStorage, StorageAdapter, MAXIMUM_STORED_FILE_BYTES};
// Import the YAML limit - Purpose: Prove the source file limit did not change
use canonical_transform_atlas::safe_parsing::MAXIMUM_FILE_BYTES;
// Import the shared pointer and lock types - Purpose: Let the recording fake tell the test what was called
use std::sync::{Arc, Mutex};

// Define a function called bundle_text - Purpose: Read the recorded starter bundle used as a realistic valid document
fn bundle_text() -> String {
    // Return the file text to the calling function - Purpose: Give tests a valid bundle
    std::fs::read_to_string("tests/conformance/starter_atlas_bundle.json").unwrap()
}

// Define a function called bundle_of_size taking a size - Purpose: Build a valid bundle of exactly that many bytes by adding spaces after the closing brace, which change neither the JSON meaning nor the hash
fn bundle_of_size(size: usize) -> Vec<u8> {
    // Start from the valid bundle bytes - Purpose: Keep a correct hash
    let mut bytes = bundle_text().trim_end().as_bytes().to_vec();
    // Pad with spaces up to the wanted size - Purpose: Reach the exact length without touching the content
    bytes.resize(size, b' ');
    // Return the bytes to the calling function - Purpose: Give the test its document
    bytes
}

// Define a function called refusal_of taking bytes - Purpose: Run the bundle reader on a document that must be refused and return the message after checking category and exit code
fn refusal_of(bytes: &[u8]) -> String {
    // Read the bundle - Purpose: Capture the refusal
    let failure = bundle_compilation_parse_bundle(bytes, "bundle.json").expect_err("The document should have been refused");
    // Assert the category and exit code shared with the other bundle refusals - Purpose: Prove the refusal is reported like them
    assert_eq!((error_model_exit_code(&failure), failure.code.as_str(), failure.location.as_str()), (2, "schema_violation", "bundle.json"));
    // Return the message to the calling function - Purpose: Let tests check what it names
    failure.message
}

// Define a function called size_message taking a size - Purpose: Give the exact refusal text so every test expects the same wording
fn size_message(size: usize) -> String {
    // Return the wording to the calling function - Purpose: Pin the message in one place
    format!("The bundle is refused because it is {} bytes, which is larger than the bundle size limit of {} bytes.", size, MAXIMUM_BUNDLE_BYTES)
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called the_limit_is_sixteen_mebibytes_and_no_other_limit_moved - Purpose: Pin the chosen number and prove the two older limits are unchanged
fn the_limit_is_sixteen_mebibytes_and_no_other_limit_moved() {
    // Check the new limit - Purpose: Pin 16 mebibytes
    assert_eq!(MAXIMUM_BUNDLE_BYTES, 16_777_216);
    // Check the storage limit - Purpose: Prove it stays 64 mebibytes
    assert_eq!(MAXIMUM_STORED_FILE_BYTES, 67_108_864);
    // Check the source file limit - Purpose: Prove it stays 1 mebibyte
    assert_eq!(MAXIMUM_FILE_BYTES, 1_048_576);
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called a_bundle_exactly_at_the_limit_is_accepted - Purpose: Prove the limit is inclusive
fn a_bundle_exactly_at_the_limit_is_accepted() {
    // Build the bundle at the limit - Purpose: Sit on the boundary
    let bytes = bundle_of_size(MAXIMUM_BUNDLE_BYTES as usize);
    // Check the length - Purpose: Prove the test really is at the limit
    assert_eq!(bytes.len() as u64, MAXIMUM_BUNDLE_BYTES);
    // Read it - Purpose: Prove acceptance and the same content as the unpadded bundle
    let atlas = bundle_compilation_parse_bundle(&bytes, "bundle.json").expect("a bundle at the limit is accepted");
    // Check the content came through - Purpose: Prove nothing was lost
    assert_eq!(atlas.entries.len(), 20);
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called a_bundle_one_byte_over_the_limit_is_refused_with_both_numbers - Purpose: Prove category, exit code, location, and message for the smallest oversized bundle
fn a_bundle_one_byte_over_the_limit_is_refused_with_both_numbers() {
    // Build the bundle one byte over - Purpose: Cross the boundary by one
    let bytes = bundle_of_size(MAXIMUM_BUNDLE_BYTES as usize + 1);
    // Check the exact message - Purpose: Prove it names the size found and the limit in bytes
    assert_eq!(refusal_of(&bytes), size_message(16_777_217));
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called the_size_is_refused_before_the_text_is_parsed - Purpose: Prove an over-limit file of invalid JSON, and one that repeats a key, get the SIZE message, not the JSON or repeated key message
fn the_size_is_refused_before_the_text_is_parsed() {
    // Build invalid JSON over the limit - Purpose: Make parsing fail if it were reached
    let invalid = vec![b'x'; MAXIMUM_BUNDLE_BYTES as usize + 1];
    // Check the size message - Purpose: Prove the size check ran first
    assert_eq!(refusal_of(&invalid), size_message(invalid.len()));
    // Build a document that repeats a key and is over the limit - Purpose: Make the repeated key check fail if it were reached
    let mut repeated = b"{\"a\": 1, \"a\": 2}".to_vec();
    // Pad it over the limit - Purpose: Cross the boundary
    repeated.resize(MAXIMUM_BUNDLE_BYTES as usize + 1, b' ');
    // Check the size message - Purpose: Prove the size check ran before the repeated key check
    assert_eq!(refusal_of(&repeated), size_message(repeated.len()));
    // Check the same invalid text one byte under the limit - Purpose: Prove the JSON message still appears when the size is fine
    assert!(refusal_of(&invalid[..MAXIMUM_BUNDLE_BYTES as usize]).starts_with("The bundle is not valid JSON"));
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called the_size_check_function_has_an_inclusive_boundary - Purpose: Prove the shared check that the loader and the compiler both use
fn the_size_check_function_has_an_inclusive_boundary() {
    // Check zero and the limit - Purpose: Prove acceptance up to and including the limit
    assert!(bundle_compilation_check_size(0, "x").is_ok() && bundle_compilation_check_size(MAXIMUM_BUNDLE_BYTES, "x").is_ok());
    // Check one over - Purpose: Prove refusal with the schema category
    let failure = bundle_compilation_check_size(MAXIMUM_BUNDLE_BYTES + 1, "x").unwrap_err();
    // Check the category, exit code, and location - Purpose: Prove the shared reporting
    assert_eq!((error_model_exit_code(&failure), failure.code.as_str(), failure.location.as_str()), (2, "schema_violation", "x"));
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called a_normal_bundle_is_unaffected - Purpose: Prove the recorded bundle reads as before and agrees with the folder it came from
fn a_normal_bundle_is_unaffected() {
    // Read the bundle through the loader - Purpose: Use the real path
    let from_bundle = atlas_loading_load_atlas(&LocalStorage, "tests/conformance/starter_atlas_bundle.json").expect("normal bundle");
    // Read the source folder - Purpose: Get the reference answer
    let from_folder = atlas_loading_load_atlas(&LocalStorage, "starter_atlas").expect("starter atlas");
    // Compare the identifiers - Purpose: Prove the same entries came through
    let identifiers = |entries: &Vec<canonical_transform_atlas::atlas_model::AtlasEntry>| entries.iter().map(|entry| entry.pattern_identifier.clone()).collect::<Vec<String>>();
    // Assert equality - Purpose: Prove no change in what a normal bundle yields
    assert_eq!(identifiers(&from_bundle.entries), identifiers(&from_folder.entries));
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called the_repeated_key_and_hash_checks_still_work_under_the_limit - Purpose: Prove the older refusals are unchanged for bundles under the limit
fn the_repeated_key_and_hash_checks_still_work_under_the_limit() {
    // Add a repeated key - Purpose: Trigger the repeated key refusal
    let repeated = bundle_text().replacen("{", "{\"schema_version\": \"9\",", 1);
    // Check the old wording - Purpose: Prove unchanged
    assert!(refusal_of(repeated.as_bytes()).contains("repeats a key"));
    // Damage the content - Purpose: Trigger the hash refusal
    let damaged = bundle_text().replace("starter_atlas", "starter_atlaz");
    // Check the old wording - Purpose: Prove unchanged
    assert!(refusal_of(damaged.as_bytes()).contains("bundle_hash does not match"));
    // Break the JSON - Purpose: Trigger the parse refusal
    assert!(refusal_of(b"{\"a\": ").starts_with("The bundle is not valid JSON"));
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called the_command_line_refuses_an_oversized_bundle_with_exit_code_two_and_no_results - Purpose: Prove the exit code, the message with the location, and no partial output through the real command
fn the_command_line_refuses_an_oversized_bundle_with_exit_code_two_and_no_results() {
    // Create a temporary folder - Purpose: Hold the oversized bundle
    let folder = tempfile::tempdir().unwrap();
    // Name the bundle path - Purpose: Pass it to the command
    let path = folder.path().join("bundle.json");
    // Write the oversized bundle - Purpose: Set up the refusal
    std::fs::write(&path, bundle_of_size(MAXIMUM_BUNDLE_BYTES as usize + 1)).unwrap();
    // Build the arguments - Purpose: Run a read command
    let arguments: Vec<String> = ["search", "--atlas_location", path.to_str().unwrap()].iter().map(|word| word.to_string()).collect();
    // Run the command - Purpose: Get the real result
    let result = command_line_run(&arguments, "2026-12-23");
    // Check the exit code - Purpose: Prove the malformed input code
    assert_eq!(result.exit_code, 2);
    // Check the size, the limit, and the location are named and nothing partial is printed - Purpose: Prove the message and no results
    assert!(result.document.contains("16777217") && result.document.contains("16777216") && result.document.contains("bundle.json") && !result.document.contains("\"results\""), "{}", result.document);
}

// Describe the derived traits of RecordingStore - Purpose: Allow creating the fake cheaply
#[derive(Default)]
// Define a structure called RecordingStore - Purpose: Stand in for a remote store that reports a huge size and records every call
struct RecordingStore {
    // Define the field calls - Purpose: Record each operation in order
    calls: Arc<Mutex<Vec<String>>>,
}

// Describe the storage trait for the fake - Purpose: Let the loader use it
impl StorageAdapter for RecordingStore {
    // Define the read operation - Purpose: Record that content was requested
    fn read_file(&self, location: &str) -> AtlasResult<Vec<u8>> {
        // Record the call - Purpose: Let the test see whether a download happened
        self.calls.lock().unwrap().push(format!("read:{}", location));
        // Return an error - Purpose: A download must never be reached for an oversized bundle
        Err(error_model_new(ErrorKind::Storage, "unexpected", "the content was requested", "none", location))
    }
    // Define the size operation - Purpose: Report a size one byte over the limit without any content
    fn file_size(&self, location: &str) -> AtlasResult<u64> {
        // Record the call - Purpose: Let the test see the size request
        self.calls.lock().unwrap().push(format!("size:{}", location));
        // Return the size to the calling function - Purpose: Pretend the object is oversized
        Ok(MAXIMUM_BUNDLE_BYTES + 1)
    }
    // Define the list operation - Purpose: Return nothing
    fn list_files(&self, _location: &str) -> AtlasResult<Vec<String>> {
        // Return an empty list to the calling function - Purpose: Satisfy the trait
        Ok(Vec::new())
    }
    // Define the write operation - Purpose: Accept and ignore writes
    fn write_file(&self, _location: &str, _bytes: &[u8]) -> AtlasResult<()> {
        // Return success to the calling function - Purpose: Satisfy the trait
        Ok(())
    }
    // Define the existence check - Purpose: Say the bundle exists
    fn file_exists(&self, _location: &str) -> bool {
        // Return true to the calling function - Purpose: Let the loader take the bundle path
        true
    }
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called the_loader_asks_for_the_size_and_never_for_the_content_of_an_oversized_bundle - Purpose: London school check of the calls made on the storage boundary
fn the_loader_asks_for_the_size_and_never_for_the_content_of_an_oversized_bundle() {
    // Create the fake - Purpose: Record the calls
    let store = RecordingStore::default();
    // Load a bundle location - Purpose: Get the refusal
    let failure = atlas_loading_load_atlas(&store, "gs://bucket/atlas.json").expect_err("must be refused");
    // Check the category, exit code, and location - Purpose: Prove the shared reporting
    assert_eq!((error_model_exit_code(&failure), failure.location.as_str()), (2, "gs://bucket/atlas.json"));
    // Check the message names both numbers - Purpose: Prove the wording
    assert_eq!(failure.message, size_message(MAXIMUM_BUNDLE_BYTES as usize + 1));
    // Check the calls - Purpose: Prove a size request and no content request
    assert_eq!(*store.calls.lock().unwrap(), vec!["size:gs://bucket/atlas.json".to_string()]);
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a test called compiling_an_atlas_whose_bundle_would_be_too_large_writes_nothing_and_exits_with_two - Purpose: Prove the compiler never writes a bundle that the reader would refuse
fn compiling_an_atlas_whose_bundle_would_be_too_large_writes_nothing_and_exits_with_two() {
    // Create a temporary folder - Purpose: Hold a generated atlas
    let folder = tempfile::tempdir().unwrap();
    // Name the atlas folder - Purpose: Build it in the temporary folder
    let atlas = folder.path().join("atlas");
    // Create the entries folder - Purpose: Hold the generated entries
    std::fs::create_dir_all(atlas.join("entries")).unwrap();
    // Copy the manifest - Purpose: Reuse the starter manifest
    std::fs::copy("starter_atlas/atlas.yaml", atlas.join("atlas.yaml")).unwrap();
    // Read one starter entry - Purpose: Use it as the template for large entries
    let entry = std::fs::read_to_string("starter_atlas/entries/tabular_numeric_standardization.yaml").unwrap();
    // Create 18 entries whose summary is about 950,000 characters - Purpose: Make a bundle over 16 mebibytes from few files, each under the 1 mebibyte source limit
    for number in 0..18 {
        // Rename the entry and enlarge its summary - Purpose: Keep identifiers distinct and the text valid
        let text = entry.replace("tabular_numeric_standardization", &format!("tabular_numeric_standardization_{}", number)).replacen("summary: \"", &format!("summary: \"{}", "a".repeat(950_000)), 1);
        // Write the entry - Purpose: Add it to the atlas
        std::fs::write(atlas.join("entries").join(format!("big_{}.yaml", number)), text).unwrap();
    }
    // Name the bundle - Purpose: Check that it is not written
    let bundle = folder.path().join("bundle.json");
    // Build the arguments - Purpose: Run compile_atlas
    let arguments: Vec<String> = ["compile_atlas", "--atlas_location", atlas.to_str().unwrap(), "--bundle_location", bundle.to_str().unwrap()].iter().map(|word| word.to_string()).collect();
    // Run the command - Purpose: Get the real result
    let result = command_line_run(&arguments, "2026-12-23");
    // Check the exit code - Purpose: Prove the refusal category
    assert_eq!(result.exit_code, 2, "{}", result.document);
    // Check the message and that nothing was written - Purpose: Prove the limit is named and no unreadable bundle exists
    assert!(result.document.contains("16777216") && !bundle.exists(), "{}", result.document);
}

// Declare the property tests - Purpose: Run the property over many sizes around the boundary
proptest::proptest! {
    // Configure few cases - Purpose: Each case handles a 16 mebibyte document
    #![proptest_config(proptest::prelude::ProptestConfig::with_cases(16))]
    // Mark the next function as a test - Purpose: Let the test harness discover and run it
    #[test]
    // Define a property called a_bundle_is_accepted_exactly_when_it_is_within_the_limit - Purpose: Prove the boundary for sizes near the limit
    fn a_bundle_is_accepted_exactly_when_it_is_within_the_limit(offset in -40i64..40) {
        // Compute the size - Purpose: Sample around the limit
        let size = (MAXIMUM_BUNDLE_BYTES as i64 + offset) as usize;
        // Read the bundle - Purpose: Get the verdict
        let verdict = bundle_compilation_parse_bundle(&bundle_of_size(size), "bundle.json");
        // Assert acceptance exactly up to the limit - Purpose: Prove the property
        proptest::prop_assert_eq!(verdict.is_ok(), size as u64 <= MAXIMUM_BUNDLE_BYTES);
    }
}
