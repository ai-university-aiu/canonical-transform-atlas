// Import the error helpers - Purpose: Report configuration failures in the shared error shape
use crate::error_model::{error_model_storage, AtlasResult};
// Import the shared adapter - Purpose: Reuse the common translation code
use crate::cloud_storage_adapter::cloud_storage_adapter_new;
// Import the location type - Purpose: Know which bucket to open
use crate::location_resolution::CloudLocation;
// Import the storage trait - Purpose: Return the adapter behind the trait
use crate::storage_adapter::StorageAdapter;
// Import the Amazon store builder - Purpose: Use the platform's standard credential search
use object_store::aws::AmazonS3Builder;
// Import the shared pointer type - Purpose: Hand the store to the adapter
use std::sync::Arc;

// Define a function called amazon_web_services_storage_open taking a cloud location - Purpose: Open an Amazon Simple Storage Service bucket through the standard credential search
pub fn amazon_web_services_storage_open(location: &CloudLocation) -> AtlasResult<Box<dyn StorageAdapter>> {
    // Build the store from the standard environment variables for the bucket - Purpose: Let the platform find credentials so the core never sees them
    let store = AmazonS3Builder::from_env().with_bucket_name(location.container.clone()).build().map_err(|_| error_model_storage(&location.base, "The Amazon Simple Storage Service client could not be configured."))?;
    // Return the adapter to the calling function - Purpose: Give the caller a ready storage adapter
    Ok(Box::new(cloud_storage_adapter_new(location, Arc::new(store))?))
}
