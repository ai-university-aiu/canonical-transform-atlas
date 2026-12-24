// Import the atlas helpers - Purpose: Build small result documents
use crate::atlas_model::{atlas_model_report, ATLAS_MODALITIES, ATLAS_SCHEMA_VERSION};
// Import the bundle compiler - Purpose: Run compile_atlas
use crate::bundle_compilation::{bundle_compilation_check_size, bundle_compilation_compile_bundle};
// Import the command-line helpers - Purpose: Read options
use crate::command_line::{command_line_option, command_line_required, CommandArguments};
// Import the shared execution helpers - Purpose: Load atlases and build outcomes
use crate::command_execution::{command_execution_format, command_execution_guard_write, command_execution_load, command_execution_outcome, Outcome};
// Import the error helpers - Purpose: Report bad options and unbuilt features
use crate::error_model::{error_model_new, error_model_usage, AtlasResult, ErrorKind};
// Import the location chooser - Purpose: Find the storage adapter of an output address
use crate::location_resolution::location_resolution_choose_storage;
// Import the ownership functions - Purpose: Run ownership_map
use crate::ownership_mapping::{ownership_mapping_build_ownership_map, ownership_mapping_render_dot, ownership_mapping_render_replacement_dot};
// Import the renderers - Purpose: Print documents
use crate::report_rendering::{report_rendering_canonical_json, report_rendering_render};
// Import the schema functions - Purpose: Run schemas
use crate::schema_publication::{schema_publication_get, schema_publication_names};
// Import the site builder - Purpose: Run build_site
use crate::site_generation::site_generation_build_site;
// Import the JSON macro - Purpose: Build small documents
use serde_json::json;

// Define a function called command_publishing_dispatch taking arguments - Purpose: Run ownership_map, build_site, compile_atlas, serve, and schemas
pub fn command_publishing_dispatch(arguments: &CommandArguments) -> AtlasResult<Outcome> {
    // Conditional block: Choose the command by name - Purpose: Dispatch
    match arguments.command.as_str() {
        // Match ownership_map - Purpose: Run it
        "ownership_map" => command_publishing_ownership_map(arguments),
        // Match build_site - Purpose: Run it
        "build_site" => command_publishing_build_site(arguments),
        // Match compile_atlas - Purpose: Run it
        "compile_atlas" => command_publishing_compile_atlas(arguments),
        // Match schemas - Purpose: Run it
        "schemas" => command_publishing_schemas(arguments),
        // Match serve - Purpose: Report honestly that the service is not built
        _ => Err(error_model_new(ErrorKind::Configuration, "serve_not_built", "The serve command and its read-only REST interface are not built in version 0.1.0.", "Use the command line program with --output_format json instead.", "serve")),
    }
}

// Define a function called command_publishing_ownership_map taking arguments - Purpose: Run the ownership_map command
fn command_publishing_ownership_map(arguments: &CommandArguments) -> AtlasResult<Outcome> {
    // Load a clean atlas - Purpose: Read the catalog
    let (atlas, notices) = command_execution_load(arguments, true)?;
    // Conditional block: If a modality filter is not valid, then perform the following actions - Purpose: Report a usage error
    if command_line_option(arguments, "modality").is_some_and(|text| !ATLAS_MODALITIES.contains(&text)) {
        // Return a usage error to the calling function - Purpose: Name the valid modalities
        return Err(error_model_usage("unknown_modality", "The modality must be tabular, text, audio, image, or video."));
    }
    // Build the map document - Purpose: Link teams to entries
    let document = ownership_mapping_build_ownership_map(&atlas, command_line_option(arguments, "team_name"), command_line_option(arguments, "modality"));
    // Read the format and graph kind - Purpose: Choose the output
    let (format, kind) = (command_execution_format(arguments), command_line_option(arguments, "graph_kind").unwrap_or("ownership"));
    // Choose the text by format - Purpose: Offer DOT for both graphs
    let text = match (format.as_str(), kind) {
        // Match DOT of the ownership graph - Purpose: Draw teams and entries
        ("dot", "ownership") => ownership_mapping_render_dot(&document),
        // Match DOT of the replacement graph - Purpose: Draw replaced_by edges
        ("dot", "replacement") => ownership_mapping_render_replacement_dot(&atlas),
        // Match the replacement graph in another format - Purpose: Report a usage error
        (_, "replacement") => return Err(error_model_usage("graph_needs_dot", "The replacement graph is only available with --output_format dot.")),
        // Match any other format of the ownership map - Purpose: Use the generic renderer
        _ => report_rendering_render(&document, &format)?,
    };
    // Return the outcome to the calling function - Purpose: Finish the command
    Ok(Outcome { entries_read: atlas.entries.len(), notices, ..command_execution_outcome(text, 0) })
}

// Define a function called command_publishing_build_site taking arguments - Purpose: Run the build_site command
fn command_publishing_build_site(arguments: &CommandArguments) -> AtlasResult<Outcome> {
    // Read the site location and guard it - Purpose: Never write inside the atlas
    let site = command_line_required(arguments, "site_location")?;
    // Check the guard - Purpose: Keep the atlas read-only
    command_execution_guard_write(arguments, site)?;
    // Load a clean atlas - Purpose: Read the catalog
    let (atlas, notices) = command_execution_load(arguments, true)?;
    // Build the site through the adapter - Purpose: Write the pages
    let pages = site_generation_build_site(&atlas, location_resolution_choose_storage(site)?.as_ref(), site.trim_end_matches('/'))?;
    // Build the result document - Purpose: Report what was written
    let document = json!({"schema_version": ATLAS_SCHEMA_VERSION, "site_location": site, "pages_written": pages});
    // Return the outcome to the calling function - Purpose: Finish the command
    Ok(Outcome { entries_read: atlas.entries.len(), notices, ..command_execution_outcome(report_rendering_render(&document, &command_execution_format(arguments))?, 0) })
}

// Define a function called command_publishing_compile_atlas taking arguments - Purpose: Run the compile_atlas command
fn command_publishing_compile_atlas(arguments: &CommandArguments) -> AtlasResult<Outcome> {
    // Read the bundle location and guard it - Purpose: Never write inside the atlas
    let target = command_line_required(arguments, "bundle_location")?;
    // Check the guard - Purpose: Keep the atlas read-only
    command_execution_guard_write(arguments, target)?;
    // Load the atlas without requiring it to be clean - Purpose: Let the validator report malformed files
    let (atlas, notices) = command_execution_load(arguments, false)?;
    // Compile the bundle - Purpose: Succeed only for an error-free atlas
    let bundle = match bundle_compilation_compile_bundle(&atlas) {
        // Match a bundle - Purpose: Continue to write it
        Ok(document) => document,
        // Match findings - Purpose: Print them as a failing report and write nothing
        Err(findings) => return Ok(Outcome { entries_read: atlas.entries.len(), notices, ..command_execution_outcome(report_rendering_render(&atlas_model_report(findings, false, false), &command_execution_format(arguments))?, 1) }),
    };
    // Render the bundle text - Purpose: Know its size before writing
    let text = report_rendering_canonical_json(&bundle);
    // Refuse a bundle that the reader would refuse - Purpose: Never write a bundle that cannot be loaded again
    bundle_compilation_check_size(text.len() as u64, target)?;
    // Write the bundle through the adapter - Purpose: Store it
    location_resolution_choose_storage(target)?.write_file(target, text.as_bytes())?;
    // Build the result document - Purpose: Report the hash
    let document = json!({"schema_version": ATLAS_SCHEMA_VERSION, "bundle_location": target, "bundle_hash": bundle["bundle_hash"], "entry_count": atlas.entries.len()});
    // Return the outcome to the calling function - Purpose: Finish the command
    Ok(Outcome { entries_read: atlas.entries.len(), notices, ..command_execution_outcome(report_rendering_render(&document, &command_execution_format(arguments))?, 0) })
}

// Define a function called command_publishing_schemas taking arguments - Purpose: Run the schemas command
fn command_publishing_schemas(arguments: &CommandArguments) -> AtlasResult<Outcome> {
    // Conditional block: Choose by whether a name was given - Purpose: List names or print one schema
    match command_line_option(arguments, "schema_name") {
        // Match a name - Purpose: Print that schema or report an unknown name
        Some(name) => schema_publication_get(name).map(|text| command_execution_outcome(text.to_string(), 0)).ok_or_else(|| error_model_usage("schema_unknown", &format!("There is no published schema named {}.", name))),
        // Match no name - Purpose: Print the list of names
        None => Ok(command_execution_outcome(report_rendering_canonical_json(&json!({"schema_version": ATLAS_SCHEMA_VERSION, "schema_names": schema_publication_names()})), 0)),
    }
}
