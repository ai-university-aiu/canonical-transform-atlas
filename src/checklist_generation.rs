// Import the atlas types - Purpose: Read entries, templates, and manifests
use crate::atlas_model::{Atlas, ProjectManifest, ATLAS_MODALITIES, ATLAS_SCHEMA_VERSION};
// Import the error helpers - Purpose: Report bad modalities and audiences as usage errors
use crate::error_model::{error_model_usage, AtlasResult};
// Import the text collapsing helper - Purpose: Detect duplicate checklist items
use crate::text_normalization::text_normalization_collapse;
// Import the JSON value type and macro - Purpose: Build the checklist document
use serde_json::{json, Value};

// Define a constant called AUDIENCES listing the valid audiences - Purpose: Reject unknown audiences
const AUDIENCES: [&str; 3] = ["reviewer", "student", "machine_learning_engineer"];

// Define a function called checklist_generation_parse_modalities taking a comma-separated text - Purpose: Turn the modalities option into a validated, ordered, distinct list
pub fn checklist_generation_parse_modalities(text: &str) -> AtlasResult<Vec<String>> {
    // Create a list variable called wanted from the comma-separated parts, trimmed - Purpose: Read each requested modality
    let wanted: Vec<&str> = text.split(',').map(|part| part.trim()).filter(|part| !part.is_empty()).collect();
    // Loop block: For each requested modality, repeat the following steps - Purpose: Reject any modality outside the five
    for modality in &wanted {
        // Conditional block: If the modality is not one of the five, then perform the following actions - Purpose: Report a usage error
        if !ATLAS_MODALITIES.contains(modality) {
            // Return a usage error to the calling function - Purpose: Name the bad modality
            return Err(error_model_usage("unknown_modality", &format!("The modality {} is not one of tabular, text, audio, image, or video.", modality)));
        }
    }
    // Return the modalities in the fixed order to the calling function - Purpose: Make the section order independent of the typed order
    Ok(ATLAS_MODALITIES.iter().filter(|modality| wanted.contains(modality)).map(|modality| modality.to_string()).collect())
}

// Define a function called checklist_generation_manifest_modalities taking a manifest - Purpose: Find the distinct modalities used by a project
pub fn checklist_generation_manifest_modalities(manifest: &ProjectManifest) -> Vec<String> {
    // Return the modalities present, in fixed order, to the calling function - Purpose: Tailor the checklist to the project
    ATLAS_MODALITIES.iter().filter(|modality| manifest.pipelines.iter().any(|pipeline| pipeline.modality == **modality)).map(|modality| modality.to_string()).collect()
}

// Define a function called checklist_generation_remove_duplicate_items taking items - Purpose: Keep only the first of items whose text is the same ignoring case and spacing
pub fn checklist_generation_remove_duplicate_items(items: Vec<Value>) -> Vec<Value> {
    // Create a list variable called seen_keys with initial value empty list - Purpose: Remember the texts already kept
    let mut seen_keys: Vec<String> = Vec::new();
    // Create a list variable called kept_items with initial value empty list - Purpose: Collect the unique items
    let mut kept_items: Vec<Value> = Vec::new();
    // Loop block: For each item, repeat the following steps - Purpose: Examine every item once
    for item in items {
        // Create a text variable called key from the item text - Purpose: Compare texts fairly
        let key = text_normalization_collapse(item["text"].as_str().unwrap_or(""));
        // Conditional block: If the key has not been seen, then perform the following actions - Purpose: Keep the first occurrence only
        if !seen_keys.contains(&key) {
            // Add the key to seen_keys - Purpose: Remember it
            seen_keys.push(key);
            // Add the item to kept_items - Purpose: Keep it
            kept_items.push(item);
        }
    }
    // Return kept_items to the calling function - Purpose: Give the duplicate-free list
    kept_items
}

// Define a function called checklist_generation_section_items taking an atlas, a modality, an audience, and optional referenced identifiers - Purpose: Gather the raw items of one modality section
fn checklist_generation_section_items(atlas: &Atlas, modality: &str, audience: &str, referenced: Option<&Vec<String>>) -> (Vec<Value>, bool) {
    // Create a list variable called items with initial value empty list - Purpose: Collect template and entry items
    let mut items: Vec<Value> = Vec::new();
    // Loop block: For each template of the audience, repeat the following steps - Purpose: Add the general questions first
    for template in atlas.templates.iter().filter(|template| template.target_audience == audience) {
        // Loop block: For each template item that applies to the modality, repeat the following steps - Purpose: Respect the modality limits of items
        for item in template.items.iter().filter(|item| item.applies_to_modalities.is_empty() || item.applies_to_modalities.iter().any(|applies| applies == modality)) {
            // Add the template item to items - Purpose: Include the general question
            items.push(json!({"item_identifier": item.item_identifier, "text": item.text, "severity": item.severity, "source": format!("template:{}", template.template_identifier)}));
        }
    }
    // Create a flag variable called found_entry with initial value false - Purpose: Remember whether the modality has any approved entry
    let mut found_entry = false;
    // Loop block: For each approved entry of the modality in identifier order, repeat the following steps - Purpose: Add the entry questions and skew risk questions
    for entry in atlas.entries.iter().filter(|entry| entry.modality == modality && entry.lifecycle_status == "approved") {
        // Conditional block: If a manifest limits the entries and this one is not referenced, then perform the following actions - Purpose: Keep the checklist focused on what the project uses
        if referenced.is_some_and(|ids| !ids.contains(&entry.pattern_identifier)) {
            // Skip to the next iteration of the loop - Purpose: Leave out unreferenced entries
            continue;
        }
        // Set found_entry to true - Purpose: Record that the modality is covered
        found_entry = true;
        // Add one required item per review question - Purpose: Carry the entry questions into the checklist
        items.extend(entry.review_questions.iter().enumerate().map(|(index, question)| json!({"item_identifier": format!("{}:question:{}", entry.pattern_identifier, index + 1), "text": question, "severity": "required", "source": format!("entry:{}", entry.pattern_identifier)})));
        // Add one recommended item per known skew risk - Purpose: Carry the failure modes into the checklist
        items.extend(entry.known_skew_risks.iter().map(|risk| json!({"item_identifier": format!("{}:risk:{}", entry.pattern_identifier, risk.risk_identifier), "text": format!("Is the risk '{}' ruled out? Hint: {}", risk.description.trim_end_matches('.'), risk.detection_hint), "severity": "recommended", "source": format!("entry:{}", entry.pattern_identifier)})));
    }
    // Return the items and the coverage flag to the calling function - Purpose: Let the caller report empty modalities
    (items, found_entry)
}

// Define a function called checklist_generation_build_checklist taking an atlas, modalities, an audience, and an optional manifest - Purpose: Compile a tailored review checklist
pub fn checklist_generation_build_checklist(atlas: &Atlas, modalities: &[String], audience: &str, manifest: Option<&ProjectManifest>) -> AtlasResult<Value> {
    // Conditional block: If the audience is unknown, then perform the following actions - Purpose: Report a usage error
    if !AUDIENCES.contains(&audience) {
        // Return a usage error to the calling function - Purpose: Name the valid audiences
        return Err(error_model_usage("unknown_audience", "The target_audience must be reviewer, student, or machine_learning_engineer."));
    }
    // Conditional block: If no modality was given, then perform the following actions - Purpose: Refuse an empty checklist request
    if modalities.is_empty() {
        // Return a usage error to the calling function - Purpose: Say what is missing
        return Err(error_model_usage("modality_missing", "No modality was given and the manifest names none."));
    }
    // Create a list variable called referenced from the manifest transforms - Purpose: Limit entry questions to what the project uses
    let referenced: Option<Vec<String>> = manifest.map(|project| project.pipelines.iter().flat_map(|pipeline| pipeline.transforms.iter().map(|transform| transform.pattern_identifier.clone())).collect());
    // Create a list variable called sections and a list called uncovered - Purpose: Collect the output sections and the modalities without entries
    let (mut sections, mut uncovered, mut item_count): (Vec<Value>, Vec<String>, usize) = (Vec::new(), Vec::new(), 0);
    // Loop block: For each modality, repeat the following steps - Purpose: Build one section per modality
    for modality in modalities {
        // Gather the raw items and the coverage flag - Purpose: Prepare the section
        let (items, found_entry) = checklist_generation_section_items(atlas, modality, audience, referenced.as_ref());
        // Remove duplicate items - Purpose: Show each question once
        let items = checklist_generation_remove_duplicate_items(items);
        // Conditional block: If no entry covers the modality, then perform the following actions - Purpose: Report the gap
        if !found_entry {
            // Add the modality to uncovered - Purpose: Let strict mode fail
            uncovered.push(modality.clone());
        }
        // Add the item count of the section to the total - Purpose: Report item_count
        item_count += items.len();
        // Add the section to sections - Purpose: Include it in the document
        sections.push(json!({"modality": modality, "items": items}));
    }
    // Return the checklist document to the calling function - Purpose: Give the checklist command its output
    Ok(json!({"schema_version": ATLAS_SCHEMA_VERSION, "title": format!("Pre-training review checklist for {}", audience), "target_audience": audience, "modalities": modalities, "sections": sections, "item_count": item_count, "modalities_without_entries": uncovered}))
}
