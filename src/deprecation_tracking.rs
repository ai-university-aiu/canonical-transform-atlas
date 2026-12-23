// Import the atlas types - Purpose: Check manifests against the atlas
use crate::atlas_model::{atlas_model_find_entry, atlas_model_new_finding, Atlas, Finding, Pipeline, ProjectManifest, TransformReference};
// Import the date parser - Purpose: Turn the as-of date into a day count
use crate::date_arithmetic::date_arithmetic_parse;
// Import the waiver functions - Purpose: Apply waivers after checking
use crate::waiver_handling::waiver_handling_apply_waivers;

// Define a function called deprecation_tracking_check_reference taking an atlas, a pipeline, a transform, and strict - Purpose: Find every problem with one referenced pattern
pub fn deprecation_tracking_check_reference(atlas: &Atlas, pipeline: &Pipeline, transform: &TransformReference, strict: bool) -> Vec<Finding> {
    // Create a list variable called findings with initial value empty list - Purpose: Collect problems for this reference
    let mut findings: Vec<Finding> = Vec::new();
    // Look up the entry named by the transform - Purpose: Find the approved pattern
    let entry = match atlas_model_find_entry(atlas, &transform.pattern_identifier) {
        // Match a found entry - Purpose: Continue checking it
        Some(found) => found,
        // Match a missing entry - Purpose: Report reference_missing and stop
        None => return vec![deprecation_tracking_finding("reference_missing", "error", &format!("The pattern {} is not in the atlas.", transform.pattern_identifier), "Choose an existing pattern or ask the owning team to add one.", pipeline, transform)],
    };
    // Conditional block: If the entry is unapproved, then perform the following actions - Purpose: Flag patterns that were never approved
    if entry.lifecycle_status == "unapproved" {
        // Add the reference_unapproved finding - Purpose: Report it
        findings.push(deprecation_tracking_finding("reference_unapproved", "error", &format!("The pattern {} exists but is not approved.", entry.pattern_identifier), "Use an approved pattern instead.", pipeline, transform));
    }
    // Conditional block: If the entry is deprecated, then perform the following actions - Purpose: Flag retired patterns and name the successor
    if entry.lifecycle_status == "deprecated" {
        // Create a text variable called advice naming the replacement when one exists - Purpose: Tell the reader where to go next
        let advice = match &entry.replacement_pattern_identifier { Some(replacement) if !replacement.is_empty() => format!("Move to the replacement pattern {}.", replacement), _ => "No replacement is named, so ask the owning team.".to_string() };
        // Add the reference_deprecated finding - Purpose: Report it with the advice
        findings.push(deprecation_tracking_finding("reference_deprecated", "error", &format!("The pattern {} is deprecated. {}", entry.pattern_identifier, advice), &advice, pipeline, transform));
    }
    // Conditional block: If the modality differs from the pipeline modality, then perform the following actions - Purpose: Catch patterns used on the wrong kind of data
    if entry.modality != pipeline.modality {
        // Add the reference_modality_mismatch finding - Purpose: Report it
        findings.push(deprecation_tracking_finding("reference_modality_mismatch", "error", &format!("The pattern {} handles {} data but the pipeline handles {} data.", entry.pattern_identifier, entry.modality, pipeline.modality), "Pick a pattern that matches the pipeline modality.", pipeline, transform));
    }
    // Conditional block: If a pinned version differs from the canonical version, then perform the following actions - Purpose: Catch pipelines on an old or unknown version
    if transform.version_tag.as_ref().is_some_and(|pinned| pinned != &entry.canonical_implementation_reference.version_tag) {
        // Create a text variable called severity that is error under strict and warning otherwise - Purpose: Follow the Specification
        let severity = if strict { "error" } else { "warning" };
        // Add the reference_version_mismatch finding - Purpose: Report it
        findings.push(deprecation_tracking_finding("reference_version_mismatch", severity, &format!("The pinned version differs from the canonical version {}.", entry.canonical_implementation_reference.version_tag), "Pin the canonical version tag.", pipeline, transform));
    }
    // Return the findings to the calling function - Purpose: Give the manifest check its list
    findings
}

// Define a function called deprecation_tracking_finding taking the rule parts, a pipeline, and a transform - Purpose: Build a finding with its pipeline and transform context
fn deprecation_tracking_finding(rule: &str, severity: &str, message: &str, remediation: &str, pipeline: &Pipeline, transform: &TransformReference) -> Finding {
    // Create a finding from the rule parts - Purpose: Start the finding
    let mut finding = atlas_model_new_finding(rule, severity, message, remediation);
    // Copy the pattern identifier - Purpose: Say which pattern is involved
    finding.pattern_identifier = transform.pattern_identifier.clone();
    // Copy the pipeline name - Purpose: Say which pipeline is involved
    finding.pipeline_name = pipeline.pipeline_name.clone();
    // Copy the transform name - Purpose: Say which transformation is involved
    finding.transform_name = transform.transform_name.clone();
    // Return the finding to the calling function - Purpose: Give the caller the finished finding
    finding
}

// Define a function called deprecation_tracking_check_manifest taking an atlas, a manifest, a location, the as-of date, and strict - Purpose: Check every reference of a manifest and apply its waivers
pub fn deprecation_tracking_check_manifest(atlas: &Atlas, manifest: &ProjectManifest, manifest_location: &str, as_of_date: &str, strict: bool) -> Vec<Finding> {
    // Create a list variable called findings with initial value empty list - Purpose: Collect every problem
    let mut findings: Vec<Finding> = Vec::new();
    // Loop block: For each pipeline and transform, repeat the following steps - Purpose: Check every reference
    for pipeline in &manifest.pipelines {
        // Loop block: For each transform of the pipeline, repeat the following steps - Purpose: Check each reference
        for transform in &pipeline.transforms {
            // Add the findings of this reference - Purpose: Collect them
            findings.extend(deprecation_tracking_check_reference(atlas, pipeline, transform, strict));
        }
    }
    // Loop block: For each finding, repeat the following steps - Purpose: Record where the manifest lives
    for finding in findings.iter_mut() {
        // Set the location of the finding to the manifest location - Purpose: Let reports and SARIF point at the file
        finding.location = manifest_location.to_string();
    }
    // Create a number variable called as_of_days from the date - Purpose: Compare waiver dates
    let as_of_days = date_arithmetic_parse(as_of_date).unwrap_or(0);
    // Create a number variable called maximum_days from the atlas manifest or ninety - Purpose: Apply the maximum waiver length
    let maximum_days = atlas.manifest.maximum_waiver_days.unwrap_or(90);
    // Return the findings with waivers applied to the calling function - Purpose: Give the report its findings
    waiver_handling_apply_waivers(findings, &manifest.waivers, as_of_days, maximum_days).into_iter().map(|mut finding| { if finding.location.is_empty() { finding.location = manifest_location.to_string(); } finding }).collect()
}
