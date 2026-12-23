// Import the error helpers - Purpose: Reject output formats a document cannot take
use crate::error_model::{error_model_usage, AtlasResult};
// Import the JSON value type - Purpose: Render any result document
use serde_json::Value;

// Define a function called report_rendering_sort_value taking a value - Purpose: Rebuild a document with every object's keys in sorted order
fn report_rendering_sort_value(value: &Value) -> Value {
    // Conditional block: Choose by the kind of value - Purpose: Sort objects and recurse into containers
    match value {
        // Match an object - Purpose: Insert its keys in sorted order
        Value::Object(map) => { let mut keys: Vec<&String> = map.keys().collect(); keys.sort(); Value::Object(keys.into_iter().map(|key| (key.clone(), report_rendering_sort_value(&map[key]))).collect()) }
        // Match an array - Purpose: Keep the order but sort inside each item
        Value::Array(items) => Value::Array(items.iter().map(report_rendering_sort_value).collect()),
        // Match any scalar - Purpose: Copy it unchanged
        other => other.clone(),
    }
}

// Define a function called report_rendering_canonical_json taking a value - Purpose: Print JSON with sorted keys, two-space indentation, and a final newline so bytes repeat exactly
pub fn report_rendering_canonical_json(value: &Value) -> String {
    // Create a text variable called text from the sorted value printed with indentation - Purpose: Produce the canonical form
    let text = serde_json::to_string_pretty(&report_rendering_sort_value(value)).unwrap_or_default();
    // Return the text with a final newline to the calling function - Purpose: End the file cleanly
    format!("{}\n", text)
}

// Define a function called report_rendering_html_escape taking a text - Purpose: Make atlas text unable to inject scripts into HTML
pub fn report_rendering_html_escape(text: &str) -> String {
    // Return the text with the five dangerous characters replaced to the calling function - Purpose: Neutralize markup in untrusted text
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

// Define a function called report_rendering_flatten taking a value, a depth, and a line list - Purpose: Turn a document into indented key and value lines
fn report_rendering_flatten(value: &Value, depth: usize, lines: &mut Vec<(usize, String, Option<String>)>) {
    // Conditional block: Choose by the kind of value - Purpose: Walk objects and arrays
    match value {
        // Match an object - Purpose: Emit each key in sorted order
        Value::Object(map) => { let mut keys: Vec<&String> = map.keys().collect(); keys.sort(); for key in keys { report_rendering_flatten_child(key, &map[key], depth, lines); } }
        // Match an array - Purpose: Emit a dash line per item
        Value::Array(items) => { for item in items { report_rendering_flatten_child("-", item, depth, lines); } }
        // Match a scalar at the top - Purpose: Emit it alone
        other => lines.push((depth, String::new(), Some(report_rendering_scalar(other)))),
    }
}

// Define a function called report_rendering_flatten_child taking a key, a value, a depth, and a line list - Purpose: Emit one key with its scalar or its nested lines
fn report_rendering_flatten_child(key: &str, value: &Value, depth: usize, lines: &mut Vec<(usize, String, Option<String>)>) {
    // Conditional block: If the value is a container, then perform the following actions - Purpose: Emit the key alone and then its children
    if value.is_object() || value.is_array() {
        // Add the key line with no value - Purpose: Show the heading
        lines.push((depth, key.to_string(), None));
        // Add the nested lines - Purpose: Show the contents one level deeper
        report_rendering_flatten(value, depth + 1, lines);
    // Conditional block: Otherwise, perform the following actions - Purpose: Emit the key and its scalar on one line
    } else {
        // Add the key and scalar line - Purpose: Show the value
        lines.push((depth, key.to_string(), Some(report_rendering_scalar(value))));
    }
}

// Define a function called report_rendering_scalar taking a value - Purpose: Print a scalar as plain text
fn report_rendering_scalar(value: &Value) -> String {
    // Conditional block: Choose by the kind of value - Purpose: Print strings without quotes
    match value {
        // Match a string - Purpose: Print it as is
        Value::String(text) => text.clone(),
        // Match null - Purpose: Print a dash word
        Value::Null => "none".to_string(),
        // Match anything else - Purpose: Use its JSON text
        other => other.to_string(),
    }
}

// Define a function called report_rendering_render taking a document and a format - Purpose: Render a result document as json, text, markdown, or html
pub fn report_rendering_render(document: &Value, format: &str) -> AtlasResult<String> {
    // Create a list variable called lines with the flattened document - Purpose: Share one walk between the three readable formats
    let mut lines: Vec<(usize, String, Option<String>)> = Vec::new();
    // Flatten the document - Purpose: Prepare the lines
    report_rendering_flatten(document, 0, &mut lines);
    // Conditional block: Choose by the format name - Purpose: Produce the requested format
    match format {
        // Match json - Purpose: Print canonical JSON
        "json" => Ok(report_rendering_canonical_json(document)),
        // Match text - Purpose: Print indented key and value lines
        "text" => Ok(lines.iter().map(|(depth, key, scalar)| format!("{}{}{}\n", "  ".repeat(*depth), key, scalar.as_ref().map(|text| format!(": {}", text)).unwrap_or_default())).collect()),
        // Match markdown - Purpose: Print a bulleted outline
        "markdown" => Ok(lines.iter().map(|(depth, key, scalar)| format!("{}- {}{}\n", "  ".repeat(*depth), key, scalar.as_ref().map(|text| format!(": {}", text)).unwrap_or_default())).collect()),
        // Match html - Purpose: Print an escaped page with indented list items
        "html" => Ok(report_rendering_html_page(&lines)),
        // Match any other name - Purpose: Report a usage error
        other => Err(error_model_usage("unsupported_output_format", &format!("The output_format {} is not available for this command.", other))),
    }
}

// Define a function called report_rendering_html_page taking lines - Purpose: Wrap flattened lines in a minimal escaped HTML page
fn report_rendering_html_page(lines: &[(usize, String, Option<String>)]) -> String {
    // Create a text variable called page with the page start - Purpose: Begin the HTML document
    let mut page = String::from("<!DOCTYPE html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><title>Canonical Transform Atlas</title></head><body>\n<ul style=\"list-style:none\">\n");
    // Loop block: For each line, repeat the following steps - Purpose: Emit one escaped list item
    for (depth, key, scalar) in lines {
        // Add the list item with escaped key and value - Purpose: Keep atlas text from injecting markup
        page.push_str(&format!("<li style=\"margin-left:{}em\"><strong>{}</strong>{}</li>\n", depth * 2, report_rendering_html_escape(key), scalar.as_ref().map(|text| format!(": {}", report_rendering_html_escape(text))).unwrap_or_default()));
    }
    // Add the page end - Purpose: Close the document
    page.push_str("</ul>\n</body></html>\n");
    // Return the page to the calling function - Purpose: Give the caller the HTML
    page
}

// Define a function called report_rendering_checklist_markdown taking a checklist document - Purpose: Print a checklist as Markdown with one section per modality
pub fn report_rendering_checklist_markdown(document: &Value) -> String {
    // Create a text variable called page with the title - Purpose: Start the Markdown file
    let mut page = format!("# {}\n\n", document["title"].as_str().unwrap_or("Checklist"));
    // Loop block: For each section, repeat the following steps - Purpose: Print its heading and items
    for section in document["sections"].as_array().cloned().unwrap_or_default() {
        // Add the section heading - Purpose: Name the modality
        page.push_str(&format!("## {}\n\n", section["modality"].as_str().unwrap_or("")));
        // Loop block: For each item, repeat the following steps - Purpose: Print one checkbox line
        for item in section["items"].as_array().cloned().unwrap_or_default() {
            // Add the item line - Purpose: Show severity and text
            page.push_str(&format!("- [ ] ({}) {}\n", item["severity"].as_str().unwrap_or(""), item["text"].as_str().unwrap_or("")));
        }
        // Add a blank line - Purpose: Separate sections
        page.push('\n');
    }
    // Return the page to the calling function - Purpose: Give the checklist command its Markdown
    page
}
