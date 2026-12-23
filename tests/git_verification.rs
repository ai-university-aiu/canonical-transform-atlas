// Import the atlas types - Purpose: Build entries that point at real temporary repositories
use canonical_transform_atlas::atlas_model::{AtlasEntry, ImplementationReference};
// Import the command runner - Purpose: Run verify_implementations end to end
use canonical_transform_atlas::command_line::command_line_run;
// Import the verification pieces - Purpose: Test with the real Git adapter and shell runner
use canonical_transform_atlas::implementation_verification::{implementation_verification_verify_entry, SystemProcessRunner, VerificationOptions};
// Import the Git adapter and trait - Purpose: Resolve real tags
use canonical_transform_atlas::repository_adapter::{GitRepository, RepositoryAdapter};
// Import the process type - Purpose: Call the Git program to build fixtures
use std::process::Command;

// Define a function called git taking a folder and arguments - Purpose: Run Git inside a fixture repository and return its output text
fn git(folder: &std::path::Path, arguments: &[&str]) -> String {
    // Run Git with a fixed identity so no configuration is needed - Purpose: Make fixtures work on any machine
    let output = Command::new("git").args(["-c", "user.name=fixture", "-c", "user.email=fixture@example.invalid", "-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false"]).args(arguments).current_dir(folder).output().expect("git must be installed");
    // Assert that Git succeeded - Purpose: Fail loudly when a fixture cannot be built
    assert!(output.status.success(), "git {:?} failed: {}", arguments, String::from_utf8_lossy(&output.stderr));
    // Return the trimmed output to the calling function - Purpose: Give callers the commit hash
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

// Define a function called make_repository taking a script body - Purpose: Create a repository with one commit, a test script, and the tag v1
fn make_repository(root: &std::path::Path, script: &str) -> (String, String) {
    // Create the repository folder - Purpose: Hold the fixture
    let folder = root.join("canonical_code");
    // Create the folder on disk - Purpose: Prepare for git init
    std::fs::create_dir_all(&folder).unwrap();
    // Initialize the repository - Purpose: Start history
    git(&folder, &["init", "-q"]);
    // Write the test script - Purpose: Give the entry a test command
    std::fs::write(folder.join("check.sh"), script).unwrap();
    // Stage the files - Purpose: Prepare the commit
    git(&folder, &["add", "."]);
    // Commit - Purpose: Create the commit the tag will name
    git(&folder, &["commit", "-q", "-m", "first"]);
    // Tag the commit - Purpose: Create the version tag
    git(&folder, &["tag", "v1"]);
    // Return the location and the commit hash to the calling function - Purpose: Give tests what an atlas entry records
    (folder.to_string_lossy().to_string(), git(&folder, &["rev-parse", "HEAD"]))
}

// Define a function called entry_for taking a location and a commit - Purpose: Build an atlas entry pointing at the fixture
fn entry_for(location: &str, commit: &str) -> AtlasEntry {
    // Return the entry to the calling function - Purpose: Give tests an entry
    AtlasEntry { pattern_identifier: "fixture_pattern".to_string(), implementation_test_command: Some("sh check.sh".to_string()), last_verified_on: "2026-12-01".to_string(), canonical_implementation_reference: ImplementationReference { repository_location: location.to_string(), version_tag: "v1".to_string(), commit_hash: commit.to_string() }, ..Default::default() }
}

// Define a function called options taking a workspace and a timeout - Purpose: Build verification options that run tests
fn options(workspace: &std::path::Path, timeout: u64) -> VerificationOptions {
    // Return the options to the calling function - Purpose: Give tests their settings
    VerificationOptions { run_tests: true, timeout_seconds: timeout, workspace: Some(workspace.to_string_lossy().to_string()), as_of_days: 20_800, maximum_age_days: 90 }
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called a_clean_repository_verifies_and_its_tests_pass - Purpose: Check the happy path against real Git
fn a_clean_repository_verifies_and_its_tests_pass() {
    // Create a temporary folder - Purpose: Hold the fixture
    let root = tempfile::tempdir().unwrap();
    // Build the repository - Purpose: Provide the canonical code
    let (location, commit) = make_repository(root.path(), "exit 0\n");
    // Verify the entry with tests - Purpose: Exercise the real adapters
    let result = implementation_verification_verify_entry(&entry_for(&location, &commit), &GitRepository, &SystemProcessRunner, &options(&root.path().join("workspace"), 20)).unwrap();
    // Assert verified and passed with no findings - Purpose: Prove no clean entry is flagged
    assert_eq!((result.status.as_str(), result.test_outcome.as_str(), result.findings.len()), ("verified", "passed", 0));
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called a_moved_tag_is_an_error - Purpose: Check the stale documentation guard
fn a_moved_tag_is_an_error() {
    // Create a temporary folder - Purpose: Hold the fixture
    let root = tempfile::tempdir().unwrap();
    // Build the repository - Purpose: Provide the canonical code
    let (location, commit) = make_repository(root.path(), "exit 0\n");
    // Add a second commit and move the tag to it - Purpose: Plant the fault
    git(std::path::Path::new(&location), &["commit", "-q", "--allow-empty", "-m", "second"]);
    // Move the tag - Purpose: Plant the fault
    git(std::path::Path::new(&location), &["tag", "-f", "v1"]);
    // Verify the entry - Purpose: Exercise the real adapters
    let result = implementation_verification_verify_entry(&entry_for(&location, &commit), &GitRepository, &SystemProcessRunner, &options(&root.path().join("workspace"), 20)).unwrap();
    // Assert tag_moved and no test run - Purpose: Prove the fault is found
    assert_eq!((result.status.as_str(), result.test_outcome.as_str()), ("tag_moved", "not_run"));
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called failing_and_endless_tests_are_reported - Purpose: Check failed and timed out outcomes with the real runner
fn failing_and_endless_tests_are_reported() {
    // Create a temporary folder - Purpose: Hold the fixture
    let root = tempfile::tempdir().unwrap();
    // Build a repository whose test fails - Purpose: Plant a failing test
    let (location, commit) = make_repository(root.path(), "exit 1\n");
    // Verify the entry - Purpose: Exercise the real adapters
    let failed = implementation_verification_verify_entry(&entry_for(&location, &commit), &GitRepository, &SystemProcessRunner, &options(&root.path().join("workspace"), 20)).unwrap();
    // Assert failed and the finding - Purpose: Prove implementation_tests_failed
    assert!(failed.test_outcome == "failed" && failed.findings.iter().any(|finding| finding.rule_identifier == "implementation_tests_failed"));
    // Create another temporary folder - Purpose: Hold a second fixture
    let second = tempfile::tempdir().unwrap();
    // Build a repository whose test never ends - Purpose: Plant an endless test
    let (location, commit) = make_repository(second.path(), "sleep 30\n");
    // Create a clock variable - Purpose: Prove the limit stops the test early
    let begun = std::time::Instant::now();
    // Verify with a one second limit - Purpose: Exercise the time limit
    let timed = implementation_verification_verify_entry(&entry_for(&location, &commit), &GitRepository, &SystemProcessRunner, &options(&second.path().join("workspace"), 1)).unwrap();
    // Assert timed_out well before the sleep ended - Purpose: Prove the time limit works
    assert!(timed.test_outcome == "timed_out" && begun.elapsed().as_secs() < 20);
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called missing_tags_and_repositories_are_unresolvable_and_annotated_tags_peel - Purpose: Check resolution edge cases
fn missing_tags_and_repositories_are_unresolvable_and_annotated_tags_peel() {
    // Create a temporary folder - Purpose: Hold the fixture
    let root = tempfile::tempdir().unwrap();
    // Build the repository - Purpose: Provide the canonical code
    let (location, commit) = make_repository(root.path(), "exit 0\n");
    // Assert that an unknown tag cannot be resolved - Purpose: Prove the unresolvable case
    assert!(GitRepository.resolve_tag(&location, "v404").is_err());
    // Assert that an unknown repository cannot be resolved - Purpose: Prove the unreachable case
    assert!(GitRepository.resolve_tag("/no/such/repository", "v1").is_err());
    // Assert that a location starting with a hyphen is refused - Purpose: Prove option injection is blocked
    assert!(GitRepository.resolve_tag("--upload-pack=x", "v1").is_err());
    // Create an annotated tag - Purpose: Test peeling
    git(std::path::Path::new(&location), &["tag", "-a", "v2", "-m", "annotated"]);
    // Assert that the annotated tag resolves to the commit, not the tag object - Purpose: Prove peeling
    assert_eq!(GitRepository.resolve_tag(&location, "v2").unwrap(), commit);
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called the_command_finds_a_moved_tag_and_exits_with_one - Purpose: Check verify_implementations end to end
fn the_command_finds_a_moved_tag_and_exits_with_one() {
    // Create a temporary folder - Purpose: Hold the fixtures
    let root = tempfile::tempdir().unwrap();
    // Build the repository - Purpose: Provide the canonical code
    let (location, commit) = make_repository(root.path(), "exit 0\n");
    // Write a one-entry atlas that points at the repository - Purpose: Give the command an atlas
    let atlas = root.path().join("atlas");
    // Create the entries folder - Purpose: Hold the entry file
    std::fs::create_dir_all(atlas.join("entries")).unwrap();
    // Write the manifest - Purpose: Make the atlas loadable
    std::fs::write(atlas.join("atlas.yaml"), "atlas_name: a\natlas_version: '1'\nverification_maximum_age_days: 90\nteams:\n  - team_name: team_a\n").unwrap();
    // Write the entry - Purpose: Point at the fixture
    std::fs::write(atlas.join("entries/fixture_pattern.yaml"), format!("pattern_identifier: fixture_pattern\nname: Fixture\nmodality: tabular\nsummary: S.\nproblem_tags: [t]\nowner_team: team_a\nlifecycle_status: approved\ncanonical_implementation_reference: {{repository_location: \"{}\", version_tag: v1, commit_hash: {}}}\nrecommended_tool: tool\nreview_questions: [\"Q?\"]\nlast_verified_on: 2026-12-01\n", location, commit)).unwrap();
    // Build the argument list - Purpose: Run the command
    let arguments: Vec<String> = ["verify_implementations", "--atlas_location", &atlas.to_string_lossy(), "--as_of_date", "2026-12-23"].iter().map(|word| word.to_string()).collect();
    // Run it on the clean repository - Purpose: Expect success
    assert_eq!(command_line_run(&arguments, "2026-12-23").exit_code, 0);
    // Move the tag - Purpose: Plant the fault
    git(std::path::Path::new(&location), &["commit", "-q", "--allow-empty", "-m", "second"]);
    // Move the tag to the new commit - Purpose: Plant the fault
    git(std::path::Path::new(&location), &["tag", "-f", "v1"]);
    // Run it again - Purpose: Expect the fault to be found
    let result = command_line_run(&arguments, "2026-12-23");
    // Assert exit code one and the rule name in the report - Purpose: Prove the guard
    assert!(result.exit_code == 1 && result.document.contains("implementation_tag_moved"));
    // Run it as SARIF - Purpose: Prove the SARIF format for verification
    let sarif = command_line_run(&[arguments.clone(), vec!["--output_format".to_string(), "sarif".to_string()]].concat(), "2026-12-23");
    // Assert the SARIF version and rule - Purpose: Prove the format
    assert!(sarif.document.contains("\"version\": \"2.1.0\"") && sarif.document.contains("implementation_tag_moved"));
}
