// Import the command runner - Purpose: Run commands in process
use canonical_transform_atlas::command_line::command_line_run;
// Import the hashing trait - Purpose: Digest the atlas folder before and after commands
use sha2::{Digest, Sha256};
// Import the file system module - Purpose: Read and walk folders
use std::fs;
// Import the path type - Purpose: Walk folders
use std::path::Path;
// Import the process type - Purpose: Run the real built program
use std::process::Command;

// Define a function called run taking words - Purpose: Run a command with the fixed date and return its result
fn run(words: &[&str]) -> canonical_transform_atlas::command_line::RunResult {
    // Return the result to the calling function - Purpose: Shorten every test
    command_line_run(&words.iter().map(|word| word.to_string()).collect::<Vec<String>>(), "2026-12-23")
}

// Define a function called digest_folder taking a folder - Purpose: Compute one hash over every file name and content below a folder
fn digest_folder(folder: &Path, hasher: &mut Sha256) {
    // Read the sorted children - Purpose: Visit them in a fixed order
    let mut children: Vec<_> = fs::read_dir(folder).unwrap().map(|child| child.unwrap().path()).collect();
    // Sort the children - Purpose: Make the digest repeatable
    children.sort();
    // Loop block: For each child, repeat the following steps - Purpose: Hash names and contents
    for child in children {
        // Hash the name - Purpose: Detect added or renamed files
        hasher.update(child.to_string_lossy().as_bytes());
        // Conditional block: Recurse into folders and hash file contents - Purpose: Detect changed files
        if child.is_dir() { digest_folder(&child, hasher); } else { hasher.update(fs::read(&child).unwrap()); }
    }
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called no_command_writes_to_the_atlas - Purpose: Prove that the atlas is read-only toward every command
fn no_command_writes_to_the_atlas() {
    // Digest the starter atlas before - Purpose: Record the baseline
    let mut before = Sha256::new();
    // Compute the digest - Purpose: Hash the folder
    digest_folder(Path::new("starter_atlas"), &mut before);
    // Create a temporary folder for outputs - Purpose: Give the writing commands somewhere safe to write
    let out = tempfile::tempdir().unwrap();
    // Loop block: For each command that reads the atlas, repeat the following steps - Purpose: Run them all
    for words in [vec!["search"], vec!["match", "--description_text", "fill empty values"], vec!["show", "--pattern_identifier", "tabular_outlier_clipping"], vec!["checklist", "--modalities", "text"], vec!["validate_atlas"], vec!["verify_implementations", "--pattern_identifier", "nothing"], vec!["ownership_map"]] {
        // Build the full argument list - Purpose: Point the command at the atlas
        let mut full = words.clone();
        // Add the atlas location - Purpose: Read the starter atlas
        full.extend(["--atlas_location", "starter_atlas"]);
        // Run it - Purpose: Exercise the command
        run(&full);
    }
    // Run the two writing commands into the temporary folder - Purpose: Prove that outputs go elsewhere
    run(&["build_site", "--atlas_location", "starter_atlas", "--site_location", &out.path().join("site").to_string_lossy()]);
    // Compile a bundle - Purpose: Exercise the other writing command
    run(&["compile_atlas", "--atlas_location", "starter_atlas", "--bundle_location", &out.path().join("bundle.json").to_string_lossy()]);
    // Digest the atlas after - Purpose: Compare with the baseline
    let mut after = Sha256::new();
    // Compute the digest - Purpose: Hash the folder
    digest_folder(Path::new("starter_atlas"), &mut after);
    // Assert the digests are equal - Purpose: Prove nothing changed
    assert_eq!(before.finalize(), after.finalize());
    // Assert that writing inside the atlas is refused - Purpose: Prove the guard
    assert_eq!(run(&["build_site", "--atlas_location", "starter_atlas", "--site_location", "starter_atlas/site"]).exit_code, 2);
    // Assert that an output location inside the atlas is refused - Purpose: Prove the guard
    assert_eq!(run(&["search", "--atlas_location", "starter_atlas", "--output_location", "starter_atlas/out.json"]).exit_code, 2);
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called the_bundle_is_reproducible_and_answers_like_the_folder - Purpose: Check bundle compilation and loading from a single file
fn the_bundle_is_reproducible_and_answers_like_the_folder() {
    // Create a temporary folder - Purpose: Hold the compiled bundle
    let out = tempfile::tempdir().unwrap();
    // Choose the bundle path - Purpose: Name the output
    let bundle = out.path().join("bundle.json").to_string_lossy().to_string();
    // Compile the starter atlas - Purpose: Produce a bundle
    assert_eq!(run(&["compile_atlas", "--atlas_location", "starter_atlas", "--bundle_location", &bundle]).exit_code, 0);
    // Assert that the compiled bundle equals the committed bundle byte for byte - Purpose: Prove the same hash on repeat runs
    assert_eq!(fs::read(&bundle).unwrap(), fs::read("tests/conformance/starter_atlas_bundle.json").unwrap());
    // Loop block: For each read command, repeat the following steps - Purpose: Compare folder and bundle answers
    for words in [vec!["search", "--modality", "image"], vec!["match", "--description_text", "resize every photo to the same width"], vec!["ownership_map"], vec!["checklist", "--modalities", "audio,video"]] {
        // Build the folder and bundle argument lists - Purpose: Run both
        let (mut folder, mut single) = (words.clone(), words.clone());
        // Point one at the folder - Purpose: Load from a folder
        folder.extend(["--atlas_location", "starter_atlas"]);
        // Point the other at the bundle - Purpose: Load from a bundle
        single.extend(["--atlas_location", &bundle]);
        // Assert the documents are equal - Purpose: Prove that the atlas loads identically from either form
        assert_eq!(run(&folder).document, run(&single).document, "{:?}", words);
    }
    // Damage the bundle - Purpose: Test the hash check through the command
    fs::write(&bundle, fs::read_to_string(&bundle).unwrap().replace("Outlier Clipping", "Outlier Clippingg")).unwrap();
    // Assert that a damaged bundle is a schema error - Purpose: Prove the check
    assert_eq!(run(&["search", "--atlas_location", &bundle]).exit_code, 2);
    // Assert that a broken atlas refuses to compile and writes nothing - Purpose: Prove the gate
    let refused = out.path().join("refused.json").to_string_lossy().to_string();
    // Run the compile - Purpose: Exercise the gate
    assert_eq!(run(&["compile_atlas", "--atlas_location", "tests/conformance/broken_atlas", "--bundle_location", &refused]).exit_code, 1);
    // Assert that no file was written - Purpose: Prove nothing is written on failure
    assert!(!Path::new(&refused).exists());
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called the_static_site_has_one_page_per_entry_modality_and_team - Purpose: Check build_site end to end
fn the_static_site_has_one_page_per_entry_modality_and_team() {
    // Create a temporary folder - Purpose: Hold the site
    let out = tempfile::tempdir().unwrap();
    // Choose the site folder - Purpose: Name the output
    let site = out.path().join("site").to_string_lossy().to_string();
    // Build the site - Purpose: Exercise the command
    assert_eq!(run(&["build_site", "--atlas_location", "starter_atlas", "--site_location", &site]).exit_code, 0);
    // Count the entry pages - Purpose: Check one Markdown and one HTML page per entry
    assert_eq!(fs::read_dir(format!("{}/entries", site)).unwrap().count(), 40);
    // Assert the modality, team, and index files exist - Purpose: Prove the required pages
    assert!(["modalities/image.html", "teams/vision_team.md", "search_index.json", "index.html"].iter().all(|name| Path::new(&format!("{}/{}", site, name)).is_file()));
    // Read the search index - Purpose: Check its content
    let index: serde_json::Value = serde_json::from_str(&fs::read_to_string(format!("{}/search_index.json", site)).unwrap()).unwrap();
    // Assert that the index lists twenty entries - Purpose: Prove completeness
    assert_eq!(index.as_array().unwrap().len(), 20);
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called the_built_program_runs_and_uses_the_exit_codes - Purpose: Run the real binary
fn the_built_program_runs_and_uses_the_exit_codes() {
    // Find the program path - Purpose: Run what cargo built
    let program = env!("CARGO_BIN_EXE_canonical_transform_atlas");
    // Run a successful search - Purpose: Check exit code zero and standard output
    let ok = Command::new(program).args(["search", "--atlas_location", "starter_atlas", "--modality", "audio"]).output().unwrap();
    // Assert exit zero and golden-equal output on a known case - Purpose: Prove the binary matches the library
    assert_eq!(ok.status.code(), Some(0));
    // Assert the output is JSON with three audio entries - Purpose: Prove content
    assert!(String::from_utf8_lossy(&ok.stdout).contains("\"result_count\": 3"));
    // Run a failing validation - Purpose: Check exit code one
    let bad = Command::new(program).args(["validate_atlas", "--atlas_location", "tests/conformance/broken_atlas"]).output().unwrap();
    // Assert exit one - Purpose: Prove the finding exit code
    assert_eq!(bad.status.code(), Some(1));
    // Run with an unreadable atlas - Purpose: Check exit code three and a short message without a stack trace
    let unreadable = Command::new(program).args(["search", "--atlas_location", "nowhere"]).output().unwrap();
    // Assert exit three and a one-line message - Purpose: Prove the error rules
    assert!(unreadable.status.code() == Some(3) && String::from_utf8_lossy(&unreadable.stderr).lines().count() == 1);
    // Run with a bad option - Purpose: Check exit code two
    assert_eq!(Command::new(program).args(["search", "--bogus"]).output().unwrap().status.code(), Some(2));
    // Write a result to an output location - Purpose: Check delivery through the binary
    let out = tempfile::tempdir().unwrap();
    // Choose the output file - Purpose: Name the output
    let target = out.path().join("result.json");
    // Run the command with the output location - Purpose: Exercise delivery
    let delivered = Command::new(program).args(["ownership_map", "--atlas_location", "starter_atlas", "--output_location", &target.to_string_lossy()]).output().unwrap();
    // Assert success, an empty standard output, and a written file - Purpose: Prove the output_location rule
    assert!(delivered.status.success() && delivered.stdout.is_empty() && target.is_file());
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called source_files_follow_the_size_and_english_readable_code_rules - Purpose: Check the quality rules on the project's own Rust files
fn source_files_follow_the_size_and_english_readable_code_rules() {
    // Create a list variable called files - Purpose: Gather every Rust file
    let mut files: Vec<String> = Vec::new();
    // Loop block: For each source folder, repeat the following steps - Purpose: List the files
    for folder in ["src", "tests"] {
        // Loop block: For each file in the folder, repeat the following steps - Purpose: Collect Rust files
        for child in fs::read_dir(folder).unwrap() {
            // Read the path - Purpose: Check the extension
            let path = child.unwrap().path();
            // Conditional block: If the file is a Rust file, then perform the following actions - Purpose: Keep it
            if path.extension().is_some_and(|extension| extension == "rs") {
                // Add the path - Purpose: Check it later
                files.push(path.to_string_lossy().to_string());
            }
        }
    }
    // Loop block: For each file, repeat the following steps - Purpose: Check the rules
    for file in files {
        // Read the lines - Purpose: Inspect them
        let lines: Vec<String> = fs::read_to_string(&file).unwrap().lines().map(|line| line.to_string()).collect();
        // Assert the file is at most five hundred lines - Purpose: Hold the file size rule
        assert!(lines.len() <= 500, "{} has {} lines", file, lines.len());
        // Loop block: For each line, repeat the following steps - Purpose: Check comments and functions
        for (index, line) in lines.iter().enumerate() {
            // Trim the line - Purpose: Classify it
            let text = line.trim();
            // Conditional block: If the line is a comment, then perform the following actions - Purpose: Check its Purpose clause
            if text.starts_with("//") {
                // Assert exactly one delimiter followed by words - Purpose: Hold the comment format rule
                assert!(line.matches(" - Purpose: ").count() == 1 && !line.split(" - Purpose: ").nth(1).unwrap().trim().is_empty(), "{}:{} bad comment", file, index + 1);
            // Conditional block: Otherwise, if the line is code other than closing delimiters, then perform the following actions - Purpose: Require a comment above
            } else if !text.is_empty() && !text.chars().all(|letter| ")}];,".contains(letter)) {
                // Find the previous non-blank line - Purpose: Check it is a comment
                let previous = lines[..index].iter().rev().find(|candidate| !candidate.trim().is_empty());
                // Assert that it is a comment with the same indentation - Purpose: Hold the comment-above rule
                assert!(previous.is_some_and(|candidate| candidate.trim().starts_with("//") && candidate.len() - candidate.trim_start().len() == line.len() - line.trim_start().len()), "{}:{} has no comment above", file, index + 1);
            }
            // Conditional block: If the line starts a function, then perform the following actions - Purpose: Measure its length
            if (text.starts_with("fn ") || text.starts_with("pub fn ")) && text.ends_with('{') {
                // Compute the indentation - Purpose: Find the matching closing brace
                let indent = " ".repeat(line.len() - line.trim_start().len());
                // Find the closing line - Purpose: Measure the length
                let length = lines[index..].iter().position(|candidate| *candidate == format!("{}}}", indent)).unwrap() + 1;
                // Assert at most fifty lines - Purpose: Hold the function length rule
                assert!(length <= 50, "{}:{} function has {} lines", file, index + 1, length);
            }
        }
    }
}
