// Import the safe parser and its limits - Purpose: Prove the refusals still hold with the maintained YAML library
use canonical_transform_atlas::safe_parsing::{safe_parsing_parse_yaml, MAXIMUM_DEPTH, MAXIMUM_FILE_BYTES};
// Import the generic value type - Purpose: Parse into a shape that accepts any document
use serde_json::Value;

// Define a function called message_of taking text - Purpose: Return the refusal message for a document that must be refused
fn message_of(text: &str) -> String {
    // Parse the bytes of the text and take the error - Purpose: Capture the refusal for the assertions
    let result = safe_parsing_parse_yaml::<Value>(text.as_bytes(), "test.yaml");
    // Return the error message or fail the test to the calling function - Purpose: Make a wrongly accepted document fail loudly
    result.expect_err("The document should have been refused").message
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a function called anchors_are_refused - Purpose: Prove anchors are still refused
fn anchors_are_refused() {
    // Check the refusal message for an anchor - Purpose: Confirm the stable wording
    assert_eq!(message_of("first: &shared 1\nsecond: 2\n"), "YAML anchors and aliases are not allowed.");
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a function called aliases_are_refused - Purpose: Prove aliases are still refused
fn aliases_are_refused() {
    // Check the refusal message for an alias - Purpose: Confirm the stable wording
    assert_eq!(message_of("first:\n  - *shared\n"), "YAML anchors and aliases are not allowed.");
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a function called deep_nesting_is_refused - Purpose: Prove the depth limit still holds
fn deep_nesting_is_refused() {
    // Build a list nested one level beyond the limit - Purpose: Cross the depth boundary
    let text = format!("{}1{}", "[".repeat(MAXIMUM_DEPTH + 1), "]".repeat(MAXIMUM_DEPTH + 1));
    // Check the refusal message - Purpose: Confirm the nesting refusal
    assert_eq!(message_of(&text), "The file is nested too deeply.");
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a function called nesting_at_the_limit_is_accepted - Purpose: Prove the depth limit is not stricter than before
fn nesting_at_the_limit_is_accepted() {
    // Build a list nested exactly at the limit - Purpose: Sit on the boundary
    let text = format!("{}1{}", "[".repeat(MAXIMUM_DEPTH), "]".repeat(MAXIMUM_DEPTH));
    // Parse the text - Purpose: Confirm acceptance
    assert!(safe_parsing_parse_yaml::<Value>(text.as_bytes(), "test.yaml").is_ok());
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a function called oversized_files_are_refused - Purpose: Prove the size limit still holds
fn oversized_files_are_refused() {
    // Build text one byte over the limit - Purpose: Cross the size boundary
    let text = "a".repeat(MAXIMUM_FILE_BYTES + 1);
    // Check the refusal message - Purpose: Confirm the size refusal
    assert_eq!(message_of(&text), "The file is larger than the allowed size limit.");
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a function called invalid_text_is_refused - Purpose: Prove text that is not valid Unicode is still refused
fn invalid_text_is_refused() {
    // Parse bytes that are not valid UTF-8 - Purpose: Trigger the decoding refusal
    let result = safe_parsing_parse_yaml::<Value>(&[0xff, 0xfe, 0x41], "test.yaml");
    // Check the refusal message - Purpose: Confirm the wording
    assert_eq!(result.expect_err("refused").message, "The file is not valid UTF-8 text.");
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a function called broken_yaml_is_refused - Purpose: Prove malformed YAML is still refused
fn broken_yaml_is_refused() {
    // Check that the message starts with the stable prefix - Purpose: Avoid depending on library error wording
    assert!(message_of("key: [unclosed\n").starts_with("The file is not valid YAML: "));
}

// Mark the next function as a test - Purpose: Let the test runner find it
#[test]
// Define a function called ordinary_documents_still_parse - Purpose: Prove normal YAML and JSON parse to the same values
fn ordinary_documents_still_parse() {
    // Parse a small YAML document - Purpose: Confirm normal reading
    let yaml: Value = safe_parsing_parse_yaml(b"name: demo\ncount: 3\nflag: true\nitems:\n  - a\n  - b\n", "test.yaml").expect("valid YAML");
    // Parse the same content as JSON - Purpose: Confirm JSON is read as YAML
    let json: Value = safe_parsing_parse_yaml(br#"{"name":"demo","count":3,"flag":true,"items":["a","b"]}"#, "test.json").expect("valid JSON");
    // Check both give the same value - Purpose: Prove the two formats agree
    assert_eq!(yaml, json);
}
