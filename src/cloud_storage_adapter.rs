// Import the error helpers - Purpose: Report cloud failures in the shared error shape
use crate::error_model::{error_model_schema, error_model_storage, AtlasError, AtlasResult};
// Import the location parser and types - Purpose: Translate tool locations into object paths
use crate::location_resolution::{location_resolution_parse_cloud, CloudLocation};
// Import the storage trait and size limit - Purpose: Serve the same four operations as local storage with the same limit
use crate::storage_adapter::{StorageAdapter, MAXIMUM_STORED_FILE_BYTES};
// Import the stream collector - Purpose: Gather a listing stream into a list
use futures::TryStreamExt;
// Import the object storage types - Purpose: Talk to any object store through one interface
use object_store::{path::Path as ObjectPath, Error as StoreError, ObjectStore, ObjectStoreExt, PutPayload};
// Import the shared pointer type - Purpose: Share one store handle
use std::sync::Arc;

// Define a structure called CloudStorage - Purpose: Serve one bucket or container of one cloud through the storage trait
pub struct CloudStorage {
    // Define the field home - Purpose: Remember which container this adapter may touch so other containers are refused
    home: CloudLocation,
    // Define the field store - Purpose: Hold the object store, real or simulated, that does the work
    store: Arc<dyn ObjectStore>,
    // Define the field runtime - Purpose: Drive the asynchronous store from synchronous code on one thread
    runtime: tokio::runtime::Runtime,
}

// Define a function called cloud_storage_adapter_new taking a home location and a store - Purpose: Build the adapter around a store the platform module made
pub fn cloud_storage_adapter_new(home: &CloudLocation, store: Arc<dyn ObjectStore>) -> AtlasResult<CloudStorage> {
    // Build a small runtime that runs on the calling thread - Purpose: Avoid spawning background threads
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|_| error_model_storage(&home.base, "The cloud runtime could not be started."))?;
    // Return the adapter to the calling function - Purpose: Give the caller a ready adapter
    Ok(CloudStorage { home: home.clone(), store, runtime })
}

// Define a function called cloud_storage_adapter_map_error taking a location and a store error - Purpose: Turn a store error into a tool error without copying its text
pub fn cloud_storage_adapter_map_error(location: &str, failure: &StoreError) -> AtlasError {
    // Conditional block: Choose the message by the kind of failure - Purpose: Say what went wrong while never echoing text that could hold a secret
    let message = match failure {
        // Match a missing object - Purpose: Tell the user the object is absent
        StoreError::NotFound { .. } => "The object does not exist.",
        // Match denied or unauthenticated requests - Purpose: Point at credentials without showing any
        StoreError::PermissionDenied { .. } | StoreError::Unauthenticated { .. } => "Access was denied or no credentials were found. Provide credentials through the platform's standard environment variables or an attached service identity.",
        // Match every other failure - Purpose: Report an unreachable service
        _ => "The cloud service could not be reached or answered with an error.",
    };
    // Return the storage error to the calling function - Purpose: Give exit code 3 and name the location
    error_model_storage(location, message)
}

// Describe the implementation of the adapter functions - Purpose: Hold the private helpers of CloudStorage
impl CloudStorage {
    // Define a function called object_path taking a location - Purpose: Check a location belongs to this container and turn it into an object path
    fn object_path(&self, location: &str) -> AtlasResult<ObjectPath> {
        // Parse the location - Purpose: Reject bad forms before any request
        let parsed = location_resolution_parse_cloud(location)?;
        // Conditional block: If the container or platform differs from the home, then perform the following actions - Purpose: Never reach into another container by accident
        if parsed.platform != self.home.platform || parsed.container != self.home.container || parsed.account != self.home.account {
            // Return a storage error to the calling function - Purpose: Name the location that does not belong here
            return Err(error_model_storage(location, "The location is in a different container than this adapter serves."));
        }
        // Return the checked object path to the calling function - Purpose: Give the store its key
        ObjectPath::parse(&parsed.path).map_err(|_| error_model_storage(location, "The object path is not valid."))
    }
}

// Describe the implementation of the storage trait for CloudStorage - Purpose: Make cloud locations usable wherever a storage adapter is wanted
impl StorageAdapter for CloudStorage {
    // Define the read operation - Purpose: Read an object, refusing huge ones before downloading
    fn read_file(&self, location: &str) -> AtlasResult<Vec<u8>> {
        // Translate the location - Purpose: Get the object path
        let path = self.object_path(location)?;
        // Ask for the object size only - Purpose: Apply the size limit before reading the body
        let metadata = self.runtime.block_on(self.store.head(&path)).map_err(|failure| cloud_storage_adapter_map_error(location, &failure))?;
        // Conditional block: If the object is too large, then perform the following actions - Purpose: Protect memory exactly as the local adapter does
        if metadata.size > MAXIMUM_STORED_FILE_BYTES {
            // Return a schema error to the calling function - Purpose: Name the oversized object
            return Err(error_model_schema(location, "The file is larger than the allowed size limit."));
        }
        // Download the object bytes - Purpose: Fetch the content
        let bytes = self.runtime.block_on(async { self.store.get(&path).await?.bytes().await }).map_err(|failure| cloud_storage_adapter_map_error(location, &failure))?;
        // Return the bytes to the calling function - Purpose: Give the caller the content
        Ok(bytes.to_vec())
    }

    // Define the size operation - Purpose: Ask the store for the object size alone, so an oversized bundle is refused without being downloaded
    fn file_size(&self, location: &str) -> AtlasResult<u64> {
        // Translate the location - Purpose: Get the object path
        let path = self.object_path(location)?;
        // Ask for the metadata only and return the size to the calling function - Purpose: Never fetch the body
        self.runtime.block_on(self.store.head(&path)).map(|metadata| metadata.size).map_err(|failure| cloud_storage_adapter_map_error(location, &failure))
    }

    // Define the list operation - Purpose: List objects under a prefix in sorted order
    fn list_files(&self, location: &str) -> AtlasResult<Vec<String>> {
        // Translate the location - Purpose: Get the prefix path
        let prefix = self.object_path(location)?;
        // Choose no prefix for the container root - Purpose: List the whole container when the path is empty
        let filter = if prefix.as_ref().is_empty() { None } else { Some(&prefix) };
        // Collect every object under the prefix - Purpose: Walk the whole subtree like the local adapter
        let objects = self.runtime.block_on(self.store.list(filter).try_collect::<Vec<_>>()).map_err(|failure| cloud_storage_adapter_map_error(location, &failure))?;
        // Rebuild the full addresses - Purpose: Return paths that start with the location text the caller used
        let mut files: Vec<String> = objects.iter().map(|object| format!("{}/{}", self.home.base, object.location)).collect();
        // Sort the list - Purpose: Make the order identical on every run
        files.sort();
        // Return the list to the calling function - Purpose: Give the caller the paths
        Ok(files)
    }

    // Define the write operation - Purpose: Store bytes in an object
    fn write_file(&self, location: &str, bytes: &[u8]) -> AtlasResult<()> {
        // Translate the location - Purpose: Get the object path
        let path = self.object_path(location)?;
        // Upload the bytes - Purpose: Store the output
        self.runtime.block_on(self.store.put(&path, PutPayload::from(bytes.to_vec()))).map(|_| ()).map_err(|failure| cloud_storage_adapter_map_error(location, &failure))
    }

    // Define the existence check - Purpose: Tell whether an object exists
    fn file_exists(&self, location: &str) -> bool {
        // Conditional block: If the location translates, ask for its metadata, then perform the following actions - Purpose: Treat every failure as absent like the local adapter
        match self.object_path(location) {
            // Match a good path - Purpose: Ask the store
            Ok(path) => self.runtime.block_on(self.store.head(&path)).is_ok(),
            // Match a bad path - Purpose: Report absent
            Err(_) => false,
        }
    }
}
