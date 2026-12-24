// Import the atlas types - Purpose: Build and read bundles
use crate::atlas_model::{atlas_model_to_value, Atlas, AtlasEntry, AtlasManifest, ChecklistTemplate, Finding, ATLAS_SCHEMA_VERSION};
// Import the validator - Purpose: Refuse to compile an atlas with errors
use crate::atlas_validation::atlas_validation_validate_atlas;
// Import the error helpers - Purpose: Report damaged bundles
use crate::error_model::{error_model_schema, AtlasResult};
// Import the repeated key check - Purpose: Refuse bundles in which an object repeats a key
use crate::repeated_json_key_checking::repeated_json_key_checking_find;
// Import the canonical JSON writer - Purpose: Hash a stable text form
use crate::report_rendering::report_rendering_canonical_json;
// Import the hashing trait and function - Purpose: Compute the SHA-256 bundle hash
use sha2::{Digest, Sha256};
// Import the JSON value type and macro - Purpose: Build the bundle document
use serde_json::{json, Value};

// Define a function called bundle_compilation_hash taking a document without its hash - Purpose: Compute the SHA-256 hash of the canonical text
pub fn bundle_compilation_hash(document: &Value) -> String {
    // Create a hasher over the canonical JSON text - Purpose: Hash a form that does not depend on key order
    let digest = Sha256::digest(report_rendering_canonical_json(document).as_bytes());
    // Return the digest as lowercase hexadecimal to the calling function - Purpose: Give a printable hash
    digest.iter().map(|byte| format!("{:02x}", byte)).collect()
}

// Define a function called bundle_compilation_compile_bundle taking an atlas - Purpose: Produce the bundle document only when the atlas has no errors
pub fn bundle_compilation_compile_bundle(atlas: &Atlas) -> Result<Value, Vec<Finding>> {
    // Validate the atlas first - Purpose: Never bundle a broken atlas
    let findings = atlas_validation_validate_atlas(atlas);
    // Conditional block: If any finding is an error, then perform the following actions - Purpose: Return the findings and write nothing
    if findings.iter().any(|finding| finding.severity == "error") {
        // Return the findings as the failure to the calling function - Purpose: Let the command report them
        return Err(findings);
    }
    // Create a list variable called entries sorted by identifier - Purpose: Make the bundle independent of file order
    let mut entries: Vec<&AtlasEntry> = atlas.entries.iter().collect();
    // Sort the entries - Purpose: Fix the order
    entries.sort_by(|left, right| left.pattern_identifier.cmp(&right.pattern_identifier));
    // Create a document without the hash - Purpose: Hash exactly what will be stored
    let mut document = json!({"schema_version": ATLAS_SCHEMA_VERSION, "atlas_manifest": atlas_model_to_value(&atlas.manifest), "entries": atlas_model_to_value(&entries), "templates": atlas_model_to_value(&atlas.templates)});
    // Compute the hash of the document - Purpose: Let readers detect damage
    let hash = bundle_compilation_hash(&document);
    // Add the hash to the document - Purpose: Complete the bundle
    document["bundle_hash"] = Value::String(hash);
    // Return the bundle to the calling function - Purpose: Give the command its output
    Ok(document)
}

// Define a function called bundle_compilation_parse_bundle taking bytes and a location - Purpose: Read a bundle, check its hash, and return the atlas inside
pub fn bundle_compilation_parse_bundle(bytes: &[u8], location: &str) -> AtlasResult<Atlas> {
    // Conditional block: If any object at any level repeats a key, then perform the following actions - Purpose: Refuse a bundle in which the last value would silently win
    if let Some(repeat) = repeated_json_key_checking_find(bytes) {
        // Return a schema error to the calling function - Purpose: Name the repeated key and its position, with the same category as other malformed bundles
        return Err(error_model_schema(location, &format!("The bundle is refused because an object repeats a key - {}", repeat)));
    }
    // Parse the bytes as JSON - Purpose: Read the document
    let mut document: Value = serde_json::from_slice(bytes).map_err(|failure| error_model_schema(location, &format!("The bundle is not valid JSON: {}", failure)))?;
    // Remove the stored hash from the document - Purpose: Recompute the hash over the same content that was hashed
    let stored = document.as_object_mut().and_then(|map| map.remove("bundle_hash")).and_then(|value| value.as_str().map(|text| text.to_string())).unwrap_or_default();
    // Conditional block: If the stored hash differs from the computed hash, then perform the following actions - Purpose: Refuse damaged or edited bundles
    if stored != bundle_compilation_hash(&document) {
        // Return a schema error to the calling function - Purpose: Name the hash problem
        return Err(error_model_schema(location, "The bundle_hash does not match the bundle content."));
    }
    // Read the manifest, entries, and templates from the document - Purpose: Rebuild the atlas
    let manifest: AtlasManifest = serde_json::from_value(document["atlas_manifest"].clone()).map_err(|failure| error_model_schema(location, &failure.to_string()))?;
    // Read the entries from the document - Purpose: Rebuild the entries
    let entries: Vec<AtlasEntry> = serde_json::from_value(document["entries"].clone()).map_err(|failure| error_model_schema(location, &failure.to_string()))?;
    // Read the templates from the document - Purpose: Rebuild the templates
    let templates: Vec<ChecklistTemplate> = serde_json::from_value(document["templates"].clone()).map_err(|failure| error_model_schema(location, &failure.to_string()))?;
    // Return the atlas to the calling function - Purpose: Give the loader its result
    Ok(Atlas { manifest, entries, templates, load_problems: Vec::new() })
}
