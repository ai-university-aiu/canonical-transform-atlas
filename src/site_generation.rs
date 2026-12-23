// Import the atlas types - Purpose: Read entries, modalities, and teams
use crate::atlas_model::{atlas_model_to_value, Atlas, ATLAS_MODALITIES};
// Import the error type - Purpose: Pass storage failures upward
use crate::error_model::AtlasResult;
// Import the renderers - Purpose: Write Markdown and HTML pages with escaping
use crate::report_rendering::{report_rendering_canonical_json, report_rendering_html_escape, report_rendering_render};
// Import the storage trait - Purpose: Write every page through the adapter
use crate::storage_adapter::StorageAdapter;
// Import the JSON macro - Purpose: Build the search index
use serde_json::json;

// Define a function called site_generation_safe_name taking a text - Purpose: Turn a name into a file name that cannot climb out of the site folder
fn site_generation_safe_name(text: &str) -> String {
    // Return the text with every character outside lowercase letters and digits replaced by an underscore to the calling function - Purpose: Block path tricks in file names
    text.to_lowercase().chars().map(|letter| if letter.is_ascii_alphanumeric() { letter } else { '_' }).collect()
}

// Define a function called site_generation_write_pair taking storage, a folder, a name, a title, and a document - Purpose: Write the Markdown and HTML pages of one document
fn site_generation_write_pair(storage: &dyn StorageAdapter, folder: &str, name: &str, document: &serde_json::Value) -> AtlasResult<()> {
    // Write the Markdown page - Purpose: Offer the readable source
    storage.write_file(&format!("{}/{}.md", folder, name), report_rendering_render(document, "markdown")?.as_bytes())?;
    // Write the HTML page and return the result to the calling function - Purpose: Offer the browsable page
    storage.write_file(&format!("{}/{}.html", folder, name), report_rendering_render(document, "html")?.as_bytes())
}

// Define a function called site_generation_build_site taking an atlas, a storage adapter, and a site location - Purpose: Write a static website with pages for entries, modalities, teams, and a search index
pub fn site_generation_build_site(atlas: &Atlas, storage: &dyn StorageAdapter, site_location: &str) -> AtlasResult<usize> {
    // Create a number variable called pages_written with initial value zero - Purpose: Report how many pages were written
    let mut pages_written: usize = 0;
    // Create a list variable called index with initial value empty list - Purpose: Collect the search index rows
    let mut index: Vec<serde_json::Value> = Vec::new();
    // Loop block: For each entry, repeat the following steps - Purpose: Write its pair of pages
    for entry in &atlas.entries {
        // Create a text variable called name from the identifier - Purpose: Name the page file safely
        let name = site_generation_safe_name(&entry.pattern_identifier);
        // Write the entry pages - Purpose: Publish the entry
        site_generation_write_pair(storage, &format!("{}/entries", site_location), &name, &atlas_model_to_value(entry))?;
        // Add the index row - Purpose: Let a script search the site
        index.push(json!({"pattern_identifier": entry.pattern_identifier, "name": entry.name, "modality": entry.modality, "owner_team": entry.owner_team, "problem_tags": entry.problem_tags, "aliases": entry.aliases, "summary": entry.summary, "url": format!("entries/{}.html", name)}));
        // Add two to the page count - Purpose: Count both pages
        pages_written += 2;
    }
    // Loop block: For each modality and each team, repeat the following steps - Purpose: Write grouping pages
    for (folder, names) in [("modalities", ATLAS_MODALITIES.iter().map(|name| name.to_string()).collect::<Vec<String>>()), ("teams", atlas.manifest.teams.iter().map(|team| team.team_name.clone()).collect::<Vec<String>>())] {
        // Loop block: For each group name, repeat the following steps - Purpose: Write one page pair per group
        for group in names {
            // Create a sorted list variable called members with the identifiers in the group - Purpose: List the group entries
            let mut members: Vec<&String> = atlas.entries.iter().filter(|entry| if folder == "modalities" { entry.modality == group } else { entry.owner_team == group }).map(|entry| &entry.pattern_identifier).collect();
            // Sort the members - Purpose: Make output repeatable
            members.sort();
            // Write the group pages - Purpose: Publish the group
            site_generation_write_pair(storage, &format!("{}/{}", site_location, folder), &site_generation_safe_name(&group), &json!({"group": group, "pattern_identifiers": members}))?;
            // Add two to the page count - Purpose: Count both pages
            pages_written += 2;
        }
    }
    // Write the search index - Purpose: Provide the one index file
    storage.write_file(&format!("{}/search_index.json", site_location), report_rendering_canonical_json(&json!(index)).as_bytes())?;
    // Write the home page and return the page count to the calling function - Purpose: Give the site an entry point
    storage.write_file(&format!("{}/index.html", site_location), format!("<!DOCTYPE html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><title>{0}</title></head><body><h1>{0}</h1><p>{1} entries. See search_index.json, entries, modalities, and teams.</p></body></html>\n", report_rendering_html_escape(&atlas.manifest.atlas_name), atlas.entries.len()).as_bytes())?;
    // Return the number of pages written to the calling function - Purpose: Let the command report it
    Ok(pages_written + 2)
}
