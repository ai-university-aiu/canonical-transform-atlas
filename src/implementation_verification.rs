// Import the atlas types - Purpose: Verify entries and build findings
use crate::atlas_model::{atlas_model_new_finding, AtlasEntry, Finding};
// Import the date parser - Purpose: Measure verification age
use crate::date_arithmetic::date_arithmetic_parse;
// Import the error helpers - Purpose: Report bad options
use crate::error_model::{error_model_usage, AtlasResult};
// Import the repository trait - Purpose: Resolve tags through the adapter
use crate::repository_adapter::RepositoryAdapter;
// Import process types - Purpose: Run test commands with a time limit
use std::process::{Command, Stdio};
// Import time types - Purpose: Enforce the time limit
use std::time::{Duration, Instant};

// Describe the derived traits of TestOutcome - Purpose: Allow comparing and printing in tests
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// Define an enumeration called TestOutcome - Purpose: Name how a test command ended
pub enum TestOutcome {
    // Define the variant Passed - Purpose: The command exited with zero
    Passed,
    // Define the variant Failed - Purpose: The command exited with a non-zero code
    Failed,
    // Define the variant TimedOut - Purpose: The command ran past the time limit and was stopped
    TimedOut,
}

// Define a trait called ProcessRunner - Purpose: Hide how test commands are launched so tests can use fakes
pub trait ProcessRunner {
    // Declare the run operation - Purpose: Run a command in a folder within a time limit
    fn run(&self, command: &str, folder: &str, timeout_seconds: u64) -> TestOutcome;
}

// Describe the derived traits of SystemProcessRunner - Purpose: Allow cheap creation
#[derive(Debug, Clone, Copy, Default)]
// Define a structure called SystemProcessRunner - Purpose: Run commands through the local shell
pub struct SystemProcessRunner;

// Describe the implementation of the runner trait - Purpose: Make the shell runner usable wherever a runner is wanted
impl ProcessRunner for SystemProcessRunner {
    // Define the run operation - Purpose: Start the command with a clean environment and stop it at the time limit
    fn run(&self, command: &str, folder: &str, timeout_seconds: u64) -> TestOutcome {
        // Start the shell with a minimal environment and no input or output - Purpose: Keep the test from reading secrets or blocking
        let started = Command::new("sh").arg("-c").arg(command).current_dir(folder).env_clear().env("PATH", std::env::var("PATH").unwrap_or_default()).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
        // Conditional block: If the shell could not start, then perform the following actions - Purpose: Count it as a failed test
        let mut child = match started { Ok(child) => child, Err(_) => return TestOutcome::Failed };
        // Create a clock variable called begun - Purpose: Measure elapsed time
        let begun = Instant::now();
        // Loop block: Repeat until the command ends or the limit passes - Purpose: Poll without blocking forever
        loop {
            // Conditional block: If the command has ended, then perform the following actions - Purpose: Report its exit code
            if let Ok(Some(status)) = child.try_wait() {
                // Return passed or failed to the calling function - Purpose: Translate the exit code
                return if status.success() { TestOutcome::Passed } else { TestOutcome::Failed };
            }
            // Conditional block: If the time limit has passed, then perform the following actions - Purpose: Stop a command that never ends
            if begun.elapsed() > Duration::from_secs(timeout_seconds) {
                // Stop the command and collect it - Purpose: Leave no zombie process
                let _ = child.kill();
                // Wait for the stopped command - Purpose: Release its resources
                let _ = child.wait();
                // Return timed out to the calling function - Purpose: Report the time limit
                return TestOutcome::TimedOut;
            }
            // Sleep a short while - Purpose: Avoid burning processor time while polling
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

// Describe the derived traits of VerificationOptions - Purpose: Allow cloning in tests
#[derive(Debug, Clone)]
// Define a structure called VerificationOptions - Purpose: Gather the options of verify_implementations
pub struct VerificationOptions {
    // Define the field run_tests - Purpose: Say whether test commands run
    pub run_tests: bool,
    // Define the field timeout_seconds - Purpose: Hold the time limit of a test command
    pub timeout_seconds: u64,
    // Define the field workspace - Purpose: Hold the folder where code is checked out
    pub workspace: Option<String>,
    // Define the field as_of_days - Purpose: Hold today's date as a day count
    pub as_of_days: i64,
    // Define the field maximum_age_days - Purpose: Hold the longest allowed verification age
    pub maximum_age_days: i64,
}

// Describe the derived traits of VerificationResult - Purpose: Allow printing in tests
#[derive(Debug, Clone)]
// Define a structure called VerificationResult - Purpose: Hold the outcome for one entry
pub struct VerificationResult {
    // Define the field pattern_identifier - Purpose: Name the entry
    pub pattern_identifier: String,
    // Define the field status - Purpose: Say verified, unresolvable, or tag_moved
    pub status: String,
    // Define the field test_outcome - Purpose: Say not_run, passed, failed, or timed_out
    pub test_outcome: String,
    // Define the field findings - Purpose: Hold the problems found
    pub findings: Vec<Finding>,
}

// Define a function called implementation_verification_finding taking an entry, a rule, severity, and message - Purpose: Build a verification finding
fn implementation_verification_finding(entry: &AtlasEntry, rule: &str, severity: &str, message: &str) -> Finding {
    // Create a finding with the parts - Purpose: Start the finding
    let mut finding = atlas_model_new_finding(rule, severity, message, "Review the canonical code and update the atlas entry through a reviewed edit.");
    // Set the pattern identifier - Purpose: Say which entry is meant
    finding.pattern_identifier = entry.pattern_identifier.clone();
    // Set the location to the source file of the entry - Purpose: Let SARIF point at the entry file
    finding.location = entry.source_path.clone();
    // Return the finding to the calling function - Purpose: Give the caller the finished finding
    finding
}

// Define a function called implementation_verification_run_tests taking an entry, the adapters, and options - Purpose: Check out the commit and run the entry's test command
fn implementation_verification_run_tests(entry: &AtlasEntry, repository: &dyn RepositoryAdapter, runner: &dyn ProcessRunner, options: &VerificationOptions, commit: &str) -> AtlasResult<TestOutcome> {
    // Read the workspace option or fail - Purpose: Insist on a safe place for checkouts
    let workspace = options.workspace.as_deref().ok_or_else(|| error_model_usage("workspace_required", "The run_tests option needs a workspace_location."))?;
    // Create the checkout folder name inside the workspace - Purpose: Keep tests inside the chosen workspace
    let folder = format!("{}/{}", workspace.trim_end_matches('/'), entry.pattern_identifier);
    // Conditional block: If the folder already exists, then perform the following actions - Purpose: Never reuse or delete an old checkout
    if std::path::Path::new(&folder).exists() {
        // Return a usage error to the calling function - Purpose: Ask for a fresh workspace
        return Err(error_model_usage("workspace_not_fresh", &format!("The folder {} already exists. Use an empty workspace_location.", folder)));
    }
    // Check out the commit - Purpose: Test the exact recorded code
    repository.check_out_commit(&entry.canonical_implementation_reference.repository_location, commit, &folder)?;
    // Run the test command and return its outcome to the calling function - Purpose: Learn whether the canonical tests pass
    Ok(runner.run(entry.implementation_test_command.as_deref().unwrap_or("true"), &folder, options.timeout_seconds))
}

// Define a function called implementation_verification_verify_entry taking an entry, the adapters, and options - Purpose: Resolve one entry's reference and optionally run its tests
pub fn implementation_verification_verify_entry(entry: &AtlasEntry, repository: &dyn RepositoryAdapter, runner: &dyn ProcessRunner, options: &VerificationOptions) -> AtlasResult<VerificationResult> {
    // Create a result variable with initial values - Purpose: Fill it as checks run
    let mut result = VerificationResult { pattern_identifier: entry.pattern_identifier.clone(), status: "verified".to_string(), test_outcome: "not_run".to_string(), findings: Vec::new() };
    // Ask the repository adapter to resolve the tag - Purpose: Find the commit the tag points at today
    let resolved = repository.resolve_tag(&entry.canonical_implementation_reference.repository_location, &entry.canonical_implementation_reference.version_tag);
    // Conditional block: Choose by the outcome of the resolution - Purpose: Record unresolvable, moved, or fine
    match &resolved {
        // Match a failure - Purpose: Report implementation_unresolvable
        Err(failure) => { result.status = "unresolvable".to_string(); result.findings.push(implementation_verification_finding(entry, "implementation_unresolvable", "error", &format!("The canonical code cannot be resolved: {}", failure.message))); }
        // Match a different commit - Purpose: Report implementation_tag_moved
        Ok(commit) if commit != &entry.canonical_implementation_reference.commit_hash => { result.status = "tag_moved".to_string(); result.findings.push(implementation_verification_finding(entry, "implementation_tag_moved", "error", "The tag now points at a different commit than the recorded commit_hash.")); }
        // Match the recorded commit - Purpose: Nothing to report
        Ok(_) => {}
    }
    // Conditional block: If the last verification is too old, then perform the following actions - Purpose: Warn about stale entries
    if date_arithmetic_parse(&entry.last_verified_on).is_some_and(|verified| options.as_of_days - verified > options.maximum_age_days) {
        // Add the entry_verification_stale warning - Purpose: Report it
        result.findings.push(implementation_verification_finding(entry, "entry_verification_stale", "warning", "last_verified_on is older than the verification_maximum_age_days."));
    }
    // Conditional block: If tests were requested, the tag is fine, and a command exists, then perform the following actions - Purpose: Run tests only on request
    if let (true, "verified", Some(_), Ok(commit)) = (options.run_tests, result.status.as_str(), entry.implementation_test_command.as_ref(), &resolved) {
        // Run the tests - Purpose: Learn the outcome
        let outcome = implementation_verification_run_tests(entry, repository, runner, options, commit)?;
        // Record the outcome name - Purpose: Report it
        result.test_outcome = match outcome { TestOutcome::Passed => "passed", TestOutcome::Failed => "failed", TestOutcome::TimedOut => "timed_out" }.to_string();
        // Conditional block: If the tests did not pass, then perform the following actions - Purpose: Report implementation_tests_failed
        if outcome != TestOutcome::Passed {
            // Add the finding - Purpose: Report it
            result.findings.push(implementation_verification_finding(entry, "implementation_tests_failed", "error", "The test command failed or timed out."));
        }
    }
    // Return the result to the calling function - Purpose: Give the command its row
    Ok(result)
}
