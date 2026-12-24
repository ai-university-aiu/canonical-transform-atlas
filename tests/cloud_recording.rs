// Compile this file only when a cloud feature is on - Purpose: Keep default test runs free of the cloud crates
#![cfg(feature = "cloud_storage")]
// Import the atlas loader and the bundle limit - Purpose: Test the bundle size check through a cloud location
use canonical_transform_atlas::atlas_loading::atlas_loading_load_atlas;
// Import the bundle limit - Purpose: Pin the number the cloud path must apply
use canonical_transform_atlas::bundle_compilation::MAXIMUM_BUNDLE_BYTES;
// Import the cloud adapter and error mapper - Purpose: Test the adapter against a hand-written fake store
use canonical_transform_atlas::cloud_storage_adapter::cloud_storage_adapter_new;
// Import the error helpers - Purpose: Check exit codes and kinds
use canonical_transform_atlas::error_model::{error_model_exit_code, ErrorKind};
// Import the location parser - Purpose: Describe the simulated bucket
use canonical_transform_atlas::location_resolution::location_resolution_parse_cloud;
// Import the storage trait and size limit - Purpose: Drive the adapter and test the limit
use canonical_transform_atlas::storage_adapter::{StorageAdapter, MAXIMUM_STORED_FILE_BYTES};
// Import the object storage types - Purpose: Write the fake store
use object_store::{memory::InMemory, path::Path, GetOptions, GetResult, ListResult, MultipartUpload, ObjectMeta, ObjectStore, PutMultipartOptions, PutOptions, PutPayload, PutResult};
// Import the stream type - Purpose: Match the trait signatures
use futures::stream::{BoxStream, StreamExt};
// Import the shared pointer and lock types - Purpose: Record calls where the test can see them
use std::sync::{Arc, Mutex};

// Describe the derived traits of FakeStore - Purpose: Satisfy the Debug requirement of the store trait
#[derive(Debug)]
// Define a structure called FakeStore - Purpose: Stand in for a cloud client, record each request path, and fail or lie about sizes on demand
struct FakeStore {
    // Define the field inner - Purpose: Hold the real bytes
    inner: InMemory,
    // Define the field calls - Purpose: Record every request in order
    calls: Arc<Mutex<Vec<String>>>,
    // Define the field claimed_size - Purpose: Pretend objects are this large when asked for metadata
    claimed_size: Option<u64>,
    // Define the field failure - Purpose: Choose a failure kind to return for every request
    failure: Option<&'static str>,
}

// Describe the display implementation - Purpose: Satisfy the Display requirement of the store trait
impl std::fmt::Display for FakeStore {
    // Define the format function - Purpose: Print a fixed name
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Write the name - Purpose: Give the fake a label
        write!(formatter, "FakeStore")
    }
}

// Define a function called failing taking a kind - Purpose: Build the store error a failure kind stands for
fn failing(kind: &str, path: &str) -> object_store::Error {
    // Build a source error whose text holds a pretend secret - Purpose: Prove secrets are never copied into tool errors
    let source: Box<dyn std::error::Error + Send + Sync> = "SECRET-TOKEN-123".into();
    // Conditional block: Choose the error by kind - Purpose: Cover denied, unauthenticated, and generic failures
    match kind {
        // Match denied - Purpose: Simulate a permission failure
        "denied" => object_store::Error::PermissionDenied { path: path.to_string(), source },
        // Match unauthenticated - Purpose: Simulate missing credentials
        "unauthenticated" => object_store::Error::Unauthenticated { path: path.to_string(), source },
        // Match anything else - Purpose: Simulate an unreachable service
        _ => object_store::Error::Generic { store: "FakeStore", source },
    }
}

// Describe the store trait implementation - Purpose: Let the adapter use the fake
#[async_trait::async_trait]
// Implement the store trait for the fake - Purpose: Let the adapter use it
impl ObjectStore for FakeStore {
    // Define put_opts - Purpose: Record the path and pass the bytes through
    async fn put_opts(&self, location: &Path, payload: PutPayload, opts: PutOptions) -> object_store::Result<PutResult> {
        // Record the request - Purpose: Let tests check the path
        self.calls.lock().unwrap().push(format!("put:{}", location));
        // Fail on demand - Purpose: Test error mapping
        if let Some(kind) = self.failure { return Err(failing(kind, location.as_ref())); }
        // Pass through - Purpose: Store the bytes
        self.inner.put_opts(location, payload, opts).await
    }
    // Define put_multipart_opts - Purpose: Pass through unused
    async fn put_multipart_opts(&self, location: &Path, opts: PutMultipartOptions) -> object_store::Result<Box<dyn MultipartUpload>> {
        // Pass through - Purpose: Satisfy the trait
        self.inner.put_multipart_opts(location, opts).await
    }
    // Define get_opts - Purpose: Record whether the request was for metadata or content
    async fn get_opts(&self, location: &Path, options: GetOptions) -> object_store::Result<GetResult> {
        // Record the request - Purpose: Prove the size check comes before the download
        self.calls.lock().unwrap().push(format!("{}:{}", if options.head { "head" } else { "get" }, location));
        // Fail on demand - Purpose: Test error mapping
        if let Some(kind) = self.failure { return Err(failing(kind, location.as_ref())); }
        // Ask the real store - Purpose: Get a genuine answer
        let mut result = self.inner.get_opts(location, options).await?;
        // Conditional block: If a size is claimed, then perform the following actions - Purpose: Simulate a huge object without allocating it
        if let Some(size) = self.claimed_size { result.meta.size = size; }
        // Return the answer - Purpose: Finish the request
        Ok(result)
    }
    // Define delete_stream - Purpose: Pass through unused
    fn delete_stream(&self, locations: BoxStream<'static, object_store::Result<Path>>) -> BoxStream<'static, object_store::Result<Path>> {
        // Pass through - Purpose: Satisfy the trait
        self.inner.delete_stream(locations)
    }
    // Define list - Purpose: Record the prefix and pass through
    fn list(&self, prefix: Option<&Path>) -> BoxStream<'static, object_store::Result<ObjectMeta>> {
        // Record the request - Purpose: Let tests check the prefix
        self.calls.lock().unwrap().push(format!("list:{}", prefix.map(|path| path.to_string()).unwrap_or_default()));
        // Conditional block: If a failure is set, then perform the following actions - Purpose: Test error mapping of listings
        if let Some(kind) = self.failure { return futures::stream::once(futures::future::ready(Err(failing(kind, "list")))).boxed(); }
        // Pass through - Purpose: Produce the listing
        self.inner.list(prefix)
    }
    // Define list_with_delimiter - Purpose: Pass through unused
    async fn list_with_delimiter(&self, prefix: Option<&Path>) -> object_store::Result<ListResult> {
        // Pass through - Purpose: Satisfy the trait
        self.inner.list_with_delimiter(prefix).await
    }
    // Define copy_opts - Purpose: Pass through unused
    async fn copy_opts(&self, from: &Path, to: &Path, options: object_store::CopyOptions) -> object_store::Result<()> {
        // Pass through - Purpose: Satisfy the trait
        self.inner.copy_opts(from, to, options).await
    }
}

// Define a function called adapter_with taking an address, a size claim, and a failure - Purpose: Build an adapter over the fake and return the call record
fn adapter_with(address: &str, claimed_size: Option<u64>, failure: Option<&'static str>) -> (Box<dyn StorageAdapter>, Arc<Mutex<Vec<String>>>) {
    // Create the shared record - Purpose: Let the test read the calls
    let calls = Arc::new(Mutex::new(Vec::new()));
    // Build the fake - Purpose: Stand in for the cloud
    let store = FakeStore { inner: InMemory::new(), calls: calls.clone(), claimed_size, failure };
    // Parse the address - Purpose: Describe the home container
    let home = location_resolution_parse_cloud(address).unwrap();
    // Return the adapter and record - Purpose: Give the test both
    (Box::new(cloud_storage_adapter_new(&home, Arc::new(store)).unwrap()), calls)
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called requests_name_exactly_the_expected_paths - Purpose: Prove each tool operation asks the cloud for exactly the right object names
fn requests_name_exactly_the_expected_paths() {
    // Loop block: For each platform address, repeat the following steps - Purpose: Check all three clouds
    for base in ["gs://bucket/atlas", "s3://bucket/atlas", "abfss://files@store1.dfs.core.windows.net/atlas"] {
        // Build the adapter - Purpose: Start a fresh record
        let (adapter, calls) = adapter_with(base, None, None);
        // Perform four operations - Purpose: Exercise the whole trait
        adapter.write_file(&format!("{}/entries/a.yaml", base), b"x").unwrap();
        // Check existence - Purpose: Exercise the existence check
        assert!(adapter.file_exists(&format!("{}/entries/a.yaml", base)));
        // Read the object - Purpose: Exercise reading
        adapter.read_file(&format!("{}/entries/a.yaml", base)).unwrap();
        // List the folder - Purpose: Exercise listing
        adapter.list_files(&format!("{}/entries/", base)).unwrap();
        // Assert the exact conversation - Purpose: Prove paths, order, and that metadata is requested before content
        assert_eq!(*calls.lock().unwrap(), vec!["put:atlas/entries/a.yaml", "head:atlas/entries/a.yaml", "head:atlas/entries/a.yaml", "get:atlas/entries/a.yaml", "list:atlas/entries"], "{}", base);
    }
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called a_bad_or_foreign_location_makes_no_request - Purpose: Prove traversal and other containers are refused before any request
fn a_bad_or_foreign_location_makes_no_request() {
    // Build the adapter - Purpose: Start a fresh record
    let (adapter, calls) = adapter_with("gs://bucket/atlas", None, None);
    // Loop block: For each unacceptable address, repeat the following steps - Purpose: Check them all
    for address in ["gs://bucket/atlas/../secret", "gs://other/atlas/a.yaml", "s3://bucket/atlas/a.yaml", "bucket/atlas"] {
        // Read it - Purpose: Get the refusal
        let failure = adapter.read_file(address).unwrap_err();
        // Assert exit code three - Purpose: Prove the rule
        assert_eq!(error_model_exit_code(&failure), 3, "{}", address);
        // Assert absence - Purpose: Prove no guessing
        assert!(!adapter.file_exists(address));
    }
    // Assert that no request reached the store - Purpose: Prove the checks come first
    assert!(calls.lock().unwrap().is_empty());
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called a_missing_object_is_a_storage_error_naming_the_location - Purpose: Prove missing objects give exit code three
fn a_missing_object_is_a_storage_error_naming_the_location() {
    // Build the adapter - Purpose: Start empty
    let (adapter, _) = adapter_with("s3://bucket/atlas", None, None);
    // Read a missing object - Purpose: Get the error
    let failure = adapter.read_file("s3://bucket/atlas/none.yaml").unwrap_err();
    // Assert kind, exit code, and location - Purpose: Prove the mapping
    assert_eq!((failure.kind, error_model_exit_code(&failure), failure.location.as_str()), (ErrorKind::Storage, 3, "s3://bucket/atlas/none.yaml"));
    // Assert the message - Purpose: Prove it says the object is missing
    assert!(failure.message.contains("does not exist"));
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called denied_and_unreachable_failures_map_to_exit_code_three_without_leaking - Purpose: Prove credential and service failures map to exit code three and never repeat the underlying text
fn denied_and_unreachable_failures_map_to_exit_code_three_without_leaking() {
    // Loop block: For each failure kind, repeat the following steps - Purpose: Check them all
    for kind in ["denied", "unauthenticated", "unreachable"] {
        // Build the adapter - Purpose: Make every request fail
        let (adapter, _) = adapter_with("gs://bucket/atlas", None, Some(kind));
        // Read through it - Purpose: Get the error
        let failure = adapter.read_file("gs://bucket/atlas/a.yaml").unwrap_err();
        // Assert the exit code - Purpose: Prove the mapping
        assert_eq!(error_model_exit_code(&failure), 3, "{}", kind);
        // Assert the secret did not leak anywhere - Purpose: Prove no secret in messages
        assert!(!format!("{:?}", failure).contains("SECRET-TOKEN-123"), "{}", kind);
        // Assert the write fails the same way - Purpose: Prove writes map too
        assert_eq!(error_model_exit_code(&adapter.write_file("gs://bucket/atlas/a.yaml", b"x").unwrap_err()), 3);
        // Assert the listing fails the same way - Purpose: Prove listings map too
        assert!(adapter.list_files("gs://bucket/atlas").is_err());
    }
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called an_oversized_object_is_refused_before_it_is_downloaded - Purpose: Prove the size limit is applied after a metadata request and before any content request
fn an_oversized_object_is_refused_before_it_is_downloaded() {
    // Build an adapter that claims a huge object - Purpose: Simulate it without allocating
    let (adapter, calls) = adapter_with("abfss://files@store1.dfs.core.windows.net/atlas", Some(MAXIMUM_STORED_FILE_BYTES + 1), None);
    // Store a small object - Purpose: Give the fake something to find
    adapter.write_file("abfss://files@store1.dfs.core.windows.net/atlas/big.yaml", b"x").unwrap();
    // Read it - Purpose: Get the refusal
    let failure = adapter.read_file("abfss://files@store1.dfs.core.windows.net/atlas/big.yaml").unwrap_err();
    // Assert the same exit code as the local adapter gives - Purpose: Prove consistency
    assert_eq!(error_model_exit_code(&failure), 2);
    // Assert no content request was made - Purpose: Prove the body was never fetched
    assert!(calls.lock().unwrap().iter().all(|call| !call.starts_with("get:")));
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called an_oversized_bundle_in_the_cloud_is_refused_with_the_bundle_limit_before_it_is_downloaded - Purpose: Prove the bundle limit applies to cloud locations after a size request and before any content request
fn an_oversized_bundle_in_the_cloud_is_refused_with_the_bundle_limit_before_it_is_downloaded() {
    // Build an adapter that claims an object one byte over the bundle limit - Purpose: Simulate it without allocating it
    let (adapter, calls) = adapter_with("gs://bucket/atlas", Some(MAXIMUM_BUNDLE_BYTES + 1), None);
    // Store a small object - Purpose: Give the fake something to find
    adapter.write_file("gs://bucket/atlas/bundle.json", b"{}").unwrap();
    // Load it as an atlas - Purpose: Get the refusal
    let failure = atlas_loading_load_atlas(adapter.as_ref(), "gs://bucket/atlas/bundle.json").unwrap_err();
    // Assert the category, exit code, and message with both numbers - Purpose: Prove the bundle wording, not the general storage wording
    assert_eq!((error_model_exit_code(&failure), failure.code.as_str(), failure.message.as_str()), (2, "schema_violation", "The bundle is refused because it is 16777217 bytes, which is larger than the bundle size limit of 16777216 bytes."));
    // Assert the location is named - Purpose: Prove the report
    assert_eq!(failure.location, "gs://bucket/atlas/bundle.json");
    // Assert no content request was made - Purpose: Prove the body was never fetched
    assert!(calls.lock().unwrap().iter().all(|call| !call.starts_with("get:")), "{:?}", calls.lock().unwrap());
}

// Mark the next function as a test - Purpose: Let the test harness discover and run it
#[test]
// Define a test called a_cloud_bundle_exactly_at_the_limit_passes_the_size_check_and_is_read - Purpose: Prove the boundary through the cloud path, so the next failure is the ordinary parse failure and not the size refusal
fn a_cloud_bundle_exactly_at_the_limit_passes_the_size_check_and_is_read() {
    // Build an adapter that claims an object exactly at the limit - Purpose: Sit on the boundary
    let (adapter, calls) = adapter_with("gs://bucket/atlas", Some(MAXIMUM_BUNDLE_BYTES), None);
    // Store a valid bundle - Purpose: Give the fake a real document
    adapter.write_file("gs://bucket/atlas/bundle.json", &std::fs::read("tests/conformance/starter_atlas_bundle.json").unwrap()).unwrap();
    // Load it as an atlas - Purpose: Prove acceptance
    assert_eq!(atlas_loading_load_atlas(adapter.as_ref(), "gs://bucket/atlas/bundle.json").unwrap().entries.len(), 20);
    // Assert the content was requested - Purpose: Prove the download happened after the size check
    assert!(calls.lock().unwrap().iter().any(|call| call.starts_with("get:")));
}
