// Import the JSON value type and macro - Purpose: Build the SARIF document
use serde_json::{json, Value};

// Define a function called sarif_rendering_level taking a finding - Purpose: Translate severity and waiver state into a SARIF level
fn sarif_rendering_level(finding: &Value) -> &'static str {
    // Conditional block: If the finding is waived, then perform the following actions - Purpose: Show waived findings as notes so they do not fail builds
    if finding["waived"].as_bool().unwrap_or(false) {
        // Return the note level to the calling function - Purpose: Keep waived findings visible but harmless
        return "note";
    }
    // Return warning or error to the calling function - Purpose: Match the finding severity
    if finding["severity"] == "warning" { "warning" } else { "error" }
}

// Define a function called sarif_rendering_render taking a report document and a tool name - Purpose: Render a validation or verification report as SARIF version 2.1.0
pub fn sarif_rendering_render(report: &Value, tool_name: &str) -> String {
    // Create a list variable called findings from the report - Purpose: Read every finding
    let findings = report["findings"].as_array().cloned().unwrap_or_default();
    // Create a sorted list variable called rule_names of distinct rule identifiers - Purpose: Declare one rule per identifier
    let mut rule_names: Vec<String> = findings.iter().map(|finding| finding["rule_identifier"].as_str().unwrap_or("").to_string()).collect();
    // Sort the rule names - Purpose: Make output repeatable
    rule_names.sort();
    // Remove repeated rule names - Purpose: Declare each rule once
    rule_names.dedup();
    // Create a list variable called rules as SARIF rule objects - Purpose: Describe each rule
    let rules: Vec<Value> = rule_names.iter().map(|name| json!({"id": name, "name": name, "shortDescription": {"text": name}})).collect();
    // Create a list variable called results as SARIF result objects - Purpose: Report each finding with its fix suggestion
    let results: Vec<Value> = findings.iter().map(|finding| json!({"ruleId": finding["rule_identifier"], "level": sarif_rendering_level(finding), "message": {"text": format!("{} Fix: {}", finding["message"].as_str().unwrap_or(""), finding["remediation"].as_str().unwrap_or(""))}, "locations": [{"physicalLocation": {"artifactLocation": {"uri": finding["location"]}}}]})).collect();
    // Create the SARIF document - Purpose: Follow the open format
    let document = json!({"version": "2.1.0", "$schema": "https://json.schemastore.org/sarif-2.1.0.json", "runs": [{"tool": {"driver": {"name": tool_name, "version": "0.1.0", "rules": rules}}, "results": results}]});
    // Return the canonical JSON text to the calling function - Purpose: Give the command its SARIF output
    crate::report_rendering::report_rendering_canonical_json(&document)
}
