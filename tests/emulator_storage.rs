// Compile this file only when a cloud feature is on - Purpose: Keep default test runs free of the cloud crates
#![cfg(feature = "cloud_runtime")]
// Declare the shared helper module - Purpose: Reuse container setup, cleanup, and the byte-counting relay
mod emulator_support;
// Import the helpers - Purpose: Use them in every check
use emulator_support::{configure_environment, seed, container_base, container_create, emulators_wanted, platform_endpoint, platform_environment, start_counting_relay, Container, Platform};
// Import the error code helper - Purpose: Check exit codes of failures
use canonical_transform_atlas::error_model::{error_model_exit_code, ErrorKind};
// Import the choosing function - Purpose: Open the adapter exactly the way the program does
use canonical_transform_atlas::location_resolution::location_resolution_choose_storage;
// Import the storage trait and local adapter - Purpose: Compare cloud answers with local answers
use canonical_transform_atlas::storage_adapter::{LocalStorage, StorageAdapter, MAXIMUM_STORED_FILE_BYTES};
// Import the process runner - Purpose: Run the real program against the emulators
use std::process::Command;
// Import the counter ordering - Purpose: Read the relay byte count
use std::sync::atomic::Ordering;

// Define a function called open taking an address - Purpose: Open the storage adapter for an address through the same path the program uses
fn open(address: &str) -> Box<dyn StorageAdapter> {
    // Point the process at the emulators - Purpose: Use the standard environment variables
    configure_environment();
    // Open the adapter - Purpose: Use the real adapter code
    location_resolution_choose_storage(address).unwrap_or_else(|failure| panic!("{} could not be opened: {:?}", address, failure))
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
    let cloud = open(&base);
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
    let cloud = open(&base);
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
    let cloud = open(&base);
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
    let cloud = open(&base);
    // Build the location - Purpose: Name an object that was never written
    let location = format!("{}/nothing.txt", base);
    // Read it - Purpose: Get the failure
    let failure = cloud.read_file(&location).expect_err("a missing object must fail");
    // Assert the kind and exit code - Purpose: Prove exit code 3
    assert!((failure.kind, error_model_exit_code(&failure)) == (ErrorKind::Storage, 3), "{:?}", failure);
    // Assert the location is named - Purpose: Prove the message helps the user
    assert_eq!(failure.location, location);
    // Run the program against a container that does not exist - Purpose: Prove the whole program also gives exit code 3
    let (code, _, standard_error) = run_program(container.platform, platform_endpoint(container.platform), &["search", "--atlas_location", &base.replace(&container.name, "canonical-transform-atlas-no-such-container")]);
    // Assert exit code 3 - Purpose: Prove the documented code
    assert_eq!(code, 3, "message: {}", standard_error);
}

// Define a function called check_oversized taking a container - Purpose: Prove an object over the size limit is refused after a size request and its body is not downloaded
fn check_oversized(container: &Container) {
    // Build the address - Purpose: Name a folder in the container
    let base = container_base(container, "oversized");
    // Open the adapter on the base - Purpose: Use the real adapter
    let cloud = open(&base);
    // Write one object one byte over the limit - Purpose: Create the oversized object
    seed(container, cloud.as_ref(), &format!("{}/entries/big.yaml", base), &vec![b'a'; MAXIMUM_STORED_FILE_BYTES as usize + 1]);
    // Write a small atlas manifest next to it - Purpose: Let the program reach the oversized file instead of stopping early
    seed(container, cloud.as_ref(), &format!("{}/atlas.yaml", base), &LocalStorage.read_file("starter_atlas/atlas.yaml").unwrap());
    // Read it through the adapter - Purpose: Get the refusal
    let failure = cloud.read_file(&format!("{}/entries/big.yaml", base)).expect_err("an oversized object must be refused");
    // Assert the schema error and exit code 2 like the local adapter - Purpose: Prove the same refusal as local files
    assert!((failure.kind, error_model_exit_code(&failure)) == (ErrorKind::Schema, 2), "{:?}", failure);
    // Start the counting relay - Purpose: Measure what the program really downloads
    let (relay, counter) = start_counting_relay(platform_endpoint(container.platform));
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
    let cloud = open(&base);
    // Try the adapter's own write - Purpose: Exercise the real upload path
    let outcome = cloud.write_file(&format!("{}/written.txt", base), b"written by the adapter");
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
    let cloud = open(&base);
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
        let (local_code, local_out, _) = run_program(container.platform, platform_endpoint(container.platform), &local);
        // Run on the emulator - Purpose: Get the cloud answer
        let (cloud_code, cloud_out, cloud_err) = run_program(container.platform, platform_endpoint(container.platform), &remote);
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
    let checks: [Check; 7] = [("round_trip", check_round_trip), ("write", check_write), ("exists", check_exists), ("listing", check_listing), ("missing", check_missing), ("oversized", check_oversized), ("headline", check_headline)];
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
