// Import the error helpers - Purpose: Report usage errors and turn failures into exit codes
use crate::error_model::{error_model_envelope, error_model_exit_code, error_model_usage, AtlasError, AtlasResult};
// Import the executor - Purpose: Run the parsed command
use crate::command_execution::command_execution_execute;
// Import the observability helpers - Purpose: Write the optional summary line
use crate::observability::{observability_emit_summary, observability_summary_line, LogSink};
// Import the report renderer - Purpose: Print error envelopes as canonical JSON
use crate::report_rendering::report_rendering_canonical_json;
// Import the storage trait - Purpose: Deliver output through the adapter
use crate::storage_adapter::StorageAdapter;
// Import the map type - Purpose: Hold parsed options
use std::collections::HashMap;

// Define a constant called BOOLEAN_OPTIONS - Purpose: Name the options that take no value
const BOOLEAN_OPTIONS: [&str; 8] = ["quiet", "include_deprecated", "require_match", "strict", "fail_on_warning", "run_tests", "allow_invalid_entries", "help"];
// Define a constant called SHARED_OPTIONS - Purpose: Name the options every command accepts
const SHARED_OPTIONS: [&str; 7] = ["atlas_location", "output_format", "output_location", "as_of_date", "quiet", "log_level", "allow_invalid_entries"];

// Describe the derived traits of CommandArguments - Purpose: Allow printing in tests
#[derive(Debug, Clone)]
// Define a structure called CommandArguments - Purpose: Hold the command name and its options after parsing
pub struct CommandArguments {
    // Define the field command - Purpose: Hold the snake_case command name
    pub command: String,
    // Define the field options - Purpose: Hold each option name with its value
    pub options: HashMap<String, String>,
}

// Describe the derived traits of RunResult - Purpose: Allow printing in tests
#[derive(Debug, Clone)]
// Define a structure called RunResult - Purpose: Hold everything main needs to finish a run
pub struct RunResult {
    // Define the field document - Purpose: Hold the text to print or store
    pub document: String,
    // Define the field exit_code - Purpose: Hold the exit code
    pub exit_code: i32,
    // Define the field stderr_lines - Purpose: Hold lines for standard error
    pub stderr_lines: Vec<String>,
    // Define the field output_location - Purpose: Hold where to store the document, when not standard output
    pub output_location: Option<String>,
}

// Define a function called command_line_allowed_options taking a command - Purpose: List the options a command accepts besides the shared ones
fn command_line_allowed_options(command: &str) -> Option<Vec<&'static str>> {
    // Return the list for the command, or nothing when unknown, to the calling function - Purpose: Keep each command's options in one table
    Some(match command {
        // Match search - Purpose: List the search options
        "search" => vec!["modality", "problem", "text", "limit", "include_deprecated"],
        // Match match - Purpose: List the match options
        "match" => vec!["description_text", "description_file", "limit", "match_threshold", "ambiguity_margin", "require_match"],
        // Match show - Purpose: List the show options
        "show" => vec!["pattern_identifier"],
        // Match checklist - Purpose: List the checklist options
        "checklist" => vec!["modalities", "manifest_location", "target_audience", "strict"],
        // Match validate_references - Purpose: List its options
        "validate_references" => vec!["manifest_location", "strict", "fail_on_warning"],
        // Match verify_implementations - Purpose: List its options
        "verify_implementations" => vec!["pattern_identifier", "run_tests", "test_timeout_seconds", "workspace_location", "fail_on_warning"],
        // Match ownership_map - Purpose: List its options
        "ownership_map" => vec!["team_name", "modality", "graph_kind"],
        // Match build_site - Purpose: List its options
        "build_site" => vec!["site_location"],
        // Match compile_atlas - Purpose: List its options
        "compile_atlas" => vec!["bundle_location"],
        // Match serve - Purpose: List its options
        "serve" => vec!["listen_address", "token_secret_reference"],
        // Match schemas - Purpose: List its options
        "schemas" => vec!["schema_name"],
        // Match validate_atlas - Purpose: It has no extra options
        "validate_atlas" => vec![],
        // Match anything else - Purpose: Report an unknown command
        _ => return None,
    })
}

// Define a function called command_line_parse taking the argument list - Purpose: Turn raw arguments into a command and validated options
pub fn command_line_parse(arguments: &[String]) -> AtlasResult<CommandArguments> {
    // Read the command word - Purpose: Choose what to run
    let command = arguments.first().ok_or_else(|| error_model_usage("command_missing", "Give a command: search, match, show, checklist, validate_references, validate_atlas, verify_implementations, ownership_map, build_site, compile_atlas, serve, or schemas."))?.clone();
    // Look up the allowed options of the command - Purpose: Reject unknown commands and options
    let allowed = command_line_allowed_options(&command).ok_or_else(|| error_model_usage("unknown_command", &format!("The command {} is not known.", command)))?;
    // Create a map variable called options with initial value empty - Purpose: Collect the parsed options
    let mut options: HashMap<String, String> = HashMap::new();
    // Create an index variable called position with initial value one - Purpose: Walk the arguments after the command
    let mut position = 1;
    // Loop block: While arguments remain, repeat the following steps - Purpose: Read each option
    while position < arguments.len() {
        // Read the option name without its two hyphens - Purpose: Identify the option
        let (name, inline) = match arguments[position].strip_prefix("--") { Some(text) => match text.split_once('=') { Some((left, right)) => (left.to_string(), Some(right.to_string())), None => (text.to_string(), None) }, None => return Err(error_model_usage("option_expected", &format!("Expected an option starting with two hyphens but found {}.", arguments[position]))) };
        // Conditional block: If the option is not allowed for this command, then perform the following actions - Purpose: Reject typos instead of ignoring them
        if !allowed.contains(&name.as_str()) && !SHARED_OPTIONS.contains(&name.as_str()) {
            // Return a usage error to the calling function - Purpose: Name the bad option
            return Err(error_model_usage("unknown_option", &format!("The option --{} is not accepted by {}.", name, command)));
        }
        // Conditional block: Read the value by option kind - Purpose: Booleans take no value
        let value = if BOOLEAN_OPTIONS.contains(&name.as_str()) { inline.unwrap_or_else(|| "true".to_string()) } else if let Some(text) = inline { text } else { position += 1; arguments.get(position).cloned().ok_or_else(|| error_model_usage("option_value_missing", &format!("The option --{} needs a value.", name)))? };
        // Store the option - Purpose: Make it available to the command
        options.insert(name, value);
        // Move to the next argument - Purpose: Continue the loop
        position += 1;
    }
    // Return the parsed arguments to the calling function - Purpose: Give the executor its input
    Ok(CommandArguments { command, options })
}

// Define a function called command_line_option taking arguments and a name - Purpose: Read one option value when present
pub fn command_line_option<'a>(arguments: &'a CommandArguments, name: &str) -> Option<&'a str> {
    // Return the value text to the calling function - Purpose: Give commands a simple getter
    arguments.options.get(name).map(|value| value.as_str())
}

// Define a function called command_line_flag taking arguments and a name - Purpose: Read one boolean option
pub fn command_line_flag(arguments: &CommandArguments, name: &str) -> bool {
    // Return whether the flag was given as true to the calling function - Purpose: Give commands a simple getter
    arguments.options.get(name).is_some_and(|value| value == "true")
}

// Define a function called command_line_required taking arguments and a name - Purpose: Read a required option or fail with a usage error
pub fn command_line_required<'a>(arguments: &'a CommandArguments, name: &str) -> AtlasResult<&'a str> {
    // Return the value or a usage error to the calling function - Purpose: Name the missing option
    command_line_option(arguments, name).ok_or_else(|| error_model_usage("option_missing", &format!("The option --{} is required for {}.", name, arguments.command)))
}

// Define a function called command_line_number taking arguments, a name, and a default - Purpose: Read a whole-number option
pub fn command_line_number(arguments: &CommandArguments, name: &str, default: i64) -> AtlasResult<i64> {
    // Conditional block: Parse the value when present - Purpose: Reject text that is not a non-negative whole number
    match command_line_option(arguments, name) {
        // Match a given value - Purpose: Parse it
        Some(text) => text.parse::<i64>().ok().filter(|number| *number >= 0).ok_or_else(|| error_model_usage("number_invalid", &format!("The option --{} must be a whole number of zero or more.", name))),
        // Match no value - Purpose: Use the default
        None => Ok(default),
    }
}

// Define a function called command_line_failure taking an error and the format - Purpose: Turn an error into a run result
fn command_line_failure(error: &AtlasError, as_json: bool) -> RunResult {
    // Return the result to the calling function - Purpose: Print a short message to standard error and the envelope when JSON was asked for
    RunResult { document: if as_json { report_rendering_canonical_json(&error_model_envelope(error)) } else { String::new() }, exit_code: error_model_exit_code(error), stderr_lines: vec![format!("error: {} ({})", error.message, error.code)], output_location: None }
}

// Define a function called command_line_wants_json taking the raw arguments - Purpose: Decide whether an early error should print an envelope
fn command_line_wants_json(arguments: &[String]) -> bool {
    // Find the position of the output format option - Purpose: Read the format even when parsing failed
    let position = arguments.iter().position(|argument| argument == "--output_format");
    // Return true when the format is absent or json to the calling function - Purpose: Follow the default of JSON
    position.and_then(|index| arguments.get(index + 1)).is_none_or(|format| format == "json")
}

// Define a function called command_line_run taking the arguments and today's date - Purpose: Run one whole command and describe how to finish
pub fn command_line_run(arguments: &[String], today: &str) -> RunResult {
    // Conditional block: If help or version was asked, then perform the following actions - Purpose: Answer without needing an atlas
    if arguments.iter().any(|argument| argument == "--version" || argument == "version") {
        // Return the version text to the calling function - Purpose: Report the program version
        return RunResult { document: "canonical_transform_atlas 0.1.0\n".to_string(), exit_code: 0, stderr_lines: Vec::new(), output_location: None };
    }
    // Parse the arguments - Purpose: Validate the command and options
    let parsed = match command_line_parse(arguments) { Ok(parsed) => parsed, Err(error) => return command_line_failure(&error, command_line_wants_json(arguments)) };
    // Create a flag variable called as_json from the output format option - Purpose: Decide whether errors print an envelope
    let as_json = command_line_option(&parsed, "output_format").is_none_or(|format| format == "json");
    // Run the command - Purpose: Produce the document and exit code
    match command_execution_execute(&parsed, today) {
        // Match success - Purpose: Assemble the result with notices and the summary line
        Ok(outcome) => command_line_finish(&parsed, outcome),
        // Match failure - Purpose: Convert the error into a result
        Err(error) => command_line_failure(&error, as_json),
    }
}

// Define a function called command_line_finish taking arguments and an outcome - Purpose: Add notices, the summary line, and the output location to a successful run
fn command_line_finish(parsed: &CommandArguments, outcome: crate::command_execution::Outcome) -> RunResult {
    // Create a list variable called stderr_lines with the notices unless quiet - Purpose: Report skipped files visibly
    let mut stderr_lines: Vec<String> = if command_line_flag(parsed, "quiet") { Vec::new() } else { outcome.notices.clone() };
    // Create a sink that collects log lines - Purpose: Reuse the observability rule without printing directly
    let mut sink = CollectingSink { lines: Vec::new() };
    // Emit the summary line when the log level asks for it - Purpose: Give one line per run at info level
    observability_emit_summary(&mut sink, command_line_option(parsed, "log_level").unwrap_or("warning"), &observability_summary_line(&parsed.command, outcome.entries_read, outcome.errors, outcome.warnings));
    // Add the collected lines - Purpose: Show the summary
    stderr_lines.extend(sink.lines);
    // Return the run result to the calling function - Purpose: Let main print and exit
    RunResult { document: outcome.document, exit_code: outcome.exit_code, stderr_lines, output_location: command_line_option(parsed, "output_location").map(|text| text.to_string()) }
}

// Describe the derived traits of CollectingSink - Purpose: Allow cheap creation
#[derive(Debug, Default)]
// Define a structure called CollectingSink - Purpose: Keep log lines in memory until the run ends
struct CollectingSink {
    // Define the field lines - Purpose: Hold the collected lines
    lines: Vec<String>,
}

// Describe the implementation of the sink trait - Purpose: Make the collector usable as a sink
impl LogSink for CollectingSink {
    // Define the write operation - Purpose: Store the line
    fn write_line(&mut self, line: &str) {
        // Add the line to the list - Purpose: Keep it for later
        self.lines.push(line.to_string());
    }
}

// Define a function called command_line_deliver taking a result and a storage adapter - Purpose: Store the document at its output location through the adapter
pub fn command_line_deliver(result: &RunResult, storage: &dyn StorageAdapter) -> AtlasResult<()> {
    // Conditional block: If an output location was given, then perform the following actions - Purpose: Write there instead of standard output
    if let Some(location) = &result.output_location {
        // Write the document bytes and return the result to the calling function - Purpose: Store the output
        return storage.write_file(location, result.document.as_bytes());
    }
    // Return success to the calling function - Purpose: Nothing to store
    Ok(())
}
