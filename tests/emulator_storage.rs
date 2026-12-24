// Compile this file only when a cloud feature is on - Purpose: Keep default test runs free of the cloud crates
#![cfg(feature = "cloud_runtime")]
// Declare the shared helper module - Purpose: Reuse container setup, cleanup, and the byte-counting relay
mod emulator_support;
// Import the helpers - Purpose: Use them in every check
use emulator_support::{adapter_endpoint, http_body, json_object_names, open_adapter, open_adapter_at, percent_encode, seed, container_base, container_create, emulators_wanted, platform_endpoint, platform_environment, start_counting_relay, testbench_answers, Container, Platform};
// Import the error code helper - Purpose: Check exit codes of failures
use canonical_transform_atlas::error_model::{error_model_exit_code, ErrorKind};
// Import the choosing function - Purpose: Open the adapter exactly the way the program does
// Import the storage trait and local adapter - Purpose: Compare cloud answers with local answers
use canonical_transform_atlas::storage_adapter::{LocalStorage, StorageAdapter, MAXIMUM_STORED_FILE_BYTES};
// Import the process runner - Purpose: Run the real program against the emulators
use std::process::Command;
// Import the counter ordering - Purpose: Read the relay byte count
use std::sync::atomic::Ordering;

// Define a function called open taking a platform and an address - Purpose: Open the storage adapter for an address through the same path the program uses, aimed at the right emulator
fn open(platform: Platform, address: &str) -> Box<dyn StorageAdapter> {
    // Open the adapter - Purpose: Use the real adapter code with the standard environment variables
    open_adapter(platform, address).unwrap_or_else(|failure| panic!("{} could not be opened: {:?}", address, failure))
}

// Define a function called run_program taking a platform, an endpoint, and arguments - Purpose: Run the real program with the platform's variables and return its exit code, standard output, and standard error
fn run_program(platform: Platform, endpoint: &str, arguments: &[&str]) -> (i32, String, String) {
    // Build the command - Purpose: Run what cargo built
    let mut command = Command::new(env!("CARGO_BIN_EXE_canonical_transform_atlas"));
    // Add the arguments - Purpose: Choose the command
    command.args(arguments);
    // Loop block: For each variable, repeat the following steps - Purpose: Point the child at the endpoint
    for (name, value) in platform_environment(platform, endpoint) {
        // Set it for the child only - Purpose: Leave this process alone
        command.env(name, value);
    }
    // Run it - Purpose: Get the result
    let output = command.output().unwrap();
    // Return the three parts to the calling function - Purpose: Let checks inspect them
    (output.status.code().unwrap_or(-1), String::from_utf8_lossy(&output.stdout).to_string(), String::from_utf8_lossy(&output.stderr).to_string())
}

// Define a function called upload_starter_atlas taking an adapter and a base - Purpose: Copy the starter atlas into the emulator byte for byte
fn upload_starter_atlas(container: &Container, cloud: &dyn StorageAdapter, base: &str) {
    // Loop block: For each local file, repeat the following steps - Purpose: Upload it
    for path in LocalStorage.list_files("starter_atlas").unwrap() {
        // Compute the target - Purpose: Keep the relative name
        let target = format!("{}/{}", base, path.trim_start_matches("starter_atlas/"));
        // Upload the bytes - Purpose: Fill the emulator
        seed(container, cloud, &target, &LocalStorage.read_file(&path).unwrap());
    }
}

// Define a function called check_round_trip taking a container - Purpose: Prove that bytes written come back identical
fn check_round_trip(container: &Container) {
    // Build the address - Purpose: Name a folder in the container
    let base = container_base(container, "round");
    // Open the adapter on the base - Purpose: Use the real adapter
    let cloud = open(container.platform, &base);
    // Make bytes that hold every byte value and a zero - Purpose: Catch any text-mode damage
    let bytes: Vec<u8> = (0..300_000u32).map(|number| (number % 256) as u8).collect();
    // Write the bytes - Purpose: Store them in the emulator
    seed(container, cloud.as_ref(), &format!("{}/binary.bin", base), &bytes);
    // Read them back - Purpose: Fetch from the emulator
    let back = cloud.read_file(&format!("{}/binary.bin", base)).unwrap();
    // Assert equality - Purpose: Prove byte for byte identity
    assert_eq!(back, bytes);
    // Overwrite with empty content - Purpose: Prove an empty object also round trips
    seed(container, cloud.as_ref(), &format!("{}/empty.bin", base), b"");
    // Assert it reads back empty - Purpose: Prove empty objects are not mistaken for missing
    assert!(cloud.read_file(&format!("{}/empty.bin", base)).unwrap().is_empty());
}

// Define a function called check_exists taking a container - Purpose: Prove exists answers true for present and false for absent objects
fn check_exists(container: &Container) {
    // Build the address - Purpose: Name a folder in the container
    let base = container_base(container, "exists");
    // Open the adapter on the base - Purpose: Use the real adapter
    let cloud = open(container.platform, &base);
    // Write one object - Purpose: Have something present
    seed(container, cloud.as_ref(), &format!("{}/here.txt", base), b"x");
    // Assert present is true - Purpose: Prove the true answer
    assert!(cloud.file_exists(&format!("{}/here.txt", base)));
    // Assert absent is false - Purpose: Prove the false answer
    assert!(!cloud.file_exists(&format!("{}/gone.txt", base)));
    // Assert a climbing path is false - Purpose: Prove bad paths never reach the emulator
    assert!(!cloud.file_exists(&format!("{}/../here.txt", base)));
}

// Define a function called check_listing taking a container - Purpose: Prove listing is sorted, limited to the prefix, and empty for an unknown prefix
fn check_listing(container: &Container) {
    // Build the address - Purpose: Name a folder in the container
    let base = container_base(container, "listing/data");
    // Open the adapter on the base - Purpose: Use the real adapter
    let cloud = open(container.platform, &base);
    // Conditional block: If this is the testbench, then perform the following actions - Purpose: Its XML-style list returns 404, so record that limit exactly before using the relay's translation of its JSON listing
    if container.platform == Platform::GoogleTestbench {
        // Write one object - Purpose: Have something to list
        seed(container, cloud.as_ref(), &format!("{}/zeta.txt", base), b"zeta");
        // Open an adapter aimed straight at the testbench - Purpose: Skip the relay's listing translation
        let direct = open_adapter_at(container.platform, &base, platform_endpoint(container.platform)).unwrap();
        // Assert the direct listing fails with the storage error - Purpose: Record the limit instead of hiding it
        let failure = direct.list_files(&base).expect_err("storage-testbench does not implement the XML-style list");
        // Assert the exit code - Purpose: Prove the failure is the ordinary storage error
        assert_eq!(error_model_exit_code(&failure), 3);
        // Assert the object really is there through the JSON interface - Purpose: Prove only the list request is unsupported
        assert!(json_object_names(&container.name).contains(&"listing/data/zeta.txt".to_string()));
        // Print the limit - Purpose: Make the limit and its workaround visible
        println!("LIMIT Google testbench: its XML-style list request returns 404; the checks below list through a relay that answers that one request from the testbench's own JSON listing, so the adapter's list parsing is tested against a translation, not against the testbench itself");
    }
    // Write objects out of order - Purpose: Test sorting
    for name in ["zeta.txt", "alpha/inner.txt", "beta.txt"] {
        // Write one object - Purpose: Fill the prefix
        seed(container, cloud.as_ref(), &format!("{}/{}", base, name), name.as_bytes());
    }
    // Write an object outside the prefix - Purpose: Prove prefix filtering
    seed(container, cloud.as_ref(), &container_base(container, "listing/other/skip.txt"), b"no");
    // List the prefix - Purpose: Get the sorted names
    let listed = cloud.list_files(&base).unwrap();
    // Build the expected list - Purpose: Sorted, full addresses
    let expected: Vec<String> = ["alpha/inner.txt", "beta.txt", "zeta.txt"].iter().map(|name| format!("{}/{}", base, name)).collect();
    // Assert the listing - Purpose: Prove sort order and prefix limit
    assert_eq!(listed, expected);
    // Assert an unknown prefix lists empty - Purpose: Match the local adapter
    assert!(cloud.list_files(&container_base(container, "listing/unknown")).unwrap().is_empty());
}

// Define a function called check_missing taking a container - Purpose: Prove a missing object gives the storage error with exit code 3 naming the location
fn check_missing(container: &Container) {
    // Build the address - Purpose: Name a folder in the container
    let base = container_base(container, "missing");
    // Open the adapter on the base - Purpose: Use the real adapter
    let cloud = open(container.platform, &base);
    // Build the location - Purpose: Name an object that was never written
    let location = format!("{}/nothing.txt", base);
    // Read it - Purpose: Get the failure
    let failure = cloud.read_file(&location).expect_err("a missing object must fail");
    // Assert the kind and exit code - Purpose: Prove exit code 3
    assert!((failure.kind, error_model_exit_code(&failure)) == (ErrorKind::Storage, 3), "{:?}", failure);
    // Assert the location is named - Purpose: Prove the message helps the user
    assert_eq!(failure.location, location);
    // Run the program against a container that does not exist - Purpose: Prove the whole program also gives exit code 3
    let (code, _, standard_error) = run_program(container.platform, adapter_endpoint(container.platform), &["search", "--atlas_location", &base.replace(&container.name, "canonical-transform-atlas-no-such-container")]);
    // Assert exit code 3 - Purpose: Prove the documented code
    assert_eq!(code, 3, "message: {}", standard_error);
}

// Define a function called check_oversized taking a container - Purpose: Prove an object over the size limit is refused after a size request and its body is not downloaded
fn check_oversized(container: &Container) {
    // Build the address - Purpose: Name a folder in the container
    let base = container_base(container, "oversized");
    // Open the adapter on the base - Purpose: Use the real adapter
    let cloud = open(container.platform, &base);
    // Write one object one byte over the limit - Purpose: Create the oversized object
    seed(container, cloud.as_ref(), &format!("{}/entries/big.yaml", base), &vec![b'a'; MAXIMUM_STORED_FILE_BYTES as usize + 1]);
    // Write a small atlas manifest next to it - Purpose: Let the program reach the oversized file instead of stopping early
    seed(container, cloud.as_ref(), &format!("{}/atlas.yaml", base), &LocalStorage.read_file("starter_atlas/atlas.yaml").unwrap());
    // Read it through the adapter - Purpose: Get the refusal
    let failure = cloud.read_file(&format!("{}/entries/big.yaml", base)).expect_err("an oversized object must be refused");
    // Assert the schema error and exit code 2 like the local adapter - Purpose: Prove the same refusal as local files
    assert!((failure.kind, error_model_exit_code(&failure)) == (ErrorKind::Schema, 2), "{:?}", failure);
    // Start the counting relay - Purpose: Measure what the program really downloads
    let (relay, counter) = start_counting_relay(adapter_endpoint(container.platform), false);
    // Run the program through the relay on the oversized location - Purpose: Prove the program refuses it
    let (code, _, refusal) = run_program(container.platform, &relay, &["validate_atlas", "--atlas_location", &base]);
    // Assert the refusal code - Purpose: Prove the program stops
    assert_eq!(code, 2, "message: {}", refusal);
    // Assert far fewer bytes than the object size came back - Purpose: Prove the body was not downloaded
    assert!(counter.load(Ordering::SeqCst) < 1_000_000, "the program downloaded {} bytes", counter.load(Ordering::SeqCst));
}

// Define a function called check_write taking a container - Purpose: Prove the adapter's own write works, or record that the emulator cannot take it
fn check_write(container: &Container) {
    // Build the address - Purpose: Name a folder in the container
    let base = container_base(container, "write");
    // Open the adapter on the base - Purpose: Use the real adapter
    let cloud = open(container.platform, &base);
    // Try the adapter's own write - Purpose: Exercise the real upload path
    let outcome = cloud.write_file(&format!("{}/written.txt", base), b"written by the adapter");
    // Conditional block: If this is the storage-testbench, then perform the following actions - Purpose: That emulator accepts the adapter's upload, so a failure here is a real failure and is never excused
    if container.platform == Platform::GoogleTestbench {
        // Assert the write worked - Purpose: Never hide a failure of the real write path
        assert!(outcome.is_ok(), "the adapter write failed against storage-testbench: {:?}", outcome);
        // Read the stored bytes back through the adapter - Purpose: Prove the adapter reads what it wrote
        assert_eq!(cloud.read_file(&format!("{}/written.txt", base)).unwrap(), b"written by the adapter");
        // Read the same bytes straight from the emulator's JSON interface - Purpose: Prove the emulator really holds those exact bytes, not only that the adapter agrees with itself
        assert_eq!(json_bytes(container, "write/written.txt"), b"written by the adapter");
        // Write a binary object holding every byte value - Purpose: Catch any text-mode or encoding damage on the write path
        let binary: Vec<u8> = (0..300_000u32).map(|number| (number % 256) as u8).collect();
        // Store it through the adapter - Purpose: Exercise a larger upload
        cloud.write_file(&format!("{}/binary.bin", base), &binary).unwrap();
        // Read it back through the adapter - Purpose: Prove byte for byte identity through the adapter
        assert_eq!(cloud.read_file(&format!("{}/binary.bin", base)).unwrap(), binary);
        // Read it back through the JSON interface - Purpose: Prove byte for byte identity at the emulator
        assert_eq!(json_bytes(container, "write/binary.bin"), binary);
        // Open a second adapter aimed straight at the testbench with no relay - Purpose: Record exactly what the testbench alone does
        let direct = open_adapter_at(container.platform, &base, platform_endpoint(container.platform)).unwrap();
        // Write straight to the testbench - Purpose: Show the limit honestly
        let direct_outcome = direct.write_file(&format!("{}/direct.txt", base), b"direct write");
        // Assert the adapter reports a storage failure - Purpose: The testbench answers 200 with no ETag header, which the adapter library requires, so the adapter reports an error
        assert!(direct_outcome.is_err(), "expected the missing ETag limit but the direct write succeeded");
        // Assert the bytes were stored anyway - Purpose: Prove the upload itself was accepted and stored byte for byte
        assert_eq!(json_bytes(container, "write/direct.txt"), b"direct write");
        // Print the limit - Purpose: Make the limit visible in the test output
        println!("LIMIT Google testbench: its upload answer has no ETag header and its object answers have no Last-Modified header (real Google sends both), so the adapter reports an error although the bytes are stored; the checks run through a relay that adds only those two headers");
        // Return - Purpose: The tolerant branch below is only for the older look-alike
        return;
    }
    // Conditional block: If the write worked, then perform the following actions - Purpose: Verify the bytes
    if outcome.is_ok() {
        // Assert the bytes read back - Purpose: Prove the write stored what was sent
        assert_eq!(cloud.read_file(&format!("{}/written.txt", base)).unwrap(), b"written by the adapter");
    // Conditional block: Otherwise, perform the following actions - Purpose: Only the Google look-alike may refuse, and it is a recorded limit
    } else {
        // Assert only Google may refuse - Purpose: Never hide a real failure on the other platforms
        assert_eq!(container.platform, Platform::Google, "write failed: {:?}", outcome);
        // Print the limit - Purpose: Make the untested part visible
        println!("LIMIT Google write: fake-gcs-server does not implement the upload interface the adapter uses, so adapter writes were not tested there");
    }
}

// Define a function called json_bytes taking a container and an object name - Purpose: Fetch an object's bytes straight from the Google emulator's JSON interface, bypassing the adapter
fn json_bytes(container: &Container, name: &str) -> Vec<u8> {
    // Ask the emulator for the object media - Purpose: Read what is really stored
    let (status, body) = http_body(platform_endpoint(container.platform), &format!("/storage/v1/b/{}/o/{}?alt=media", container.name, percent_encode(name)));
    // Assert success - Purpose: Fail loudly when the object is absent
    assert_eq!(status, 200, "reading {} through the JSON interface", name);
    // Return the bytes to the calling function - Purpose: Let tests compare them
    body
}

// Define a function called output_write_documents taking a container, an adapter, and the shared addresses - Purpose: Prove search, ownership_map, and validate_atlas write to a Google location exactly what they write to a local file
fn output_write_documents(container: &Container, cloud: &dyn StorageAdapter, base: &str, output: &str, local_root: &str) {
    // Loop block: For each command that writes one document, repeat the following steps - Purpose: Compare cloud and local written bytes
    for (name, arguments) in [("search.json", vec!["search", "--modality", "audio", "--as_of_date", "2026-12-23"]), ("ownership.json", vec!["ownership_map", "--as_of_date", "2026-12-23"]), ("validation.json", vec!["validate_atlas", "--as_of_date", "2026-12-23"])] {
        // Build the local command - Purpose: Write the reference file locally
        let mut local: Vec<&str> = vec![arguments[0], "--atlas_location", "starter_atlas"];
        // Add the rest of the options - Purpose: Same options
        local.extend(&arguments[1..]);
        // Name the local target - Purpose: Say where to write
        let local_target = format!("{}/{}", local_root, name);
        // Add the output option - Purpose: Write to the local file
        local.extend(["--output_location", &local_target]);
        // Build the cloud command - Purpose: Write the same result to Google
        let mut remote: Vec<&str> = vec![arguments[0], "--atlas_location", &base];
        // Add the rest of the options - Purpose: Same options
        remote.extend(&arguments[1..]);
        // Name the cloud target - Purpose: Say where to write
        let cloud_target = format!("{}/{}", output, name);
        // Add the output option - Purpose: Write to Google through the adapter
        remote.extend(["--output_location", &cloud_target]);
        // Run locally - Purpose: Get the reference file
        let (local_code, _, local_err) = run_program(container.platform, adapter_endpoint(container.platform), &local);
        // Run against the emulator - Purpose: Write through the adapter
        let (cloud_code, _, cloud_err) = run_program(container.platform, adapter_endpoint(container.platform), &remote);
        // Assert equal exit codes - Purpose: Prove the same outcome; local says: {local_err}
        assert_eq!((cloud_code, &cloud_err), (local_code, &local_err.replace(local_root, output).replace("starter_atlas", base)), "{:?}", arguments);
        // Read the local reference bytes - Purpose: Compare with what Google holds
        let reference = std::fs::read_to_string(&local_target).unwrap();
        // Read the written bytes through the JSON interface - Purpose: Prove what the emulator really stores
        let written = String::from_utf8(json_bytes(container, &format!("output/{}", name))).unwrap();
        // Assert equality modulo the location text - Purpose: Prove the written result equals the local result
        assert_eq!(replace_location(&written, base), reference, "{:?}", arguments);
        // Read the same bytes through the adapter - Purpose: Prove the adapter reads back what the tool wrote
        assert_eq!(cloud.read_file(&cloud_target).unwrap(), written.as_bytes());
    }
}

// Define a function called output_write_bundle taking a container, an adapter, and the shared addresses - Purpose: Prove compile_atlas writes the same bundle bytes to a Google location as to a local file
fn output_write_bundle(container: &Container, cloud: &dyn StorageAdapter, base: &str, output: &str, local_root: &str) {
    // Compile a bundle locally and on Google - Purpose: Cover the tool's compile_atlas write
    let local_bundle = format!("{}/bundle.json", local_root);
    // Run the local compile - Purpose: Get the reference bundle
    let (local_code, _, local_err) = run_program(container.platform, adapter_endpoint(container.platform), &["compile_atlas", "--atlas_location", "starter_atlas", "--bundle_location", &local_bundle]);
    // Name the cloud bundle - Purpose: Say where Google gets it
    let cloud_bundle = format!("{}/bundle.json", output);
    // Run the compile against the emulator - Purpose: Write through the adapter
    let (cloud_code, _, cloud_err) = run_program(container.platform, adapter_endpoint(container.platform), &["compile_atlas", "--atlas_location", base, "--bundle_location", &cloud_bundle]);
    // Assert both succeeded - Purpose: Prove the write worked
    assert_eq!((local_code, cloud_code), (0, 0), "local: {} cloud: {}", local_err, cloud_err);
    // Assert the adapter reads back the very bytes the emulator holds - Purpose: Prove the adapter and the emulator agree
    assert_eq!(cloud.read_file(&cloud_bundle).unwrap(), json_bytes(container, "output/bundle.json"));
    // Assert the bundle bytes equal - Purpose: Prove identical bytes
    assert_eq!(replace_location(&String::from_utf8(json_bytes(container, "output/bundle.json")).unwrap(), base), std::fs::read_to_string(&local_bundle).unwrap());
}

// Define a function called output_write_site taking a container, an adapter, and the shared addresses - Purpose: Prove build_site writes the same pages to a Google location as to a local folder
fn output_write_site(container: &Container, cloud: &dyn StorageAdapter, base: &str, output: &str, local_root: &str) {
    // Build a site locally and on Google - Purpose: Cover the tool's multi-file write
    let local_site = format!("{}/site", local_root);
    // Run the local build - Purpose: Get the reference site
    let (local_code, _, local_err) = run_program(container.platform, adapter_endpoint(container.platform), &["build_site", "--atlas_location", "starter_atlas", "--site_location", &local_site]);
    // Name the cloud site - Purpose: Say where Google gets it
    let cloud_site = format!("{}/site", output);
    // Run the build against the emulator - Purpose: Write many objects through the adapter
    let (cloud_code, _, cloud_err) = run_program(container.platform, adapter_endpoint(container.platform), &["build_site", "--atlas_location", base, "--site_location", &cloud_site]);
    // Assert both succeeded - Purpose: Prove the write worked
    assert_eq!((local_code, cloud_code), (0, 0), "local: {} cloud: {}", local_err, cloud_err);
    // List the local site files - Purpose: Know what to compare
    let local_files = LocalStorage.list_files(&local_site).unwrap();
    // Assert some pages exist - Purpose: Never pass on an empty site
    assert!(!local_files.is_empty());
    // List the cloud site files - Purpose: Prove the same set was written
    let cloud_files = cloud.list_files(&cloud_site).unwrap();
    // Assert the same relative names - Purpose: Prove the same files were written
    assert_eq!(cloud_files.iter().map(|file| file.trim_start_matches(&format!("{}/", cloud_site)).to_string()).collect::<Vec<_>>(), local_files.iter().map(|file| file.trim_start_matches(&format!("{}/", local_site)).to_string()).collect::<Vec<_>>());
    // Loop block: For each local file, repeat the following steps - Purpose: Compare every page byte for byte modulo the location text
    for (local_file, cloud_file) in local_files.iter().zip(cloud_files.iter()) {
        // Read the cloud bytes from the JSON interface - Purpose: Prove what the emulator holds
        let held = String::from_utf8(json_bytes(container, &format!("output/site/{}", cloud_file.trim_start_matches(&format!("{}/", cloud_site))))).unwrap();
        // Assert equality - Purpose: Prove the written page equals the local page
        assert_eq!(replace_location(&held, base).replace(&cloud_site, &local_site), std::fs::read_to_string(local_file).unwrap(), "{}", cloud_file);
    }
}

// Define a function called check_output_write taking a container - Purpose: Prove the tool's own output paths write to a Google location exactly the bytes they write to a local file
fn check_output_write(container: &Container) {
    // Build the atlas address - Purpose: Name the folder holding the adapter-written atlas
    let base = container_base(container, "atlas");
    // Open the adapter - Purpose: Use the real adapter
    let cloud = open(container.platform, &base);
    // Upload the starter atlas through the adapter - Purpose: Make the input something the adapter itself wrote
    upload_starter_atlas(container, cloud.as_ref(), &base);
    // Make a local scratch folder - Purpose: Hold the local reference results
    let scratch = tempfile::tempdir().unwrap();
    // Name the scratch path - Purpose: Build local output addresses
    let local_root = scratch.path().to_string_lossy().to_string();
    // Build the cloud output folder - Purpose: Keep outputs outside the atlas folder as the tool requires
    let output = container_base(container, "output");
    // Compare the single-document commands - Purpose: Prove search, ownership, and validation bytes
    output_write_documents(container, cloud.as_ref(), &base, &output, &local_root);
    // Compare the compiled bundle - Purpose: Prove the bundle bytes
    output_write_bundle(container, cloud.as_ref(), &base, &output, &local_root);
    // Compare the built site - Purpose: Prove every page byte for byte
    output_write_site(container, cloud.as_ref(), &base, &output, &local_root);
}

// Define a function called replace_location taking text and a base - Purpose: Hide the only difference allowed between cloud and local answers
fn replace_location(text: &str, base: &str) -> String {
    // Swap the cloud base for the local folder name - Purpose: Compare modulo the location text
    text.replace(base, "starter_atlas")
}

// Define a function called check_headline taking a container - Purpose: Prove the headline commands give the same answers on the emulator as on local files
fn check_headline(container: &Container) {
    // Build the address - Purpose: Name a folder in the container
    let base = container_base(container, "atlas");
    // Open the adapter on the base - Purpose: Use the real adapter
    let cloud = open(container.platform, &base);
    // Upload the starter atlas - Purpose: Put the same files in the emulator
    upload_starter_atlas(container, cloud.as_ref(), &base);
    // Loop block: For each command, repeat the following steps - Purpose: Compare several commands
    for arguments in [vec!["search", "--modality", "audio"], vec!["validate_atlas"], vec!["ownership_map"], vec!["checklist", "--modalities", "tabular,text", "--target_audience", "reviewer"]] {
        // Build the local argument list - Purpose: Run on the local folder
        let mut local: Vec<&str> = vec![arguments[0], "--atlas_location", "starter_atlas"];
        // Add the rest - Purpose: Same options
        local.extend(&arguments[1..]);
        // Build the cloud argument list - Purpose: Run on the emulator
        let mut remote: Vec<&str> = vec![arguments[0], "--atlas_location", &base];
        // Add the rest - Purpose: Same options
        remote.extend(&arguments[1..]);
        // Run locally - Purpose: Get the reference answer
        let (local_code, local_out, _) = run_program(container.platform, adapter_endpoint(container.platform), &local);
        // Run on the emulator - Purpose: Get the cloud answer
        let (cloud_code, cloud_out, cloud_err) = run_program(container.platform, adapter_endpoint(container.platform), &remote);
        // Assert equal exit codes - Purpose: Prove the same outcome
        assert_eq!(cloud_code, local_code, "{:?}: {}", arguments, cloud_err);
        // Assert equal output modulo location text - Purpose: Prove the same answer
        assert_eq!(replace_location(&cloud_out, &base), local_out, "{:?}", arguments);
    }
}

// Define a type called Check - Purpose: Name a check and its function once so the list stays readable
type Check = (&'static str, fn(&Container));

// Define a function called run_all_checks taking a platform - Purpose: Run every check against one emulator and report each by name
fn run_all_checks(platform: Platform) {
    // Create a fresh container - Purpose: Test in isolation, cleaned up on drop
    let container = container_create(platform, "emulator");
    // Name the checks - Purpose: Report each one
    let mut checks: Vec<Check> = vec![("round_trip", check_round_trip), ("write", check_write), ("exists", check_exists), ("listing", check_listing), ("missing", check_missing), ("oversized", check_oversized), ("headline", check_headline)];
    // Conditional block: If this is the storage-testbench, then perform the following actions - Purpose: Only it accepts the adapter's upload, so only it can test the tool's output writes
    if platform == Platform::GoogleTestbench {
        // Add the output write check - Purpose: Compare cloud written bytes with local ones
        checks.push(("output_write", check_output_write));
    }
    // Loop block: For each check, repeat the following steps - Purpose: Run and report it
    for (name, check) in checks {
        // Run the check - Purpose: Panic with the platform on failure
        check(&container);
        // Report the pass - Purpose: Make counts visible in the test output
        println!("PASS {:?} {}", platform, name);
    }
}

// Mark the next function as a test and gate it on the Google feature - Purpose: Run only when that adapter is built
#[cfg(feature = "google_cloud")]
// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called google_cloud_against_fake_gcs_server - Purpose: Exercise the Google adapter against the free open source look-alike
fn google_cloud_against_fake_gcs_server() {
    // Conditional block: If emulator tests were not asked for, then perform the following actions - Purpose: Keep cargo test hermetic by default
    if emulators_wanted("google_cloud_against_fake_gcs_server") {
        // Run every check - Purpose: Test the adapter
        run_all_checks(Platform::Google);
    }
}

// Mark the next function as a test and gate it on the Google feature - Purpose: Run only when that adapter is built
#[cfg(feature = "google_cloud")]
// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called google_cloud_write_against_storage_testbench - Purpose: Exercise the Google adapter's real write against Google's own open source testbench
fn google_cloud_write_against_storage_testbench() {
    // Conditional block: If emulator tests were asked for and the testbench answers, then perform the following actions - Purpose: Skip with a printed note otherwise
    if emulators_wanted("google_cloud_write_against_storage_testbench") && testbench_answers() {
        // Run every check - Purpose: Test the adapter write path
        run_all_checks(Platform::GoogleTestbench);
    }
}

// Mark the next function as a test and gate it on the Amazon feature - Purpose: Run only when that adapter is built
#[cfg(feature = "amazon_web_services")]
// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called amazon_web_services_against_moto - Purpose: Exercise the Amazon adapter against the free open source look-alike
fn amazon_web_services_against_moto() {
    // Conditional block: If emulator tests were asked for, then perform the following actions - Purpose: Keep cargo test hermetic by default
    if emulators_wanted("amazon_web_services_against_moto") {
        // Run every check - Purpose: Test the adapter
        run_all_checks(Platform::Amazon);
    }
}

// Mark the next function as a test and gate it on the Azure feature - Purpose: Run only when that adapter is built
#[cfg(feature = "microsoft_azure")]
// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called microsoft_azure_against_azurite - Purpose: Exercise the Azure adapter against the free open source look-alike
fn microsoft_azure_against_azurite() {
    // Conditional block: If emulator tests were asked for, then perform the following actions - Purpose: Keep cargo test hermetic by default
    if emulators_wanted("microsoft_azure_against_azurite") {
        // Run every check - Purpose: Test the adapter
        run_all_checks(Platform::Azure);
    }
}
