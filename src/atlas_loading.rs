// Import the atlas types - Purpose: Build the in-memory atlas
use crate::atlas_model::{Atlas, AtlasEntry, AtlasManifest, ChecklistTemplate};
// Import the bundle reader - Purpose: Load single-file atlases
use crate::bundle_compilation::{bundle_compilation_check_size, bundle_compilation_parse_bundle};
// Import the error helpers - Purpose: Report unreadable or hostile atlases
use crate::error_model::{error_model_schema, error_model_storage, AtlasResult};
// Import the safe parser and size limit - Purpose: Parse untrusted files within limits
use crate::safe_parsing::{safe_parsing_parse_yaml, MAXIMUM_FILE_BYTES};
// Import the storage trait - Purpose: Read through the adapter, never directly
use crate::storage_adapter::StorageAdapter;

// Define a function called atlas_loading_join taking a location and a child name - Purpose: Join two path pieces with one slash
fn atlas_loading_join(location: &str, child: &str) -> String {
    // Return the joined text to the calling function - Purpose: Build child locations the same way for every adapter
    format!("{}/{}", location.trim_end_matches('/'), child)
}

// Define a function called atlas_loading_relative taking a location and a full path - Purpose: Compute a safe relative path or refuse a climbing path
fn atlas_loading_relative(location: &str, path: &str) -> AtlasResult<String> {
    // Create a text variable called relative with the location prefix removed - Purpose: Name files relative to the atlas folder
    let relative = path.strip_prefix(location.trim_end_matches('/')).unwrap_or(path).trim_start_matches('/').to_string();
    // Conditional block: If any part of the path is two dots, or the path is absolute, then perform the following actions - Purpose: Refuse paths that climb out of the atlas folder
    if relative.split(['/', '\\']).any(|part| part == "..") || path.starts_with("..") || !path.starts_with(location.trim_end_matches('/')) {
        // Return a schema error to the calling function - Purpose: Name the offending path
        return Err(error_model_schema(path, "The path climbs outside the atlas folder."));
    }
    // Return the relative path to the calling function - Purpose: Give a stable name for the file
    Ok(relative)
}

// Define a function called atlas_loading_extract_header taking text - Purpose: Pull the YAML header out of a Markdown file
fn atlas_loading_extract_header(text: &str) -> Option<String> {
    // Create a text variable called unified with line endings made uniform - Purpose: Treat Windows and Linux files alike
    let unified = text.replace("\r\n", "\n");
    // Strip the opening fence - Purpose: Find where the header starts
    let rest = unified.strip_prefix("---\n")?;
    // Find the closing fence - Purpose: Find where the header ends
    let end = rest.find("\n---")?;
    // Return the header text to the calling function - Purpose: Give the YAML parser its input
    Some(rest[..end].to_string())
}

// Define a function called atlas_loading_read_item taking storage, a path, and the relative name - Purpose: Read one file's bytes, enforcing the size limit
fn atlas_loading_read_item(storage: &dyn StorageAdapter, path: &str, relative: &str) -> AtlasResult<Vec<u8>> {
    // Read the file through the adapter - Purpose: Never touch storage directly
    let bytes = storage.read_file(path)?;
    // Conditional block: If the file is larger than the limit, then perform the following actions - Purpose: Stop at an oversized file
    if bytes.len() > MAXIMUM_FILE_BYTES {
        // Return a schema error to the calling function - Purpose: Name the oversized file
        return Err(error_model_schema(relative, "The file is larger than the allowed size limit."));
    }
    // Return the bytes to the calling function - Purpose: Give the parser its input
    Ok(bytes)
}

// Define a function called atlas_loading_file_bytes_for_yaml taking bytes and a relative name - Purpose: Turn a file into YAML bytes, handling Markdown headers
fn atlas_loading_file_bytes_for_yaml(bytes: Vec<u8>, relative: &str) -> AtlasResult<Vec<u8>> {
    // Conditional block: If the file is not Markdown, then perform the following actions - Purpose: Use plain YAML files as they are
    if !relative.to_lowercase().ends_with(".md") {
        // Return the bytes to the calling function - Purpose: Pass them through
        return Ok(bytes);
    }
    // Decode the text - Purpose: Find the header
    let text = String::from_utf8(bytes).map_err(|_| error_model_schema(relative, "The file is not valid UTF-8 text."))?;
    // Return the header bytes to the calling function - Purpose: Use only the YAML header of the Markdown file
    atlas_loading_extract_header(&text).map(|header| header.into_bytes()).ok_or_else(|| error_model_schema(relative, "The Markdown file has no YAML header."))
}

// Define a function called atlas_loading_load_folder_items taking storage, a location, a folder name, and the atlas - Purpose: Read every entry or template file of one subfolder
fn atlas_loading_load_folder_items(storage: &dyn StorageAdapter, location: &str, folder: &str, atlas: &mut Atlas) -> AtlasResult<()> {
    // Loop block: For each file path in sorted order, repeat the following steps - Purpose: Read each file exactly once
    for path in storage.list_files(&atlas_loading_join(location, folder))? {
        // Compute the safe relative path - Purpose: Refuse climbing paths before reading anything
        let relative = atlas_loading_relative(location, &path)?;
        // Conditional block: If the extension is not one that holds atlas data, then perform the following actions - Purpose: Ignore other files such as notes
        if ![".yaml", ".yml", ".md"].iter().any(|extension| relative.to_lowercase().ends_with(extension)) {
            // Skip to the next iteration of the loop - Purpose: Leave the file alone
            continue;
        }
        // Read the file and turn it into YAML bytes - Purpose: Prepare parsing
        let bytes = atlas_loading_file_bytes_for_yaml(atlas_loading_read_item(storage, &path, &relative)?, &relative);
        // Conditional block: Parse as an entry or a template by folder - Purpose: Record the item or remember the problem
        let outcome: AtlasResult<()> = bytes.and_then(|yaml| if folder == "entries" { safe_parsing_parse_yaml::<AtlasEntry>(&yaml, &relative).map(|mut entry| { entry.source_path = relative.clone(); atlas.entries.push(entry); }) } else { safe_parsing_parse_yaml::<ChecklistTemplate>(&yaml, &relative).map(|template| atlas.templates.push(template)) });
        // Conditional block: If parsing failed, then perform the following actions - Purpose: Remember the file so validate_atlas can report it
        if let Err(failure) = outcome {
            // Add the problem text to the atlas - Purpose: Report skipped files instead of hiding them
            atlas.load_problems.push(format!("{}: {}", relative, failure.message));
        }
    }
    // Return success to the calling function - Purpose: Signal that the folder was read
    Ok(())
}

// Define a function called atlas_loading_load_atlas taking storage and a location - Purpose: Load an atlas folder or bundle file into memory
pub fn atlas_loading_load_atlas(storage: &dyn StorageAdapter, location: &str) -> AtlasResult<Atlas> {
    // Conditional block: If the location is an existing JSON file, then perform the following actions - Purpose: Load a bundle in one read
    if location.ends_with(".json") && storage.file_exists(location) {
        // Ask the storage for the bundle size and apply the bundle limit - Purpose: Refuse an oversized bundle before downloading it, which matters for cloud locations
        bundle_compilation_check_size(storage.file_size(location)?, location)?;
        // Return the atlas inside the bundle to the calling function - Purpose: Support single-file atlases
        return bundle_compilation_parse_bundle(&storage.read_file(location)?, location);
    }
    // Create a text variable called manifest_path for atlas.yaml - Purpose: Find the atlas manifest
    let manifest_path = atlas_loading_join(location, "atlas.yaml");
    // Conditional block: If atlas.yaml is missing, then perform the following actions - Purpose: Stop with a storage error and no partial answer
    if !storage.file_exists(&manifest_path) {
        // Return a storage error to the calling function - Purpose: Say what is missing
        return Err(error_model_storage(location, "The atlas location has no atlas.yaml file."));
    }
    // Read and parse the manifest - Purpose: Learn the teams and limits
    let manifest: AtlasManifest = safe_parsing_parse_yaml(&atlas_loading_read_item(storage, &manifest_path, "atlas.yaml")?, "atlas.yaml")?;
    // Create the atlas with the manifest - Purpose: Prepare to add entries
    let mut atlas = Atlas { manifest, ..Atlas::default() };
    // Read the entries folder - Purpose: Load every entry
    atlas_loading_load_folder_items(storage, location, "entries", &mut atlas)?;
    // Read the templates folder - Purpose: Load every checklist template
    atlas_loading_load_folder_items(storage, location, "templates", &mut atlas)?;
    // Sort entries by identifier and path - Purpose: Make answers independent of file order
    atlas.entries.sort_by(|left, right| (&left.pattern_identifier, &left.source_path).cmp(&(&right.pattern_identifier, &right.source_path)));
    // Return the atlas to the calling function - Purpose: Give commands their data
    Ok(atlas)
}

// Define a function called atlas_loading_require_clean taking an atlas and a flag - Purpose: Stop read commands on malformed files unless skipping was requested
pub fn atlas_loading_require_clean(atlas: &Atlas, allow_invalid_entries: bool) -> AtlasResult<Vec<String>> {
    // Conditional block: If there are problems and skipping is not allowed, then perform the following actions - Purpose: Fail visibly
    if !atlas.load_problems.is_empty() && !allow_invalid_entries {
        // Return a schema error naming the first problem to the calling function - Purpose: Tell the user which file to fix
        return Err(error_model_schema("atlas", &format!("A file could not be read as an atlas item ({}). Run validate_atlas, or pass allow_invalid_entries to skip it.", atlas.load_problems[0])));
    }
    // Return the skip notices to the calling function - Purpose: Report every skipped file
    Ok(atlas.load_problems.iter().map(|problem| format!("Skipped invalid atlas file {}", problem)).collect())
}
