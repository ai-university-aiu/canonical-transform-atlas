// Import the error helpers - Purpose: Report configuration failures in the shared error shape
use crate::error_model::{error_model_storage, AtlasResult};
// Import the shared adapter - Purpose: Reuse the common translation code
use crate::cloud_storage_adapter::cloud_storage_adapter_new;
// Import the location type - Purpose: Know which bucket to open
use crate::location_resolution::CloudLocation;
// Import the storage trait - Purpose: Return the adapter behind the trait
use crate::storage_adapter::StorageAdapter;
// Import the Google store builder and the empty credential type - Purpose: Use the platform's standard credential search and talk to a local look-alike with no credential
use object_store::gcp::{GcpCredential, GoogleCloudStorageBuilder};
// Import the client options and static credential provider - Purpose: Allow plain http and send no secret when pointed at a local look-alike
use object_store::{ClientOptions, StaticCredentialProvider};
// Import the shared pointer type - Purpose: Hand the store to the adapter
use std::sync::Arc;

// Define a function called google_cloud_storage_open taking a cloud location - Purpose: Open a Google Cloud Storage bucket through the standard credential search
pub fn google_cloud_storage_open(location: &CloudLocation) -> AtlasResult<Box<dyn StorageAdapter>> {
    // Start from the standard environment variables for the bucket - Purpose: Let the platform find credentials so the core never sees them
    let mut builder = GoogleCloudStorageBuilder::from_env().with_bucket_name(location.container.clone());
    // Conditional block: If the standard emulator variable STORAGE_EMULATOR_HOST is set, then perform the following actions - Purpose: Follow the documented Google convention for talking to a local look-alike such as fake-gcs-server instead of the real service
    if let Some(host) = std::env::var("STORAGE_EMULATOR_HOST").ok().filter(|host| !host.is_empty()) {
        // Add the scheme when the host has none - Purpose: Accept both 127.0.0.1:4443 and http://127.0.0.1:4443 as the convention allows
        let url = if host.contains("://") { host } else { format!("http://{}", host) };
        // Point the client at the look-alike with an empty credential and plain http allowed - Purpose: Send no secret and make no call to the real Google service
        builder = builder.with_base_url(&url).with_credentials(Arc::new(StaticCredentialProvider::new(GcpCredential { bearer: String::new() }))).with_client_options(ClientOptions::new().with_allow_http(true));
    }
    // Build the store - Purpose: Finish the client and report a configuration failure without echoing any setting
    let store = builder.build().map_err(|_| error_model_storage(&location.base, "The Google Cloud Storage client could not be configured."))?;
    // Return the adapter to the calling function - Purpose: Give the caller a ready storage adapter
    Ok(Box::new(cloud_storage_adapter_new(location, Arc::new(store))?))
}
