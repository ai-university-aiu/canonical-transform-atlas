// Compile this file only when a cloud feature is on - Purpose: Keep default test runs free of the cloud crates
#![cfg(feature = "cloud_runtime")]
// Import the atlas loader - Purpose: Load the same atlas through local and simulated cloud storage
use canonical_transform_atlas::atlas_loading::atlas_loading_load_atlas;
// Import the cloud adapter and location parser - Purpose: Build adapters around a simulated store
use canonical_transform_atlas::cloud_storage_adapter::cloud_storage_adapter_new;
// Import the location parser - Purpose: Describe the simulated bucket
use canonical_transform_atlas::location_resolution::location_resolution_parse_cloud;
// Import the storage trait and local adapter - Purpose: Compare cloud and local answers
use canonical_transform_atlas::storage_adapter::{LocalStorage, StorageAdapter};
// Import the in-memory store - Purpose: Simulate a cloud with no network
use object_store::memory::InMemory;
// Import the shared pointer type - Purpose: Hand the store to the adapter
use std::sync::Arc;

// Define a function called simulated taking an address - Purpose: Build an adapter for the address backed by an empty in-memory store
fn simulated(address: &str) -> Box<dyn StorageAdapter> {
    // Parse the address - Purpose: Get the home container
    let home = location_resolution_parse_cloud(address).unwrap();
    // Build the adapter - Purpose: Wrap the in-memory store
    Box::new(cloud_storage_adapter_new(&home, Arc::new(InMemory::new())).unwrap())
}

// Define a function called copy_starter_atlas taking an adapter and a base - Purpose: Upload every starter atlas file into the simulated cloud
fn copy_starter_atlas(cloud: &dyn StorageAdapter, base: &str) {
    // Loop block: For each local file, repeat the following steps - Purpose: Copy it byte for byte
    for path in LocalStorage.list_files("starter_atlas").unwrap() {
        // Compute the cloud address - Purpose: Keep the relative name
        let target = format!("{}/{}", base, path.trim_start_matches("starter_atlas/"));
        // Upload the bytes - Purpose: Fill the simulated bucket
        cloud.write_file(&target, &LocalStorage.read_file(&path).unwrap()).unwrap();
    }
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called the_three_cloud_forms_load_the_same_atlas_as_the_local_path - Purpose: Simulate the four location forms acceptance idea with no cloud
fn the_three_cloud_forms_load_the_same_atlas_as_the_local_path() {
    // Load the local atlas - Purpose: Get the reference answer
    let local = format!("{:?}", atlas_loading_load_atlas(&LocalStorage, "starter_atlas").unwrap());
    // Loop block: For each cloud style address, repeat the following steps - Purpose: Check every platform form
    for base in ["gs://bucket/atlas", "s3://bucket/atlas", "abfss://files@store1.dfs.core.windows.net/atlas", "gs://bucket"] {
        // Build the simulated adapter - Purpose: Serve the address
        let cloud = simulated(base);
        // Fill it - Purpose: Put the starter atlas in the simulated cloud
        copy_starter_atlas(cloud.as_ref(), base);
        // Load through the cloud adapter, with a trailing slash on one run - Purpose: Prove trailing slashes do not change the answer
        let loaded = format!("{:?}", atlas_loading_load_atlas(cloud.as_ref(), &format!("{}/", base)).unwrap());
        // Assert byte-identical results - Purpose: Prove the cloud answer equals the local answer
        assert_eq!(loaded, local, "{}", base);
    }
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called read_write_list_exists_round_trip - Purpose: Prove all four operations on the simulated store
fn read_write_list_exists_round_trip() {
    // Build the adapter - Purpose: Start empty
    let cloud = simulated("s3://bucket/data");
    // Write two objects out of order - Purpose: Test sorted listing
    cloud.write_file("s3://bucket/data/b.txt", b"two").unwrap();
    // Write the other object - Purpose: Test sorted listing
    cloud.write_file("s3://bucket/data/a/c.txt", b"one").unwrap();
    // Write an object outside the folder - Purpose: Prove prefix filtering
    cloud.write_file("s3://bucket/other/z.txt", b"no").unwrap();
    // Assert the sorted listing - Purpose: Prove determinism and prefix behavior
    assert_eq!(cloud.list_files("s3://bucket/data").unwrap(), vec!["s3://bucket/data/a/c.txt", "s3://bucket/data/b.txt"]);
    // Assert a missing folder lists empty - Purpose: Match the local adapter
    assert!(cloud.list_files("s3://bucket/missing").unwrap().is_empty());
    // Assert reading - Purpose: Prove the bytes come back
    assert_eq!(cloud.read_file("s3://bucket/data/b.txt").unwrap(), b"two");
    // Assert existence - Purpose: Prove exists and not exists
    assert!(cloud.file_exists("s3://bucket/data/b.txt") && !cloud.file_exists("s3://bucket/data/none.txt") && !cloud.file_exists("s3://bucket/data/../x"));
}
