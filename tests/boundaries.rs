// Import the atlas types - Purpose: Build entries for fakes to return
use canonical_transform_atlas::atlas_loading::{atlas_loading_load_atlas, atlas_loading_require_clean};
// Import the command-line delivery and result types - Purpose: Test output delivery with a fake store
use canonical_transform_atlas::command_line::{command_line_deliver, RunResult};
// Import the error types - Purpose: Check error kinds
use canonical_transform_atlas::error_model::{error_model_exit_code, error_model_new, error_model_web_status, AtlasResult, ErrorKind};
// Import the verification types - Purpose: Test verification with fakes
use canonical_transform_atlas::implementation_verification::{implementation_verification_verify_entry, ProcessRunner, TestOutcome, VerificationOptions};
// Import the location functions - Purpose: Test scheme selection
use canonical_transform_atlas::location_resolution::{location_resolution_choose_storage, location_resolution_scheme_of, LocationScheme};
// Import the observability types - Purpose: Test the summary line with a fake sink
use canonical_transform_atlas::observability::{observability_emit_summary, observability_summary_line, LogSink};
// Import the repository trait - Purpose: Fake the Git adapter
use canonical_transform_atlas::repository_adapter::RepositoryAdapter;
// Import the site generator - Purpose: Test page writing with a fake store
use canonical_transform_atlas::site_generation::site_generation_build_site;
// Import the storage trait - Purpose: Fake storage
use canonical_transform_atlas::storage_adapter::StorageAdapter;
// Import the cell and map types - Purpose: Record calls inside fakes
use std::cell::RefCell;
// Import the map type - Purpose: Hold fake files
use std::collections::BTreeMap;

// Describe the derived traits of FakeStorage - Purpose: Allow default creation
#[derive(Default)]
// Define a structure called FakeStorage - Purpose: Stand in for a storage service and record the conversation
struct FakeStorage {
    // Define the field files - Purpose: Hold the fake files by path
    files: BTreeMap<String, Vec<u8>>,
    // Define the field calls - Purpose: Record every call in order
    calls: RefCell<Vec<String>>,
}

// Describe the implementation of the storage trait for the fake - Purpose: Let the fake be used wherever storage is wanted
impl StorageAdapter for FakeStorage {
    // Define the read operation - Purpose: Record the call and return the fake bytes
    fn read_file(&self, location: &str) -> AtlasResult<Vec<u8>> {
        // Record the call - Purpose: Let tests check what was read and in which order
        self.calls.borrow_mut().push(format!("read:{}", location));
        // Return the bytes or a storage error to the calling function - Purpose: Behave like a real store
        self.files.get(location).cloned().ok_or_else(|| error_model_new(ErrorKind::Storage, "missing", "missing", "none", location))
    }
    // Define the list operation - Purpose: Record the call and return sorted matching paths
    fn list_files(&self, location: &str) -> AtlasResult<Vec<String>> {
        // Record the call - Purpose: Let tests check listing
        self.calls.borrow_mut().push(format!("list:{}", location));
        // Return the sorted paths under the location to the calling function - Purpose: Behave like a real store
        Ok(self.files.keys().filter(|path| path.starts_with(&format!("{}/", location))).cloned().collect())
    }
    // Define the write operation - Purpose: Record the call so tests can prove that nothing is written
    fn write_file(&self, location: &str, _bytes: &[u8]) -> AtlasResult<()> {
        // Record the call - Purpose: Let tests check writes
        self.calls.borrow_mut().push(format!("write:{}", location));
        // Return success to the calling function - Purpose: Behave like a store that accepts writes
        Ok(())
    }
    // Define the existence check - Purpose: Answer from the fake files
    fn file_exists(&self, location: &str) -> bool {
        // Return whether the file is present to the calling function - Purpose: Behave like a real store
        self.files.contains_key(location)
    }
}

// Define a function called entry_text taking an identifier and line ending - Purpose: Write a valid entry file with a chosen line ending
fn entry_text(identifier: &str, ending: &str) -> Vec<u8> {
    // Create the lines of a minimal valid entry - Purpose: Provide a parsable file
    let lines = ["pattern_identifier: IDENT", "name: Sample", "modality: tabular", "summary: Sample summary.", "problem_tags: [sample_problem]", "owner_team: team_a", "lifecycle_status: approved", "canonical_implementation_reference: {repository_location: r, version_tag: v1, commit_hash: abc1234}", "recommended_tool: tool", "review_questions: [\"Q?\"]", "last_verified_on: 2026-12-01"];
    // Return the joined text to the calling function - Purpose: Give the fake file its bytes
    lines.join(ending).replace("IDENT", identifier).into_bytes()
}

// Define a function called fake_with_atlas taking entry file names - Purpose: Build a fake store holding a small atlas
fn fake_with_atlas(names: &[&str]) -> FakeStorage {
    // Create an empty fake - Purpose: Start the store
    let mut fake = FakeStorage::default();
    // Add the manifest - Purpose: Make the atlas loadable
    fake.files.insert("atlas/atlas.yaml".to_string(), b"atlas_name: a\natlas_version: '1'\nteams:\n  - team_name: team_a\n".to_vec());
    // Loop block: For each name, repeat the following steps - Purpose: Add one entry file each
    for name in names {
        // Add the entry file - Purpose: Provide content
        fake.files.insert(format!("atlas/entries/{}.yaml", name), entry_text(name, "\n"));
    }
    // Return the fake to the calling function - Purpose: Give tests their store
    fake
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called loading_lists_then_reads_each_file_once_in_sorted_order_and_never_writes - Purpose: Check the loader conversation
fn loading_lists_then_reads_each_file_once_in_sorted_order_and_never_writes() {
    // Create a fake with entries given out of order - Purpose: Prove sorting
    let fake = fake_with_atlas(&["zeta", "alpha", "mid"]);
    // Load the atlas - Purpose: Exercise the loader
    let atlas = atlas_loading_load_atlas(&fake, "atlas").unwrap();
    // Assert that three entries were loaded - Purpose: Prove loading
    assert_eq!(atlas.entries.len(), 3);
    // Copy the recorded calls - Purpose: Inspect them
    let calls = fake.calls.borrow().clone();
    // Assert the reads happened once each in sorted order - Purpose: Prove the conversation
    let reads: Vec<&String> = calls.iter().filter(|call| call.starts_with("read:")).collect();
    // Assert the read list - Purpose: Prove order and count
    assert_eq!(reads, vec!["read:atlas/atlas.yaml", "read:atlas/entries/alpha.yaml", "read:atlas/entries/mid.yaml", "read:atlas/entries/zeta.yaml"]);
    // Assert that nothing was written - Purpose: Prove read-only behavior
    assert!(calls.iter().all(|call| !call.starts_with("write:")));
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called an_oversized_file_stops_loading_with_a_schema_error - Purpose: Check the size limit
fn an_oversized_file_stops_loading_with_a_schema_error() {
    // Create a fake with two entries - Purpose: Provide files after the big one
    let mut fake = fake_with_atlas(&["bbb"]);
    // Add an oversized file that sorts first - Purpose: Plant the problem
    fake.files.insert("atlas/entries/aaa.yaml".to_string(), vec![b'x'; 2_000_000]);
    // Load the atlas - Purpose: Exercise the loader
    let error = atlas_loading_load_atlas(&fake, "atlas").unwrap_err();
    // Assert the error kind and exit code - Purpose: Prove a schema error
    assert!(error.kind == ErrorKind::Schema && error_model_exit_code(&error) == 2);
    // Assert that the later file was never read - Purpose: Prove that loading stops at once
    assert!(!fake.calls.borrow().iter().any(|call| call == "read:atlas/entries/bbb.yaml"));
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called a_climbing_path_is_rejected_before_it_is_read - Purpose: Check path safety
fn a_climbing_path_is_rejected_before_it_is_read() {
    // Create a fake holding a file whose path climbs out of the atlas - Purpose: Plant the problem
    let mut fake = fake_with_atlas(&[]);
    // Add the climbing file - Purpose: Plant the problem
    fake.files.insert("atlas/entries/../../secret.yaml".to_string(), b"x: y".to_vec());
    // Load the atlas - Purpose: Exercise the loader
    let error = atlas_loading_load_atlas(&fake, "atlas").unwrap_err();
    // Assert a schema error - Purpose: Prove rejection
    assert_eq!(error.kind, ErrorKind::Schema);
    // Assert that the climbing path was never read - Purpose: Prove it was refused first
    assert!(!fake.calls.borrow().iter().any(|call| call.contains("secret.yaml") && call.starts_with("read:")));
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called both_line_endings_and_missing_final_newlines_give_the_same_atlas - Purpose: Check line ending independence
fn both_line_endings_and_missing_final_newlines_give_the_same_atlas() {
    // Create a fake and add a Windows-style and a Linux-style version in separate atlases - Purpose: Compare them
    let (mut windows, mut linux) = (fake_with_atlas(&[]), fake_with_atlas(&[]));
    // Add the Windows entry - Purpose: Use carriage returns
    windows.files.insert("atlas/entries/e.yaml".to_string(), entry_text("same_entry", "\r\n"));
    // Add the Linux entry with a final newline - Purpose: Use line feeds
    linux.files.insert("atlas/entries/e.yaml".to_string(), [entry_text("same_entry", "\n"), b"\n".to_vec()].concat());
    // Load both - Purpose: Compare the results
    let (left, right) = (atlas_loading_load_atlas(&windows, "atlas").unwrap(), atlas_loading_load_atlas(&linux, "atlas").unwrap());
    // Assert the entries are equal - Purpose: Prove the same answers
    assert_eq!(format!("{:?}", left.entries), format!("{:?}", right.entries));
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called hostile_yaml_is_reported_not_trusted - Purpose: Check the safe parser at the loader boundary
fn hostile_yaml_is_reported_not_trusted() {
    // Create a fake with an alias file and a deeply nested file - Purpose: Plant hostile input
    let mut fake = fake_with_atlas(&["fine"]);
    // Add an alias bomb - Purpose: Plant the expansion attack
    fake.files.insert("atlas/entries/alias.yaml".to_string(), b"a: &x [1,2]\nb: *x\n".to_vec());
    // Add deep nesting - Purpose: Plant the stack attack
    fake.files.insert("atlas/entries/deep.yaml".to_string(), format!("a: {}{}", "[".repeat(60), "]".repeat(60)).into_bytes());
    // Load the atlas - Purpose: Exercise the loader
    let atlas = atlas_loading_load_atlas(&fake, "atlas").unwrap();
    // Assert that both hostile files were remembered as problems and the fine entry loaded - Purpose: Prove isolation of failures
    assert_eq!((atlas.load_problems.len(), atlas.entries.len()), (2, 1));
    // Assert that read commands refuse unless skipping is allowed - Purpose: Prove visible failure
    assert!(atlas_loading_require_clean(&atlas, false).is_err());
    // Assert that skipping reports every skipped file - Purpose: Prove that skips are always reported
    assert_eq!(atlas_loading_require_clean(&atlas, true).unwrap().len(), 2);
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called each_address_form_selects_its_adapter_and_unknown_schemes_are_refused - Purpose: Check location resolution
fn each_address_form_selects_its_adapter_and_unknown_schemes_are_refused() {
    // Assert the scheme of each address form - Purpose: Prove recognition
    assert_eq!(location_resolution_scheme_of("gs://b/p"), LocationScheme::GoogleCloudStorage);
    // Assert the Amazon form - Purpose: Prove recognition
    assert_eq!(location_resolution_scheme_of("s3://b/p"), LocationScheme::AmazonSimpleStorageService);
    // Assert the Azure form - Purpose: Prove recognition
    assert_eq!(location_resolution_scheme_of("abfss://c@a.dfs.core.windows.net/p"), LocationScheme::AzureBlobStorage);
    // Assert the local form - Purpose: Prove recognition
    assert_eq!(location_resolution_scheme_of("some/folder"), LocationScheme::Local);
    // Assert that a local path gets an adapter - Purpose: Prove selection
    assert!(location_resolution_choose_storage("some/folder").is_ok());
    // Assert that a cloud address reports honestly that its adapter is not built - Purpose: Prove the NOT BUILT behavior is a storage error
    assert!(cfg!(feature = "amazon_web_services") || location_resolution_choose_storage("s3://b/p").err().unwrap().code == "cloud_adapter_not_built");
    // Assert that an unknown scheme is a usage error - Purpose: Prove the rule
    assert_eq!(location_resolution_choose_storage("ftp://h/p").err().unwrap().kind, ErrorKind::Usage);
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called error_kinds_map_to_exit_codes_and_web_statuses - Purpose: Check the error model tables
fn error_kinds_map_to_exit_codes_and_web_statuses() {
    // Create a table of kinds with their expected exit codes and web statuses - Purpose: Check every row
    let table = [(ErrorKind::Usage, 2, 400), (ErrorKind::Configuration, 2, 400), (ErrorKind::Schema, 2, 422), (ErrorKind::Storage, 3, 502), (ErrorKind::Authentication, 3, 401), (ErrorKind::Repository, 3, 502), (ErrorKind::NotFound, 2, 404), (ErrorKind::Internal, 4, 500)];
    // Loop block: For each row, repeat the following steps - Purpose: Check it
    for (kind, exit, web) in table {
        // Build an error of the kind - Purpose: Exercise the mapping
        let error = error_model_new(kind, "c", "m", "r", "l");
        // Assert both mappings - Purpose: Prove the tables
        assert_eq!((error_model_exit_code(&error), error_model_web_status(&error)), (exit, web));
    }
}

// Describe the derived traits of FakeRepository - Purpose: Allow default creation
#[derive(Default)]
// Define a structure called FakeRepository - Purpose: Stand in for Git and count calls
struct FakeRepository {
    // Define the field answer - Purpose: Hold the commit to return, or nothing to fail
    answer: Option<String>,
    // Define the field resolve_calls - Purpose: Count how many times a tag was resolved
    resolve_calls: RefCell<usize>,
}

// Describe the implementation of the repository trait for the fake - Purpose: Let the fake be used wherever a repository adapter is wanted
impl RepositoryAdapter for FakeRepository {
    // Define the tag resolution - Purpose: Count the call and return the fixed answer
    fn resolve_tag(&self, repository_location: &str, _version_tag: &str) -> AtlasResult<String> {
        // Count the call - Purpose: Let tests check one call per entry
        *self.resolve_calls.borrow_mut() += 1;
        // Return the answer or a repository error to the calling function - Purpose: Behave like Git
        self.answer.clone().ok_or_else(|| error_model_new(ErrorKind::Repository, "gone", "gone", "none", repository_location))
    }
    // Define the checkout - Purpose: Do nothing but succeed
    fn check_out_commit(&self, _repository_location: &str, _commit_hash: &str, _destination: &str) -> AtlasResult<()> {
        // Return success to the calling function - Purpose: Pretend the checkout worked
        Ok(())
    }
}

// Define a structure called FakeRunner - Purpose: Stand in for the process runner and record the time limit
struct FakeRunner {
    // Define the field outcome - Purpose: Hold the outcome to return
    outcome: TestOutcome,
    // Define the field seen_timeouts - Purpose: Record the time limits passed in
    seen_timeouts: RefCell<Vec<u64>>,
}

// Describe the implementation of the runner trait for the fake - Purpose: Let the fake be used wherever a runner is wanted
impl ProcessRunner for FakeRunner {
    // Define the run operation - Purpose: Record the limit and return the fixed outcome
    fn run(&self, _command: &str, _folder: &str, timeout_seconds: u64) -> TestOutcome {
        // Record the limit - Purpose: Let tests check that the limit was passed on
        self.seen_timeouts.borrow_mut().push(timeout_seconds);
        // Return the outcome to the calling function - Purpose: Behave like a runner
        self.outcome
    }
}

// Define a function called verification_entry - Purpose: Build an entry whose recorded commit is abc1234
fn verification_entry() -> canonical_transform_atlas::atlas_model::AtlasEntry {
    // Return the entry to the calling function - Purpose: Give tests an entry
    canonical_transform_atlas::atlas_model::AtlasEntry { pattern_identifier: "sample".to_string(), implementation_test_command: Some("run tests".to_string()), last_verified_on: "2026-12-01".to_string(), canonical_implementation_reference: canonical_transform_atlas::atlas_model::ImplementationReference { repository_location: "r".to_string(), version_tag: "v1".to_string(), commit_hash: "abc1234".to_string() }, ..Default::default() }
}

// Define a function called options_with taking run_tests and a workspace - Purpose: Build verification options
fn options_with(run_tests: bool, workspace: Option<String>) -> VerificationOptions {
    // Return the options to the calling function - Purpose: Give tests their settings
    VerificationOptions { run_tests, timeout_seconds: 7, workspace, as_of_days: 21_000, maximum_age_days: 90 }
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called verification_reports_moved_unresolvable_and_stale_entries - Purpose: Check verification with a fake repository
fn verification_reports_moved_unresolvable_and_stale_entries() {
    // Create a runner that must never be called here - Purpose: Prove tests run only on request
    let runner = FakeRunner { outcome: TestOutcome::Passed, seen_timeouts: RefCell::new(Vec::new()) };
    // Create a repository that returns the recorded commit - Purpose: Test the good path
    let good = FakeRepository { answer: Some("abc1234".to_string()), ..Default::default() };
    // Verify the entry - Purpose: Exercise the check
    let result = implementation_verification_verify_entry(&verification_entry(), &good, &runner, &options_with(false, None)).unwrap();
    // Assert that the status is verified, the stale rule fires because the as-of day is far later, and one call was made - Purpose: Prove the conversation
    assert_eq!((result.status.as_str(), *good.resolve_calls.borrow(), result.findings[0].rule_identifier.as_str()), ("verified", 1, "entry_verification_stale"));
    // Assert that the runner was not called - Purpose: Prove that tests run only on request
    assert!(runner.seen_timeouts.borrow().is_empty());
    // Create a repository that returns another commit - Purpose: Test the moved tag
    let moved = FakeRepository { answer: Some("fff0000".to_string()), ..Default::default() };
    // Verify the entry - Purpose: Exercise the check
    let result = implementation_verification_verify_entry(&verification_entry(), &moved, &runner, &options_with(false, None)).unwrap();
    // Assert the moved status and rule - Purpose: Prove tag movement is an error
    assert!(result.status == "tag_moved" && result.findings.iter().any(|finding| finding.rule_identifier == "implementation_tag_moved" && finding.severity == "error"));
    // Create a repository that cannot answer - Purpose: Test the unresolvable case
    let gone = FakeRepository::default();
    // Verify the entry - Purpose: Exercise the check
    let result = implementation_verification_verify_entry(&verification_entry(), &gone, &runner, &options_with(false, None)).unwrap();
    // Assert the unresolvable status - Purpose: Prove the rule
    assert!(result.status == "unresolvable" && result.findings.iter().any(|finding| finding.rule_identifier == "implementation_unresolvable"));
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called test_outcomes_map_to_findings_and_the_time_limit_is_passed_on - Purpose: Check test running with a fake runner
fn test_outcomes_map_to_findings_and_the_time_limit_is_passed_on() {
    // Create a repository that returns the recorded commit - Purpose: Reach the test step
    let good = FakeRepository { answer: Some("abc1234".to_string()), ..Default::default() };
    // Create a temporary workspace folder name - Purpose: Provide a fresh folder path
    let workspace = std::env::temp_dir().join(format!("cta_fake_workspace_{}", std::process::id())).to_string_lossy().to_string();
    // Loop block: For each outcome, repeat the following steps - Purpose: Check the mapping
    for (outcome, name, failing) in [(TestOutcome::Passed, "passed", false), (TestOutcome::Failed, "failed", true), (TestOutcome::TimedOut, "timed_out", true)] {
        // Create a runner returning the outcome - Purpose: Fake the process
        let runner = FakeRunner { outcome, seen_timeouts: RefCell::new(Vec::new()) };
        // Verify with tests requested - Purpose: Exercise the check
        let result = implementation_verification_verify_entry(&verification_entry(), &good, &runner, &options_with(true, Some(workspace.clone()))).unwrap();
        // Assert the outcome name and finding presence - Purpose: Prove the mapping
        assert_eq!((result.test_outcome.as_str(), result.findings.iter().any(|finding| finding.rule_identifier == "implementation_tests_failed")), (name, failing));
        // Assert that the limit was passed to the runner - Purpose: Prove the time limit is enforced by the runner
        assert_eq!(*runner.seen_timeouts.borrow(), vec![7]);
    }
    // Assert that asking for tests without a workspace is a usage error - Purpose: Prove tests stay inside a chosen workspace
    let runner = FakeRunner { outcome: TestOutcome::Passed, seen_timeouts: RefCell::new(Vec::new()) };
    // Verify without a workspace - Purpose: Exercise the check
    assert!(implementation_verification_verify_entry(&verification_entry(), &good, &runner, &options_with(true, None)).is_err());
}

// Describe the derived traits of FakeSink - Purpose: Allow default creation
#[derive(Default)]
// Define a structure called FakeSink - Purpose: Stand in for the log destination
struct FakeSink {
    // Define the field lines - Purpose: Hold what was written
    lines: Vec<String>,
}

// Describe the implementation of the sink trait for the fake - Purpose: Let the fake be used wherever a sink is wanted
impl LogSink for FakeSink {
    // Define the write operation - Purpose: Keep the line
    fn write_line(&mut self, line: &str) {
        // Add the line - Purpose: Let tests inspect it
        self.lines.push(line.to_string());
    }
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called a_run_emits_one_summary_line_without_clock_time - Purpose: Check observability
fn a_run_emits_one_summary_line_without_clock_time() {
    // Create a fake sink - Purpose: Capture the line
    let mut sink = FakeSink::default();
    // Build the summary line - Purpose: Provide content
    let line = observability_summary_line("search", 20, 0, 1);
    // Emit it at the default level - Purpose: Prove silence by default
    observability_emit_summary(&mut sink, "warning", &line);
    // Assert that nothing was written - Purpose: Prove the default level is quiet
    assert!(sink.lines.is_empty());
    // Emit it at info level - Purpose: Prove one line is written
    observability_emit_summary(&mut sink, "info", &line);
    // Assert one line without any time field - Purpose: Prove reproducible logs
    assert!(sink.lines.len() == 1 && !sink.lines[0].contains("time") && sink.lines[0].contains("\"command\":\"search\""));
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called delivery_writes_only_when_an_output_location_is_given - Purpose: Check output delivery with a fake store
fn delivery_writes_only_when_an_output_location_is_given() {
    // Create a fake store - Purpose: Record writes
    let fake = FakeStorage::default();
    // Create a result without an output location - Purpose: Test standard output behavior
    let mut result = RunResult { document: "doc".to_string(), exit_code: 0, stderr_lines: Vec::new(), output_location: None };
    // Deliver it - Purpose: Exercise delivery
    command_line_deliver(&result, &fake).unwrap();
    // Assert that nothing was written - Purpose: Prove standard output is the default
    assert!(fake.calls.borrow().is_empty());
    // Give the result an output location - Purpose: Test writing
    result.output_location = Some("out/report.json".to_string());
    // Deliver it - Purpose: Exercise delivery
    command_line_deliver(&result, &fake).unwrap();
    // Assert exactly one write to that location - Purpose: Prove the call
    assert_eq!(*fake.calls.borrow(), vec!["write:out/report.json"]);
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called site_pages_are_written_through_the_adapter_with_safe_names - Purpose: Check site generation with a fake store
fn site_pages_are_written_through_the_adapter_with_safe_names() {
    // Create a fake atlas store with one entry - Purpose: Provide content
    let source = fake_with_atlas(&["alpha"]);
    // Load the atlas - Purpose: Get an atlas
    let mut atlas = atlas_loading_load_atlas(&source, "atlas").unwrap();
    // Give the entry a hostile name and identifier - Purpose: Plant markup and path tricks
    atlas.entries[0].name = "<img src=x onerror=alert(1)>".to_string();
    // Change the identifier - Purpose: Plant a path trick
    atlas.entries[0].pattern_identifier = "../../escape".to_string();
    // Create a fake output store - Purpose: Record writes
    let output = FakeStorage::default();
    // Build the site - Purpose: Exercise generation
    let pages = site_generation_build_site(&atlas, &output, "site").unwrap();
    // Copy the recorded writes - Purpose: Inspect them
    let calls = output.calls.borrow().clone();
    // Assert that every write stays under the site folder and has no dot dot - Purpose: Prove path safety
    assert!(calls.iter().all(|call| call.starts_with("write:site/") && !call.contains("..")));
    // Assert that the search index and the entry pages were written - Purpose: Prove the required files
    assert!(calls.contains(&"write:site/search_index.json".to_string()) && calls.iter().any(|call| call.ends_with("entries/______escape.html")) && pages == calls.len());
}
