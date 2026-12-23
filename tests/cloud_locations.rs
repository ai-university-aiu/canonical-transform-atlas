// Import the location parser and types - Purpose: Test cloud address parsing in every build, with or without cloud features
use canonical_transform_atlas::location_resolution::{location_resolution_parse_cloud, CloudPlatform};

// Define a function called assert_bad taking an address - Purpose: Prove that an address is refused with the storage error and exit code 3
fn assert_bad(address: &str) {
    // Parse the address - Purpose: Get the refusal
    let failure = location_resolution_parse_cloud(address).expect_err(address);
    // Assert the error code - Purpose: Prove the shared bad location code
    assert_eq!(failure.code, "cloud_location_invalid", "{}", address);
    // Assert the exit code - Purpose: Prove bad locations give exit code 3
    assert_eq!(canonical_transform_atlas::error_model::error_model_exit_code(&failure), 3, "{}", address);
    // Assert the address is named - Purpose: Prove the message names the location
    assert_eq!(failure.location, address);
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called good_addresses_map_to_platform_container_and_path - Purpose: Prove the three forms parse as the Specification says
fn good_addresses_map_to_platform_container_and_path() {
    // Parse a Google address - Purpose: Check the gs form
    let google = location_resolution_parse_cloud("gs://bucket/atlas/entries").unwrap();
    // Assert the Google parts - Purpose: Prove platform, container, and path
    assert_eq!((google.platform, google.container.as_str(), google.path.as_str(), google.account.clone()), (CloudPlatform::GoogleCloud, "bucket", "atlas/entries", None));
    // Parse an Amazon address - Purpose: Check the s3 form
    let amazon = location_resolution_parse_cloud("s3://my-bucket/a/b.yaml").unwrap();
    // Assert the Amazon parts - Purpose: Prove platform, container, and path
    assert_eq!((amazon.platform, amazon.container.as_str(), amazon.path.as_str()), (CloudPlatform::AmazonWebServices, "my-bucket", "a/b.yaml"));
    // Parse an Azure address - Purpose: Check the abfss form
    let azure = location_resolution_parse_cloud("abfss://files@store1.dfs.core.windows.net/atlas").unwrap();
    // Assert the Azure parts - Purpose: Prove platform, container, account, base, and path
    assert_eq!((azure.platform, azure.container.as_str(), azure.account.as_deref(), azure.base.as_str(), azure.path.as_str()), (CloudPlatform::MicrosoftAzure, "files", Some("store1"), "abfss://files@store1.dfs.core.windows.net", "atlas"));
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called trailing_slash_and_empty_path_are_accepted - Purpose: Prove folder addresses work with and without a closing slash and at the container root
fn trailing_slash_and_empty_path_are_accepted() {
    // Assert a trailing slash is dropped - Purpose: Prove equal meaning
    assert_eq!(location_resolution_parse_cloud("gs://b/atlas/").unwrap(), location_resolution_parse_cloud("gs://b/atlas").unwrap());
    // Assert an empty path with a slash - Purpose: Prove the container root
    assert_eq!(location_resolution_parse_cloud("s3://b/").unwrap().path, "");
    // Assert an empty path without a slash - Purpose: Prove the container root
    assert_eq!(location_resolution_parse_cloud("s3://b").unwrap().path, "");
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called path_traversal_is_rejected - Purpose: Prove dotted, empty, and unsafe segments are refused
fn path_traversal_is_rejected() {
    // Loop block: For each bad address, repeat the following steps - Purpose: Check them all
    for address in ["gs://b/../x", "gs://b/a/../x", "s3://b/a/./x", "s3://b/a//x", "gs://b//x", "gs://b//", "s3://b/a/..", "s3://b/..", "abfss://c@a.dfs.core.windows.net/../x", "gs://b/a\\x", "gs://b/a?x=1", "gs://b/a#x"] {
        // Assert the refusal - Purpose: Prove the rule
        assert_bad(address);
    }
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called malformed_addresses_are_rejected - Purpose: Prove bad containers, schemes, and Azure forms are refused
fn malformed_addresses_are_rejected() {
    // Loop block: For each bad address, repeat the following steps - Purpose: Check them all
    for address in ["gs://", "gs:///path", "s3://", "s3://bu cket/x", "gs://b@a/x", "ftp://b/x", "plain/path", "abfss://container/path", "abfss://c@account.example.com/x", "abfss://@a.dfs.core.windows.net/x", "abfss://c@.dfs.core.windows.net/x", "abfss://c@a.b.dfs.core.windows.net/x", "gs://b:80/x"] {
        // Assert the refusal - Purpose: Prove the rule
        assert_bad(address);
    }
}
