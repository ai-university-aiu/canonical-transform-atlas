// Import the atlas types and date helper - Purpose: Check waivers against findings and dates
use crate::atlas_model::{atlas_model_new_finding, Finding, Waiver};
// Import the date parser - Purpose: Compare waiver dates
use crate::date_arithmetic::date_arithmetic_parse;

// Define a constant called WAIVABLE_RULES - Purpose: Name the only rules a waiver may suppress
const WAIVABLE_RULES: [&str; 3] = ["reference_deprecated", "reference_unapproved", "reference_version_mismatch"];

// Describe the derived traits of WaiverStatus - Purpose: Allow comparing and printing in tests
#[derive(Debug, Clone, PartialEq, Eq)]
// Define an enumeration called WaiverStatus - Purpose: Say whether a waiver can be applied
pub enum WaiverStatus {
    // Define the variant Valid - Purpose: The waiver may suppress findings
    Valid,
    // Define the variant Expired - Purpose: The waiver is past its expiry and is void
    Expired,
    // Define the variant Invalid carrying the reason - Purpose: The waiver breaks the waiver rules
    Invalid(String),
}

// Define a function called waiver_handling_validate_waiver taking a waiver, today, and the longest allowed length - Purpose: Decide whether a waiver follows the waiver rules
pub fn waiver_handling_validate_waiver(waiver: &Waiver, as_of_days: i64, maximum_days: i64) -> WaiverStatus {
    // Conditional block: If the owner or reason is empty, then perform the following actions - Purpose: Insist on an accountable person and a reason
    if waiver.owner.trim().is_empty() || waiver.reason.trim().is_empty() {
        // Return Invalid with the reason to the calling function - Purpose: Explain the failure
        return WaiverStatus::Invalid("The waiver needs an owner and a reason.".to_string());
    }
    // Conditional block: If the rule is not one that may be waived, then perform the following actions - Purpose: Never allow reference_missing to be waived
    if !WAIVABLE_RULES.contains(&waiver.rule_identifier.as_str()) {
        // Return Invalid with the reason to the calling function - Purpose: Explain the failure
        return WaiverStatus::Invalid("The waiver names a rule that may not be waived.".to_string());
    }
    // Parse the created and expiry dates - Purpose: Compare them
    let (created, expires) = (date_arithmetic_parse(&waiver.created_on), date_arithmetic_parse(&waiver.expires_on));
    // Conditional block: Match the parsed dates - Purpose: Check the order and the length
    match (created, expires) {
        // Match two valid dates where the expiry is after creation and within the maximum - Purpose: Continue to the expiry check
        (Some(start), Some(end)) if end > start && end - start <= maximum_days => {
            // Conditional block: If the expiry is before today, then perform the following actions - Purpose: Void the waiver
            if end < as_of_days {
                // Return Expired to the calling function - Purpose: Restore the original finding
                return WaiverStatus::Expired;
            }
            // Return Valid to the calling function - Purpose: Allow the waiver to apply
            WaiverStatus::Valid
        }
        // Match every other case - Purpose: Report bad or too long dates
        _ => WaiverStatus::Invalid("The waiver dates must be valid, expiry after creation, and within the maximum waiver length.".to_string()),
    }
}

// Define a function called waiver_handling_apply_waivers taking findings, waivers, today, and the longest length - Purpose: Mark covered findings as waived and report bad waivers
pub fn waiver_handling_apply_waivers(mut findings: Vec<Finding>, waivers: &[Waiver], as_of_days: i64, maximum_days: i64) -> Vec<Finding> {
    // Create a list variable called extra with initial value empty list - Purpose: Collect findings about the waivers themselves
    let mut extra: Vec<Finding> = Vec::new();
    // Loop block: For each waiver, repeat the following steps - Purpose: Validate and apply each waiver
    for waiver in waivers {
        // Choose the rule and message by the waiver status - Purpose: Report problems and apply valid waivers
        match waiver_handling_validate_waiver(waiver, as_of_days, maximum_days) {
            // Match a valid waiver - Purpose: Mark the findings it covers
            WaiverStatus::Valid => waiver_handling_mark_findings(&mut findings, waiver),
            // Match an expired waiver - Purpose: Report it so the owner can renew or remove it
            WaiverStatus::Expired => extra.push(waiver_handling_problem("waiver_expired", waiver, "The waiver is past its expiry date and is void, so the original finding returns.")),
            // Match an invalid waiver - Purpose: Report why it was refused
            WaiverStatus::Invalid(reason) => extra.push(waiver_handling_problem("waiver_invalid", waiver, &reason)),
        }
    }
    // Add the waiver findings to the findings - Purpose: Show them in the report
    findings.extend(extra);
    // Return the findings to the calling function - Purpose: Give the report its final list
    findings
}

// Define a function called waiver_handling_problem taking a rule, a waiver, and a message - Purpose: Build an error finding about a waiver
fn waiver_handling_problem(rule: &str, waiver: &Waiver, message: &str) -> Finding {
    // Create a finding with the rule and message - Purpose: Start the finding
    let mut finding = atlas_model_new_finding(rule, "error", message, "Renew the waiver with a valid owner, reason, and dates, or remove it.");
    // Copy the pattern and pipeline names - Purpose: Say which waiver is meant
    finding.pattern_identifier = waiver.pattern_identifier.clone();
    // Copy the pipeline name - Purpose: Say which pipeline is meant
    finding.pipeline_name = waiver.pipeline_name.clone();
    // Name the location of the problem - Purpose: Let SARIF point somewhere
    finding.location = format!("waivers:{}", waiver.pattern_identifier);
    // Return the finding to the calling function - Purpose: Give the caller the finished finding
    finding
}

// Define a function called waiver_handling_mark_findings taking findings and a valid waiver - Purpose: Mark every finding the waiver covers as waived
fn waiver_handling_mark_findings(findings: &mut [Finding], waiver: &Waiver) {
    // Loop block: For each finding, repeat the following steps - Purpose: Test each finding against the waiver
    for finding in findings.iter_mut() {
        // Conditional block: If the pattern, pipeline, and rule all match, then perform the following actions - Purpose: Cover only what the waiver names
        if finding.pattern_identifier == waiver.pattern_identifier && finding.pipeline_name == waiver.pipeline_name && finding.rule_identifier == waiver.rule_identifier {
            // Mark the finding as waived - Purpose: Show it without failing the run
            finding.waived = true;
            // Record the owner of the waiver - Purpose: Keep the waiver accountable
            finding.waiver_owner = Some(waiver.owner.clone());
            // Record the expiry of the waiver - Purpose: Show when the permission ends
            finding.waiver_expires_on = Some(waiver.expires_on.clone());
        }
    }
}
