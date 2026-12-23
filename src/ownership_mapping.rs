// Import the atlas types - Purpose: Read teams and entries
use crate::atlas_model::{Atlas, ATLAS_SCHEMA_VERSION};
// Import the JSON value type and macro - Purpose: Build the map document
use serde_json::{json, Value};

// Define a function called ownership_mapping_build_ownership_map taking an atlas and optional filters - Purpose: Link each team to the entries it owns
pub fn ownership_mapping_build_ownership_map(atlas: &Atlas, team_name: Option<&str>, modality: Option<&str>) -> Value {
    // Create a list variable called teams from the atlas teams in name order - Purpose: Give every team a record, even with no entries
    let mut teams: Vec<&crate::atlas_model::Team> = atlas.manifest.teams.iter().filter(|team| team_name.is_none_or(|wanted| team.team_name == wanted)).collect();
    // Sort the teams by name - Purpose: Make output repeatable
    teams.sort_by(|left, right| left.team_name.cmp(&right.team_name));
    // Create a list variable called records with one record per team - Purpose: Hold the map rows
    let records: Vec<Value> = teams.iter().map(|team| json!({"team_name": team.team_name, "description": team.description, "contact_channel": team.contact_channel, "pattern_identifiers": ownership_mapping_owned(atlas, &team.team_name, modality)})).collect();
    // Create a list variable called known names of the teams - Purpose: Find entries whose owner is not a known team
    let known: Vec<&String> = atlas.manifest.teams.iter().map(|team| &team.team_name).collect();
    // Create a sorted list variable called orphans of identifiers with unknown owners - Purpose: Never hide an entry without a real owner
    let mut orphans: Vec<&String> = atlas.entries.iter().filter(|entry| !known.contains(&&entry.owner_team) && modality.is_none_or(|wanted| entry.modality == wanted) && team_name.is_none()).map(|entry| &entry.pattern_identifier).collect();
    // Sort the orphans - Purpose: Make output repeatable
    orphans.sort();
    // Return the map document to the calling function - Purpose: Give the ownership_map command its output
    json!({"schema_version": ATLAS_SCHEMA_VERSION, "atlas_name": atlas.manifest.atlas_name, "teams": records, "unowned_pattern_identifiers": orphans})
}

// Define a function called ownership_mapping_owned taking an atlas, a team name, and a modality filter - Purpose: List the sorted identifiers a team owns
fn ownership_mapping_owned(atlas: &Atlas, team_name: &str, modality: Option<&str>) -> Vec<String> {
    // Create a list variable called owned of identifiers that pass the filters - Purpose: Collect the team entries
    let mut owned: Vec<String> = atlas.entries.iter().filter(|entry| entry.owner_team == team_name && modality.is_none_or(|wanted| entry.modality == wanted)).map(|entry| entry.pattern_identifier.clone()).collect();
    // Sort the identifiers - Purpose: Make output repeatable
    owned.sort();
    // Return the identifiers to the calling function - Purpose: Fill the team record
    owned
}

// Define a function called ownership_mapping_dot_escape taking a text - Purpose: Make a text safe inside a DOT quoted string
fn ownership_mapping_dot_escape(text: &str) -> String {
    // Return the text with backslashes, quotes, and newlines escaped to the calling function - Purpose: Prevent atlas text from breaking the graph
    text.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', " ")
}

// Define a function called ownership_mapping_render_dot taking an ownership map document - Purpose: Draw the ownership map as a DOT graph
pub fn ownership_mapping_render_dot(document: &Value) -> String {
    // Create a text variable called graph with the opening line - Purpose: Start the DOT graph
    let mut graph = String::from("digraph ownership {\n");
    // Loop block: For each team record, repeat the following steps - Purpose: Add its node and edges
    for team in document["teams"].as_array().cloned().unwrap_or_default() {
        // Create a text variable called team_node naming the team node - Purpose: Keep team nodes distinct from entry nodes
        let team_node = ownership_mapping_dot_escape(&format!("team:{}", team["team_name"].as_str().unwrap_or("")));
        // Add the team node line - Purpose: Draw a box for the team
        graph.push_str(&format!("  \"{}\" [label=\"{}\", shape=box];\n", team_node, ownership_mapping_dot_escape(team["team_name"].as_str().unwrap_or(""))));
        // Loop block: For each owned pattern, repeat the following steps - Purpose: Draw one owns edge per entry
        for identifier in team["pattern_identifiers"].as_array().cloned().unwrap_or_default() {
            // Add the edge line - Purpose: Link team to entry
            graph.push_str(&format!("  \"{}\" -> \"{}\" [label=\"owns\"];\n", team_node, ownership_mapping_dot_escape(identifier.as_str().unwrap_or(""))));
        }
    }
    // Add the closing brace - Purpose: End the graph
    graph.push_str("}\n");
    // Return the graph to the calling function - Purpose: Give the command its DOT output
    graph
}

// Define a function called ownership_mapping_render_replacement_dot taking an atlas - Purpose: Draw which pattern replaced which as a DOT graph
pub fn ownership_mapping_render_replacement_dot(atlas: &Atlas) -> String {
    // Create a text variable called graph with the opening line - Purpose: Start the DOT graph
    let mut graph = String::from("digraph replacements {\n");
    // Create a sorted list variable called entries with those that name a replacement - Purpose: Draw only real edges, in a fixed order
    let mut entries: Vec<&crate::atlas_model::AtlasEntry> = atlas.entries.iter().filter(|entry| entry.replacement_pattern_identifier.as_deref().is_some_and(|name| !name.is_empty())).collect();
    // Sort the entries by identifier - Purpose: Make output repeatable
    entries.sort_by(|left, right| left.pattern_identifier.cmp(&right.pattern_identifier));
    // Loop block: For each such entry, repeat the following steps - Purpose: Draw one edge each
    for entry in entries {
        // Add the edge line - Purpose: Link the old pattern to its successor
        graph.push_str(&format!("  \"{}\" -> \"{}\" [label=\"replaced_by\"];\n", ownership_mapping_dot_escape(&entry.pattern_identifier), ownership_mapping_dot_escape(entry.replacement_pattern_identifier.as_deref().unwrap_or(""))));
    }
    // Add the closing brace - Purpose: End the graph
    graph.push_str("}\n");
    // Return the graph to the calling function - Purpose: Give the command its DOT output
    graph
}
