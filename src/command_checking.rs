// Import the atlas helpers - Purpose: Build reports
use crate::atlas_model::{atlas_model_report, Finding};
// Import the atlas validator - Purpose: Run validate_atlas
use crate::atlas_validation::atlas_validation_validate_atlas;
// Import the command-line helpers - Purpose: Read options
use crate::command_line::{command_line_flag, command_line_number, command_line_option, command_line_required, CommandArguments};
// Import the shared execution helpers - Purpose: Load atlases and build outcomes
use crate::command_execution::{command_execution_as_of_date, command_execution_format, command_execution_load, command_execution_outcome, command_execution_read_bytes, Outcome};
// Import the date parser - Purpose: Turn dates into day counts
use crate::date_arithmetic::date_arithmetic_parse;
// Import the reference checker - Purpose: Run validate_references
use crate::deprecation_tracking::deprecation_tracking_check_manifest;
// Import the error helpers - Purpose: Report bad options
use crate::error_model::{error_model_usage, AtlasResult};
// Import the verification pieces - Purpose: Run verify_implementations
use crate::implementation_verification::{implementation_verification_verify_entry, SystemProcessRunner, VerificationOptions};
// Import the manifest reader - Purpose: Read the project manifest
use crate::manifest_loading::manifest_loading_parse;
// Import the Git adapter - Purpose: Resolve tags
use crate::repository_adapter::GitRepository;
// Import the renderers - Purpose: Print reports
use crate::report_rendering::report_rendering_render;
// Import the SARIF renderer - Purpose: Print SARIF
use crate::sarif_rendering::sarif_rendering_render;
// Import the JSON value type - Purpose: Add fields to reports
use serde_json::{json, Value};

// Define a function called command_checking_render_report taking a report, a format, and the command - Purpose: Print a report as JSON, SARIF, or a readable format
fn command_checking_render_report(report: &Value, format: &str) -> AtlasResult<String> {
    // Return the SARIF text for sarif and the generic rendering otherwise to the calling function - Purpose: Offer every format the Specification lists
    if format == "sarif" { Ok(sarif_rendering_render(report, "canonical_transform_atlas")) } else { report_rendering_render(report, format) }
}

// Define a function called command_checking_outcome taking a report, a format, and the counts - Purpose: Build the outcome of a report command
fn command_checking_outcome(report: &Value, arguments: &CommandArguments, entries_read: usize, notices: Vec<String>) -> AtlasResult<Outcome> {
    // Create a number variable called exit_code that is one when the verdict is fail - Purpose: Follow the Specification
    let exit_code = if report["verdict"] == "fail" { 1 } else { 0 };
    // Return the outcome to the calling function - Purpose: Finish the command
    Ok(Outcome { entries_read, errors: report["summary"]["error_count"].as_u64().unwrap_or(0) as usize, warnings: report["summary"]["warning_count"].as_u64().unwrap_or(0) as usize, notices, ..command_execution_outcome(command_checking_render_report(report, &command_execution_format(arguments))?, exit_code) })
}

// Define a function called command_checking_dispatch taking arguments and today - Purpose: Run the checking and publishing commands
pub fn command_checking_dispatch(arguments: &CommandArguments, today: &str) -> AtlasResult<Outcome> {
    // Conditional block: Choose the command by name - Purpose: Dispatch
    match arguments.command.as_str() {
        // Match validate_references - Purpose: Run it
        "validate_references" => command_checking_validate_references(arguments, today),
        // Match validate_atlas - Purpose: Run it
        "validate_atlas" => command_checking_validate_atlas(arguments),
        // Match verify_implementations - Purpose: Run it
        "verify_implementations" => command_checking_verify_implementations(arguments, today),
        // Match every other command - Purpose: Hand over to the publishing commands
        _ => crate::command_publishing::command_publishing_dispatch(arguments),
    }
}

// Define a function called command_checking_validate_references taking arguments and today - Purpose: Run the validate_references command
fn command_checking_validate_references(arguments: &CommandArguments, today: &str) -> AtlasResult<Outcome> {
    // Read the manifest location - Purpose: Know which project to check
    let location = command_line_required(arguments, "manifest_location")?;
    // Parse the manifest - Purpose: Reject bad manifests with exit code two
    let manifest = manifest_loading_parse(&command_execution_read_bytes(location)?, location)?;
    // Load a clean atlas - Purpose: Read the catalog
    let (atlas, notices) = command_execution_load(arguments, true)?;
    // Read the date and strict flags - Purpose: Fix the date and severity rules
    let (as_of_date, strict) = (command_execution_as_of_date(arguments, today)?, command_line_flag(arguments, "strict"));
    // Check the manifest - Purpose: Find every finding
    let findings = deprecation_tracking_check_manifest(&atlas, &manifest, location, &as_of_date, strict);
    // Build the report - Purpose: Add the summary and verdict
    let report = atlas_model_report(findings, strict, command_line_flag(arguments, "fail_on_warning"));
    // Return the outcome to the calling function - Purpose: Finish the command
    command_checking_outcome(&report, arguments, atlas.entries.len(), notices)
}

// Define a function called command_checking_validate_atlas taking arguments - Purpose: Run the validate_atlas command
fn command_checking_validate_atlas(arguments: &CommandArguments) -> AtlasResult<Outcome> {
    // Load the atlas without requiring it to be clean - Purpose: Report malformed files instead of stopping
    let (atlas, notices) = command_execution_load(arguments, false)?;
    // Validate the atlas - Purpose: Find every finding
    let findings = atlas_validation_validate_atlas(&atlas);
    // Build the report - Purpose: Add the summary and verdict
    let report = atlas_model_report(findings, false, false);
    // Return the outcome to the calling function - Purpose: Finish the command
    command_checking_outcome(&report, arguments, atlas.entries.len(), notices)
}

// Define a function called command_checking_verify_implementations taking arguments and today - Purpose: Run the verify_implementations command
fn command_checking_verify_implementations(arguments: &CommandArguments, today: &str) -> AtlasResult<Outcome> {
    // Load a clean atlas - Purpose: Read the catalog
    let (atlas, notices) = command_execution_load(arguments, true)?;
    // Read the date - Purpose: Measure verification age
    let as_of_date = command_execution_as_of_date(arguments, today)?;
    // Create the options from the arguments - Purpose: Gather the verification settings
    let options = VerificationOptions { run_tests: command_line_flag(arguments, "run_tests"), timeout_seconds: command_line_number(arguments, "test_timeout_seconds", 300)? as u64, workspace: command_line_option(arguments, "workspace_location").map(|text| text.to_string()), as_of_days: date_arithmetic_parse(&as_of_date).unwrap_or(0), maximum_age_days: atlas.manifest.verification_maximum_age_days.unwrap_or(90) };
    // Choose the entries to verify - Purpose: One entry or all, in identifier order
    let wanted = command_line_option(arguments, "pattern_identifier");
    // Select the entries - Purpose: Filter by identifier
    let entries: Vec<&crate::atlas_model::AtlasEntry> = atlas.entries.iter().filter(|entry| wanted.is_none_or(|name| entry.pattern_identifier == name)).collect();
    // Conditional block: If a named entry does not exist, then perform the following actions - Purpose: Report a usage error
    if wanted.is_some() && entries.is_empty() {
        // Return a usage error to the calling function - Purpose: Name the unknown identifier
        return Err(error_model_usage("pattern_unknown", "The pattern_identifier is not in the atlas."));
    }
    // Verify each entry and collect rows and findings - Purpose: Build the report parts
    let (mut rows, mut findings): (Vec<Value>, Vec<Finding>) = (Vec::new(), Vec::new());
    // Loop block: For each entry, repeat the following steps - Purpose: Verify it once
    for entry in entries {
        // Verify the entry with the real Git adapter and shell runner - Purpose: Resolve and test the canonical code
        let result = implementation_verification_verify_entry(entry, &GitRepository, &SystemProcessRunner, &options)?;
        // Add the row - Purpose: Show the per-entry outcome
        rows.push(json!({"pattern_identifier": result.pattern_identifier, "status": result.status, "test_outcome": result.test_outcome}));
        // Add the findings - Purpose: Include them in the report
        findings.extend(result.findings);
    }
    // Build the report and add the rows - Purpose: Combine findings with per-entry results
    let mut report = atlas_model_report(findings, false, command_line_flag(arguments, "fail_on_warning"));
    // Add the results - Purpose: Show one row per entry
    report["results"] = Value::Array(rows);
    // Return the outcome to the calling function - Purpose: Finish the command
    command_checking_outcome(&report, arguments, atlas.entries.len(), notices)
}
