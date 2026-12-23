// Import serde traits and the JSON value type - Purpose: Read and write atlas files and documents
use serde::{Deserialize, Serialize};
// Import the JSON value type and macro - Purpose: Build report documents
use serde_json::{json, Value};

// Define a constant called ATLAS_MODALITIES listing the five modalities in fixed order - Purpose: Give every module one list of valid modalities
pub const ATLAS_MODALITIES: [&str; 5] = ["tabular", "text", "audio", "image", "video"];
// Define a constant called ATLAS_SCHEMA_VERSION - Purpose: Stamp every document with one schema version
pub const ATLAS_SCHEMA_VERSION: &str = "1.0.0";

// Describe the derived traits of Team - Purpose: Allow reading, writing, copying, and printing in tests
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
// Describe the default behavior of Team - Purpose: Let missing fields become empty so validation can report them
#[serde(default)]
// Define a structure called Team - Purpose: Name a group of people that owns patterns
pub struct Team {
    // Define the field team_name - Purpose: Identify the team
    pub team_name: String,
    // Define the field description - Purpose: Say what the team does
    pub description: String,
    // Define the field contact_channel - Purpose: Say where to reach the team
    pub contact_channel: String,
}

// Describe the derived traits of AtlasManifest - Purpose: Allow reading, writing, copying, and printing in tests
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
// Describe the default behavior of AtlasManifest - Purpose: Let missing fields become empty so validation can report them
#[serde(default)]
// Define a structure called AtlasManifest - Purpose: Describe the atlas as a whole
pub struct AtlasManifest {
    // Define the field atlas_name - Purpose: Name the atlas
    pub atlas_name: String,
    // Define the field atlas_version - Purpose: Version the atlas content
    pub atlas_version: String,
    // Define the field schema_version - Purpose: Say which schema the files follow
    pub schema_version: String,
    // Define the field teams - Purpose: List the teams that may own entries
    pub teams: Vec<Team>,
    // Define the field verification_maximum_age_days - Purpose: Set how old a verification may be before it is stale
    pub verification_maximum_age_days: Option<i64>,
    // Define the field maximum_waiver_days - Purpose: Set the longest allowed waiver
    pub maximum_waiver_days: Option<i64>,
}

// Describe the derived traits of ImplementationReference - Purpose: Allow reading, writing, copying, and printing in tests
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
// Describe the default behavior of ImplementationReference - Purpose: Let missing fields become empty so validation can report them
#[serde(default)]
// Define a structure called ImplementationReference - Purpose: Name the exact canonical code
pub struct ImplementationReference {
    // Define the field repository_location - Purpose: Say where the code lives
    pub repository_location: String,
    // Define the field version_tag - Purpose: Name the tag of the approved version
    pub version_tag: String,
    // Define the field commit_hash - Purpose: Record the commit the tag must point at
    pub commit_hash: String,
}

// Describe the derived traits of SkewRisk - Purpose: Allow reading, writing, copying, and printing in tests
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
// Describe the default behavior of SkewRisk - Purpose: Let missing fields become empty so validation can report them
#[serde(default)]
// Define a structure called SkewRisk - Purpose: Describe one known way a pattern goes wrong
pub struct SkewRisk {
    // Define the field risk_identifier - Purpose: Identify the risk
    pub risk_identifier: String,
    // Define the field description - Purpose: Explain the risk
    pub description: String,
    // Define the field severity - Purpose: Rate the risk as low, medium, or high
    pub severity: String,
    // Define the field detection_hint - Purpose: Say how to notice the risk
    pub detection_hint: String,
}

// Describe the derived traits of AtlasEntry - Purpose: Allow reading, writing, copying, and printing in tests
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
// Describe the default behavior of AtlasEntry - Purpose: Let missing fields become empty so validation can report them
#[serde(default)]
// Define a structure called AtlasEntry - Purpose: Hold one approved pattern
pub struct AtlasEntry {
    // Define the field pattern_identifier - Purpose: Identify the pattern
    pub pattern_identifier: String,
    // Define the field name - Purpose: Give the human title
    pub name: String,
    // Define the field modality - Purpose: Say which kind of data the pattern handles
    pub modality: String,
    // Define the field summary - Purpose: Explain the pattern in plain sentences
    pub summary: String,
    // Define the field aliases - Purpose: List other names for the pattern
    pub aliases: Vec<String>,
    // Define the field problem_tags - Purpose: List the problems the pattern solves
    pub problem_tags: Vec<String>,
    // Define the field owner_team - Purpose: Name the owning team
    pub owner_team: String,
    // Define the field lifecycle_status - Purpose: Say whether the pattern is approved, deprecated, or unapproved
    pub lifecycle_status: String,
    // Define the field replacement_pattern_identifier - Purpose: Name the successor of a deprecated pattern
    pub replacement_pattern_identifier: Option<String>,
    // Define the field deprecated_on - Purpose: Record the date of deprecation
    pub deprecated_on: Option<String>,
    // Define the field canonical_implementation_reference - Purpose: Name the exact approved code
    pub canonical_implementation_reference: ImplementationReference,
    // Define the field implementation_test_command - Purpose: Give the command that tests the canonical code
    pub implementation_test_command: Option<String>,
    // Define the field known_skew_risks - Purpose: List the known failure modes
    pub known_skew_risks: Vec<SkewRisk>,
    // Define the field recommended_tool - Purpose: Name the tool or asset the pattern recommends
    pub recommended_tool: String,
    // Define the field review_questions - Purpose: List questions a reviewer should ask
    pub review_questions: Vec<String>,
    // Define the field last_verified_on - Purpose: Record when the reference was last verified
    pub last_verified_on: String,
    // Describe the serialization rule of source_path - Purpose: Keep file locations out of bundles and documents
    #[serde(skip)]
    // Define the field source_path - Purpose: Remember which file the entry came from
    pub source_path: String,
}

// Describe the derived traits of TemplateItem - Purpose: Allow reading, writing, copying, and printing in tests
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
// Describe the default behavior of TemplateItem - Purpose: Let missing fields become empty so validation can report them
#[serde(default)]
// Define a structure called TemplateItem - Purpose: Hold one checklist question from a template
pub struct TemplateItem {
    // Define the field item_identifier - Purpose: Identify the item
    pub item_identifier: String,
    // Define the field text - Purpose: Give the question
    pub text: String,
    // Define the field severity - Purpose: Say whether it is required or recommended
    pub severity: String,
    // Define the field applies_to_modalities - Purpose: Limit the item to some modalities, or none for all
    pub applies_to_modalities: Vec<String>,
}

// Describe the derived traits of ChecklistTemplate - Purpose: Allow reading, writing, copying, and printing in tests
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
// Describe the default behavior of ChecklistTemplate - Purpose: Let missing fields become empty so validation can report them
#[serde(default)]
// Define a structure called ChecklistTemplate - Purpose: Hold a reusable set of checklist items for one audience
pub struct ChecklistTemplate {
    // Define the field template_identifier - Purpose: Identify the template
    pub template_identifier: String,
    // Define the field target_audience - Purpose: Say who the template is for
    pub target_audience: String,
    // Define the field title - Purpose: Give the template a title
    pub title: String,
    // Define the field items - Purpose: List the template items
    pub items: Vec<TemplateItem>,
}

// Describe the derived traits of Waiver - Purpose: Allow reading, writing, copying, and printing in tests
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
// Describe the default behavior of Waiver - Purpose: Let missing fields become empty so validation can report them
#[serde(default)]
// Define a structure called Waiver - Purpose: Hold a time-limited permission to keep using a pattern
pub struct Waiver {
    // Define the field pattern_identifier - Purpose: Name the pattern the waiver covers
    pub pattern_identifier: String,
    // Define the field rule_identifier - Purpose: Name the rule the waiver suppresses
    pub rule_identifier: String,
    // Define the field pipeline_name - Purpose: Name the pipeline the waiver covers
    pub pipeline_name: String,
    // Define the field owner - Purpose: Name the person answerable for the waiver
    pub owner: String,
    // Define the field reason - Purpose: Explain why the waiver exists
    pub reason: String,
    // Define the field created_on - Purpose: Record when the waiver began
    pub created_on: String,
    // Define the field expires_on - Purpose: Record when the waiver ends
    pub expires_on: String,
}

// Describe the derived traits of TransformReference - Purpose: Allow reading, writing, copying, and printing in tests
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
// Describe the default behavior of TransformReference - Purpose: Let missing fields become empty so validation can report them
#[serde(default)]
// Define a structure called TransformReference - Purpose: Name one pattern used by a pipeline
pub struct TransformReference {
    // Define the field transform_name - Purpose: Name the transformation in the pipeline
    pub transform_name: String,
    // Define the field pattern_identifier - Purpose: Name the atlas pattern it uses
    pub pattern_identifier: String,
    // Define the field version_tag - Purpose: Record the pinned version of the canonical code
    pub version_tag: Option<String>,
    // Define the field description - Purpose: Describe the use
    pub description: String,
}

// Describe the derived traits of Pipeline - Purpose: Allow reading, writing, copying, and printing in tests
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
// Describe the default behavior of Pipeline - Purpose: Let missing fields become empty so validation can report them
#[serde(default)]
// Define a structure called Pipeline - Purpose: Hold one pipeline of a project
pub struct Pipeline {
    // Define the field pipeline_name - Purpose: Name the pipeline
    pub pipeline_name: String,
    // Define the field modality - Purpose: Say which kind of data it handles
    pub modality: String,
    // Define the field transforms - Purpose: List the patterns it uses
    pub transforms: Vec<TransformReference>,
}

// Describe the derived traits of ProjectManifest - Purpose: Allow reading, writing, copying, and printing in tests
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
// Describe the default behavior of ProjectManifest - Purpose: Let missing fields become empty so validation can report them
#[serde(default)]
// Define a structure called ProjectManifest - Purpose: Hold a project's pipelines and waivers
pub struct ProjectManifest {
    // Define the field project_name - Purpose: Name the project
    pub project_name: String,
    // Define the field owner_team - Purpose: Name the owning team
    pub owner_team: String,
    // Define the field pipelines - Purpose: List the pipelines
    pub pipelines: Vec<Pipeline>,
    // Define the field waivers - Purpose: List the waivers
    pub waivers: Vec<Waiver>,
}

// Describe the derived traits of Finding - Purpose: Allow reading, writing, copying, and printing in tests
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
// Describe the default behavior of Finding - Purpose: Let missing fields become empty so validation can report them
#[serde(default)]
// Define a structure called Finding - Purpose: Hold one problem reported by a check
pub struct Finding {
    // Define the field rule_identifier - Purpose: Name the rule that produced the finding
    pub rule_identifier: String,
    // Define the field severity - Purpose: Say whether it is an error or a warning
    pub severity: String,
    // Define the field message - Purpose: Explain the problem in plain words
    pub message: String,
    // Define the field remediation - Purpose: Say how to fix it
    pub remediation: String,
    // Define the field location - Purpose: Say where the problem was found
    pub location: String,
    // Define the field pattern_identifier - Purpose: Name the pattern involved
    pub pattern_identifier: String,
    // Define the field pipeline_name - Purpose: Name the pipeline involved
    pub pipeline_name: String,
    // Define the field transform_name - Purpose: Name the transformation involved
    pub transform_name: String,
    // Define the field waived - Purpose: Say whether a valid waiver covers it
    pub waived: bool,
    // Define the field waiver_owner - Purpose: Name the waiver owner when waived
    pub waiver_owner: Option<String>,
    // Define the field waiver_expires_on - Purpose: Name the waiver expiry when waived
    pub waiver_expires_on: Option<String>,
}

// Describe the derived traits of Atlas - Purpose: Allow atlases to be cloned and printed in tests
#[derive(Debug, Clone, Default)]
// Define a structure called Atlas holding everything loaded from one atlas location - Purpose: Give every command one in-memory view of the catalog
pub struct Atlas {
    // Define the field manifest - Purpose: Hold the atlas manifest
    pub manifest: AtlasManifest,
    // Define the field entries - Purpose: Hold every loaded entry
    pub entries: Vec<AtlasEntry>,
    // Define the field templates - Purpose: Hold every checklist template
    pub templates: Vec<ChecklistTemplate>,
    // Define the field load_problems - Purpose: Remember files that could not be read as entries or templates
    pub load_problems: Vec<String>,
}

// Define a function called atlas_model_to_value taking any serializable item - Purpose: Convert typed data into a JSON value without failing
pub fn atlas_model_to_value<T: Serialize>(item: &T) -> Value {
    // Return the converted value or null to the calling function - Purpose: Keep callers free of error handling for a conversion that cannot fail
    serde_json::to_value(item).unwrap_or(Value::Null)
}

// Define a function called atlas_model_find_entry taking an atlas and an identifier - Purpose: Look up one entry by its pattern identifier
pub fn atlas_model_find_entry<'a>(atlas: &'a Atlas, identifier: &str) -> Option<&'a AtlasEntry> {
    // Return the first entry with that identifier to the calling function - Purpose: Answer lookups for references and show
    atlas.entries.iter().find(|entry| entry.pattern_identifier == identifier)
}

// Define a function called atlas_model_new_finding taking a rule, severity, message, and remediation - Purpose: Build a finding with every other field empty
pub fn atlas_model_new_finding(rule: &str, severity: &str, message: &str, remediation: &str) -> Finding {
    // Return the finding to the calling function - Purpose: Give checks one way to create findings
    Finding { rule_identifier: rule.to_string(), severity: severity.to_string(), message: message.to_string(), remediation: remediation.to_string(), ..Finding::default() }
}

// Define a function called atlas_model_sort_findings taking findings - Purpose: Put findings in one fixed order so output is repeatable
pub fn atlas_model_sort_findings(findings: &mut [Finding]) {
    // Sort the findings by location, pipeline, transform, rule, pattern, and message - Purpose: Make output independent of discovery order
    findings.sort_by(|left, right| (&left.location, &left.pipeline_name, &left.transform_name, &left.rule_identifier, &left.pattern_identifier, &left.message).cmp(&(&right.location, &right.pipeline_name, &right.transform_name, &right.rule_identifier, &right.pattern_identifier, &right.message)));
}

// Define a function called atlas_model_report taking findings, strict, and fail_on_warning - Purpose: Build a validation report with a summary and a verdict
pub fn atlas_model_report(mut findings: Vec<Finding>, strict: bool, fail_on_warning: bool) -> Value {
    // Sort the findings - Purpose: Keep the report byte-identical across runs
    atlas_model_sort_findings(&mut findings);
    // Count the errors that no waiver covers - Purpose: Decide the verdict
    let errors = findings.iter().filter(|finding| finding.severity == "error" && !finding.waived).count();
    // Count the warnings that no waiver covers - Purpose: Decide the verdict under strict mode
    let warnings = findings.iter().filter(|finding| finding.severity == "warning" && !finding.waived).count();
    // Count the waived findings - Purpose: Show how many problems were permitted
    let waived = findings.iter().filter(|finding| finding.waived).count();
    // Create a text variable called verdict that fails when errors remain or warnings count - Purpose: Decide pass or fail
    let verdict = if errors > 0 || ((strict || fail_on_warning) && warnings > 0) { "fail" } else { "pass" };
    // Return the report document to the calling function - Purpose: Give every validation command one report shape
    json!({"schema_version": ATLAS_SCHEMA_VERSION, "summary": {"error_count": errors, "warning_count": warnings, "waived_count": waived}, "findings": atlas_model_to_value(&findings), "verdict": verdict})
}
