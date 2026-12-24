// Import the deserialization trait and the YAML value type - Purpose: Parse any structure from untrusted text safely
use crate::error_model::{error_model_schema, AtlasError, AtlasResult};
// Import the JSON repeated key check - Purpose: Give JSON documents read here the same refusal with line and column
use crate::repeated_json_key_checking::repeated_json_key_checking_find;
// Import the repeated key check - Purpose: Refuse documents in which a mapping repeats a key
use crate::repeated_key_checking::repeated_key_checking_find;
// Import the owned deserialization trait - Purpose: Let callers choose the structure to read
use serde::de::DeserializeOwned;

// Define a constant called MAXIMUM_FILE_BYTES - Purpose: Reject oversized files before parsing them
pub const MAXIMUM_FILE_BYTES: usize = 1_048_576;
// Define a constant called MAXIMUM_DEPTH - Purpose: Reject deeply nested documents that could exhaust the stack
pub const MAXIMUM_DEPTH: usize = 32;

// Define a function called safe_parsing_has_alias taking a text - Purpose: Detect YAML anchors and aliases that could expand without bound
fn safe_parsing_has_alias(text: &str) -> bool {
    // Loop block: For each line of the text, perform the following steps - Purpose: Inspect every value position
    for line in text.lines() {
        // Create a text variable called rest with the line trimmed - Purpose: Ignore leading spaces
        let mut rest = line.trim();
        // Loop block: While the rest starts with a list dash, remove it - Purpose: Reach the value after nested list markers
        while let Some(stripped) = rest.strip_prefix("- ") {
            // Set rest to the stripped text trimmed - Purpose: Continue with the item content
            rest = stripped.trim();
        }
        // Conditional block: If the line is a comment, then perform the following actions - Purpose: Ignore text that the parser ignores
        if rest.starts_with('#') {
            // Skip to the next iteration of the loop - Purpose: Comments cannot hold aliases
            continue;
        }
        // Set rest to the part after the first colon and space when there is one - Purpose: Look at the value of a key
        if let Some((_, value)) = rest.split_once(": ") { rest = value.trim(); }
        // Conditional block: If the value starts with an anchor or alias mark, then perform the following actions - Purpose: Refuse the document
        if rest.starts_with('&') || (rest.starts_with('*') && rest.len() > 1) {
            // Return true to the calling function - Purpose: Report the alias
            return true;
        }
    }
    // Return false to the calling function - Purpose: Report that no alias was found
    false
}

// Define a function called safe_parsing_depth taking a YAML value - Purpose: Measure how deeply a document is nested
fn safe_parsing_depth(value: &serde_yaml_ng::Value) -> usize {
    // Conditional block: Choose the measure by the kind of value - Purpose: Count only containers
    match value {
        // Match a sequence - Purpose: Add one to the deepest item
        serde_yaml_ng::Value::Sequence(items) => 1 + items.iter().map(safe_parsing_depth).max().unwrap_or(0),
        // Match a mapping - Purpose: Add one to the deepest value
        serde_yaml_ng::Value::Mapping(map) => 1 + map.values().map(safe_parsing_depth).max().unwrap_or(0),
        // Match any scalar - Purpose: Scalars add no depth
        _ => 0,
    }
}

// Define a function called safe_parsing_parse_yaml taking bytes and a location - Purpose: Parse untrusted YAML or JSON into the chosen structure within strict limits
pub fn safe_parsing_parse_yaml<T: DeserializeOwned>(bytes: &[u8], location: &str) -> AtlasResult<T> {
    // Conditional block: If the file is larger than the limit, then perform the following actions - Purpose: Refuse oversized input
    if bytes.len() > MAXIMUM_FILE_BYTES {
        // Return a schema error to the calling function - Purpose: Name the oversized file
        return Err(error_model_schema(location, "The file is larger than the allowed size limit."));
    }
    // Decode the bytes as text, replacing nothing - Purpose: Refuse text that is not valid Unicode
    let text = std::str::from_utf8(bytes).map_err(|_| error_model_schema(location, "The file is not valid UTF-8 text."))?;
    // Conditional block: If the text uses anchors or aliases, then perform the following actions - Purpose: Prevent expansion attacks
    if safe_parsing_has_alias(text) {
        // Return a schema error to the calling function - Purpose: Name the forbidden feature
        return Err(error_model_schema(location, "YAML anchors and aliases are not allowed."));
    }
    // Conditional block: If the text is JSON and any object repeats a key, then perform the following actions - Purpose: Report the repeat with its line and column, which the YAML reader does not give for brace style documents
    if let Some(repeat) = repeated_json_key_checking_find(bytes) {
        // Return a schema error to the calling function - Purpose: Same wording and category as the YAML refusal
        return Err(error_model_schema(location, &format!("The file is refused because a mapping repeats a key - {}", repeat)));
    }
    // Conditional block: If any mapping at any level repeats a key, then perform the following actions - Purpose: Refuse the document with one stable message that does not depend on the library's own wording
    if let Some(repeat) = repeated_key_checking_find(text) {
        // Return a schema error to the calling function - Purpose: Name the repeated key and its position, with the same category as other malformed files
        return Err(error_model_schema(location, &format!("The file is refused because a mapping repeats a key - {}", repeat)));
    }
    // Parse the text into a generic value - Purpose: Check the nesting depth before building the final structure
    let value: serde_yaml_ng::Value = serde_yaml_ng::from_str(text).map_err(|failure| error_model_schema(location, &format!("The file is not valid YAML: {}", failure)))?;
    // Conditional block: If the document is nested too deeply, then perform the following actions - Purpose: Refuse stack-exhausting input
    if safe_parsing_depth(&value) > MAXIMUM_DEPTH {
        // Return a schema error to the calling function - Purpose: Name the nesting problem
        return Err(error_model_schema(location, "The file is nested too deeply."));
    }
    // Convert the generic value into the chosen structure and return it to the calling function - Purpose: Give callers typed data or a clear schema error
    serde_yaml_ng::from_value(value).map_err(|failure: serde_yaml_ng::Error| -> AtlasError { error_model_schema(location, &format!("The file does not match the expected structure: {}", failure)) })
}
