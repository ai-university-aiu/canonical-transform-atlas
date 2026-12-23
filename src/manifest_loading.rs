// Import the manifest structure and modalities - Purpose: Read and check project manifests
use crate::atlas_model::{ProjectManifest, ATLAS_MODALITIES};
// Import the error helpers - Purpose: Report bad manifests as schema errors
use crate::error_model::{error_model_schema, AtlasResult};
// Import the safe parser - Purpose: Read untrusted manifest text within limits
use crate::safe_parsing::safe_parsing_parse_yaml;

// Define a function called manifest_loading_parse taking bytes and a location - Purpose: Parse and check a project manifest, in YAML or JSON
pub fn manifest_loading_parse(bytes: &[u8], location: &str) -> AtlasResult<ProjectManifest> {
    // Parse the bytes safely into a manifest - Purpose: Reject malformed or hostile files
    let manifest: ProjectManifest = safe_parsing_parse_yaml(bytes, location)?;
    // Conditional block: If the project name is empty, then perform the following actions - Purpose: Insist on an identified project
    if manifest.project_name.trim().is_empty() {
        // Return a schema error to the calling function - Purpose: Name the missing field
        return Err(error_model_schema(location, "The manifest needs a project_name."));
    }
    // Loop block: For each pipeline, repeat the following steps - Purpose: Check every pipeline and transform
    for pipeline in &manifest.pipelines {
        // Conditional block: If the modality is not one of the five, then perform the following actions - Purpose: Reject unknown kinds of data
        if !ATLAS_MODALITIES.contains(&pipeline.modality.as_str()) {
            // Return a schema error to the calling function - Purpose: Name the pipeline with the bad modality
            return Err(error_model_schema(location, &format!("The pipeline {} has a modality that is not tabular, text, audio, image, or video.", pipeline.pipeline_name)));
        }
        // Conditional block: If any transform has no pattern identifier, then perform the following actions - Purpose: Insist that every transform names a pattern
        if pipeline.transforms.iter().any(|transform| transform.pattern_identifier.trim().is_empty()) {
            // Return a schema error to the calling function - Purpose: Name the pipeline with the bad transform
            return Err(error_model_schema(location, &format!("A transform in the pipeline {} has no pattern_identifier.", pipeline.pipeline_name)));
        }
    }
    // Return the manifest to the calling function - Purpose: Give the checks a valid manifest
    Ok(manifest)
}
