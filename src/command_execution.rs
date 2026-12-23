// Import the atlas types - Purpose: Work with loaded atlases
use crate::atlas_model::{atlas_model_find_entry, atlas_model_to_value, Atlas, ATLAS_MODALITIES, ATLAS_SCHEMA_VERSION};
// Import the atlas loader - Purpose: Read the atlas
use crate::atlas_loading::{atlas_loading_load_atlas, atlas_loading_require_clean};
// Import the checklist functions - Purpose: Run the checklist command
use crate::checklist_generation::{checklist_generation_build_checklist, checklist_generation_manifest_modalities, checklist_generation_parse_modalities};
// Import the command-line helpers - Purpose: Read options
use crate::command_line::{command_line_flag, command_line_number, command_line_option, command_line_required, CommandArguments};
// Import the date parser - Purpose: Validate the as-of date
use crate::date_arithmetic::date_arithmetic_parse;
// Import the error helpers - Purpose: Report bad options
use crate::error_model::{error_model_envelope, error_model_new, error_model_usage, AtlasResult, ErrorKind};
// Import the location chooser - Purpose: Find the storage adapter of an address
use crate::location_resolution::location_resolution_choose_storage;
// Import the manifest reader - Purpose: Read project manifests
use crate::manifest_loading::manifest_loading_parse;
// Import the matching functions - Purpose: Run search and match
use crate::pattern_matching::{pattern_matching_match_description, pattern_matching_search_entries, MatchOptions, SearchFilters};
// Import the renderers - Purpose: Print documents in the requested format
use crate::report_rendering::{report_rendering_checklist_markdown, report_rendering_render};
// Import the JSON macro - Purpose: Build small documents
use serde_json::json;

// Define a constant called DEFAULT_MATCH_THRESHOLD - Purpose: Hold the default lowest score that counts as a match
pub const DEFAULT_MATCH_THRESHOLD: i64 = 150;
// Define a constant called DEFAULT_AMBIGUITY_MARGIN - Purpose: Hold the default score gap below which a match is ambiguous
pub const DEFAULT_AMBIGUITY_MARGIN: i64 = 40;

// Describe the derived traits of Outcome - Purpose: Allow printing in tests
#[derive(Debug, Clone)]
// Define a structure called Outcome - Purpose: Hold the result of one command
pub struct Outcome {
    // Define the field document - Purpose: Hold the rendered text
    pub document: String,
    // Define the field exit_code - Purpose: Hold the exit code
    pub exit_code: i32,
    // Define the field entries_read - Purpose: Count entries for the summary line
    pub entries_read: usize,
    // Define the field errors - Purpose: Count errors for the summary line
    pub errors: usize,
    // Define the field warnings - Purpose: Count warnings for the summary line
    pub warnings: usize,
    // Define the field notices - Purpose: Hold lines for standard error
    pub notices: Vec<String>,
}

// Define a function called command_execution_outcome taking a document and an exit code - Purpose: Build an outcome with zero counts
pub fn command_execution_outcome(document: String, exit_code: i32) -> Outcome {
    // Return the outcome to the calling function - Purpose: Give commands a short constructor
    Outcome { document, exit_code, entries_read: 0, errors: 0, warnings: 0, notices: Vec::new() }
}

// Define a function called command_execution_format taking arguments - Purpose: Read the output format option with its default
pub fn command_execution_format(arguments: &CommandArguments) -> String {
    // Return the format text to the calling function - Purpose: Default to JSON
    command_line_option(arguments, "output_format").unwrap_or("json").to_string()
}

// Define a function called command_execution_as_of_date taking arguments and today - Purpose: Fix the date used for every date comparison
pub fn command_execution_as_of_date(arguments: &CommandArguments, today: &str) -> AtlasResult<String> {
    // Create a text variable called date from the option or today - Purpose: Allow exact repeats
    let date = command_line_option(arguments, "as_of_date").unwrap_or(today).to_string();
    // Conditional block: If the date is not valid, then perform the following actions - Purpose: Reject bad dates
    if date_arithmetic_parse(&date).is_none() {
        // Return a usage error to the calling function - Purpose: Name the bad date
        return Err(error_model_usage("date_invalid", "The as_of_date must be a real date written as year-month-day."));
    }
    // Return the date to the calling function - Purpose: Give commands their date
    Ok(date)
}

// Define a function called command_execution_load taking arguments and a skip flag - Purpose: Load the atlas named by atlas_location through the right adapter
pub fn command_execution_load(arguments: &CommandArguments, require_clean: bool) -> AtlasResult<(Atlas, Vec<String>)> {
    // Read the atlas location option - Purpose: Know where the atlas lives
    let location = command_line_required(arguments, "atlas_location")?;
    // Choose the storage adapter - Purpose: Hide the address form
    let storage = location_resolution_choose_storage(location)?;
    // Load the atlas - Purpose: Read every file once
    let atlas = atlas_loading_load_atlas(storage.as_ref(), location)?;
    // Conditional block: If the command needs a clean atlas, then perform the following actions - Purpose: Fail visibly on malformed files unless skipping was asked
    let notices = if require_clean { atlas_loading_require_clean(&atlas, command_line_flag(arguments, "allow_invalid_entries"))? } else { Vec::new() };
    // Return the atlas and notices to the calling function - Purpose: Give commands their data
    Ok((atlas, notices))
}

// Define a function called command_execution_read_text taking a location - Purpose: Read a small text or manifest file through the right adapter
pub fn command_execution_read_bytes(location: &str) -> AtlasResult<Vec<u8>> {
    // Return the file bytes to the calling function - Purpose: Share one reader between commands
    location_resolution_choose_storage(location)?.read_file(location)
}

// Define a function called command_execution_guard_write taking arguments, a name, and a target - Purpose: Refuse to write inside the atlas folder so the atlas stays read-only
pub fn command_execution_guard_write(arguments: &CommandArguments, target: &str) -> AtlasResult<()> {
    // Read the atlas location - Purpose: Compare it with the target
    let atlas = command_line_option(arguments, "atlas_location").unwrap_or("").trim_end_matches('/');
    // Conditional block: If the target is the atlas or inside it, then perform the following actions - Purpose: Protect the atlas
    if !atlas.is_empty() && (target == atlas || target.starts_with(&format!("{}/", atlas))) {
        // Return a usage error to the calling function - Purpose: Explain the rule
        return Err(error_model_usage("write_inside_atlas", "Commands never write inside the atlas location. Choose another output location."));
    }
    // Return success to the calling function - Purpose: Allow the write
    Ok(())
}

// Define a function called command_execution_execute taking arguments and today - Purpose: Run the chosen command
pub fn command_execution_execute(arguments: &CommandArguments, today: &str) -> AtlasResult<Outcome> {
    // Conditional block: If an output location is given, then perform the following actions - Purpose: Guard the atlas against writes
    if let Some(target) = command_line_option(arguments, "output_location") {
        // Check the target - Purpose: Keep the atlas read-only
        command_execution_guard_write(arguments, target)?;
    }
    // Conditional block: Choose the command by name - Purpose: Dispatch
    match arguments.command.as_str() {
        // Match search - Purpose: Run it
        "search" => command_execution_search(arguments),
        // Match match - Purpose: Run it
        "match" => command_execution_match(arguments),
        // Match show - Purpose: Run it
        "show" => command_execution_show(arguments),
        // Match checklist - Purpose: Run it
        "checklist" => command_execution_checklist(arguments),
        // Match every other command - Purpose: Hand over to the checking and publishing commands
        _ => crate::command_checking::command_checking_dispatch(arguments, today),
    }
}

// Define a function called command_execution_search taking arguments - Purpose: Run the search command
fn command_execution_search(arguments: &CommandArguments) -> AtlasResult<Outcome> {
    // Load a clean atlas - Purpose: Read the catalog
    let (atlas, notices) = command_execution_load(arguments, true)?;
    // Read the modality filter - Purpose: Validate it
    let modality = command_line_option(arguments, "modality").map(|text| text.to_string());
    // Conditional block: If the modality is not one of the five, then perform the following actions - Purpose: Report a usage error
    if modality.as_ref().is_some_and(|text| !ATLAS_MODALITIES.contains(&text.as_str())) {
        // Return a usage error to the calling function - Purpose: Name the valid modalities
        return Err(error_model_usage("unknown_modality", "The modality must be tabular, text, audio, image, or video."));
    }
    // Create the filters from the options - Purpose: Gather the search settings
    let filters = SearchFilters { modality, problem: command_line_option(arguments, "problem").map(|text| text.to_string()), text: command_line_option(arguments, "text").map(|text| text.to_string()), limit: command_line_number(arguments, "limit", 20)? as usize, include_deprecated: command_line_flag(arguments, "include_deprecated") };
    // Run the search - Purpose: Get the document
    let document = pattern_matching_search_entries(&atlas, &filters);
    // Return the outcome to the calling function - Purpose: Finish the command
    Ok(Outcome { entries_read: atlas.entries.len(), notices, ..command_execution_outcome(report_rendering_render(&document, &command_execution_format(arguments))?, 0) })
}

// Define a function called command_execution_match taking arguments - Purpose: Run the match command
fn command_execution_match(arguments: &CommandArguments) -> AtlasResult<Outcome> {
    // Read the description from the text option or the file option - Purpose: Insist on exactly one source
    let description = match (command_line_option(arguments, "description_text"), command_line_option(arguments, "description_file")) {
        // Match only text - Purpose: Use it
        (Some(text), None) => text.to_string(),
        // Match only a file - Purpose: Read it
        (None, Some(path)) => String::from_utf8_lossy(&command_execution_read_bytes(path)?).to_string(),
        // Match neither or both - Purpose: Report a usage error
        _ => return Err(error_model_usage("description_required", "Give exactly one of --description_text or --description_file.")),
    };
    // Load a clean atlas - Purpose: Read the catalog
    let (atlas, notices) = command_execution_load(arguments, true)?;
    // Create the options from the arguments - Purpose: Gather the tunable numbers
    let options = MatchOptions { threshold: command_line_number(arguments, "match_threshold", DEFAULT_MATCH_THRESHOLD)?, ambiguity_margin: command_line_number(arguments, "ambiguity_margin", DEFAULT_AMBIGUITY_MARGIN)?, limit: command_line_number(arguments, "limit", 3)? as usize };
    // Run the match - Purpose: Get the document
    let document = pattern_matching_match_description(&atlas, &description, &options);
    // Create a number variable called exit_code that is one only when a match was required and none was found - Purpose: Follow the Specification
    let exit_code = if command_line_flag(arguments, "require_match") && document["match_status"] == "no_match" { 1 } else { 0 };
    // Return the outcome to the calling function - Purpose: Finish the command
    Ok(Outcome { entries_read: atlas.entries.len(), notices, ..command_execution_outcome(report_rendering_render(&document, &command_execution_format(arguments))?, exit_code) })
}

// Define a function called command_execution_show taking arguments - Purpose: Run the show command
fn command_execution_show(arguments: &CommandArguments) -> AtlasResult<Outcome> {
    // Read the identifier option - Purpose: Know which entry to show
    let identifier = command_line_required(arguments, "pattern_identifier")?;
    // Load a clean atlas - Purpose: Read the catalog
    let (atlas, notices) = command_execution_load(arguments, true)?;
    // Look up the entry - Purpose: Find it or report that it is unknown
    let entry = match atlas_model_find_entry(&atlas, identifier) {
        // Match a found entry - Purpose: Continue
        Some(found) => found,
        // Match an unknown identifier - Purpose: Print a not-found envelope and exit with one
        None => return Ok(command_execution_outcome(report_rendering_render(&error_model_envelope(&error_model_new(ErrorKind::NotFound, "pattern_unknown", &format!("The pattern {} is not in the atlas.", identifier), "Run search to find the right identifier.", identifier)), &command_execution_format(arguments))?, 1)),
    };
    // Find the owner team record - Purpose: Show who owns the pattern
    let team = atlas.manifest.teams.iter().find(|team| team.team_name == entry.owner_team);
    // Build the document - Purpose: Combine the entry and its team
    let document = json!({"schema_version": ATLAS_SCHEMA_VERSION, "entry": atlas_model_to_value(entry), "owner_team_record": team.map(atlas_model_to_value)});
    // Return the outcome to the calling function - Purpose: Finish the command
    Ok(Outcome { entries_read: atlas.entries.len(), notices, ..command_execution_outcome(report_rendering_render(&document, &command_execution_format(arguments))?, 0) })
}

// Define a function called command_execution_checklist taking arguments - Purpose: Run the checklist command
fn command_execution_checklist(arguments: &CommandArguments) -> AtlasResult<Outcome> {
    // Load a clean atlas - Purpose: Read the catalog
    let (atlas, notices) = command_execution_load(arguments, true)?;
    // Read the manifest when given - Purpose: Tailor the checklist to a project
    let manifest = match command_line_option(arguments, "manifest_location") { Some(path) => Some(manifest_loading_parse(&command_execution_read_bytes(path)?, path)?), None => None };
    // Choose the modalities from the option or the manifest - Purpose: Know which sections to build
    let modalities = match (command_line_option(arguments, "modalities"), &manifest) { (Some(text), _) => checklist_generation_parse_modalities(text)?, (None, Some(project)) => checklist_generation_manifest_modalities(project), (None, None) => return Err(error_model_usage("modality_missing", "Give --modalities or --manifest_location.")) };
    // Build the checklist - Purpose: Compile the document
    let document = checklist_generation_build_checklist(&atlas, &modalities, command_line_option(arguments, "target_audience").unwrap_or("reviewer"), manifest.as_ref())?;
    // Render it - Purpose: Use the Markdown layout for markdown, the generic layouts otherwise
    let format = command_execution_format(arguments);
    // Create the text - Purpose: Pick the renderer
    let text = if format == "markdown" { report_rendering_checklist_markdown(&document) } else { report_rendering_render(&document, &format)? };
    // Create a number variable called exit_code that is one only under strict with an uncovered modality - Purpose: Follow the Specification
    let exit_code = if command_line_flag(arguments, "strict") && document["modalities_without_entries"].as_array().is_some_and(|list| !list.is_empty()) { 1 } else { 0 };
    // Return the outcome to the calling function - Purpose: Finish the command
    Ok(Outcome { entries_read: atlas.entries.len(), notices, ..command_execution_outcome(text, exit_code) })
}
