// Import the error helpers - Purpose: Report configuration failures in the shared error shape
use crate::error_model::{error_model_storage, AtlasResult};
// Import the shared adapter - Purpose: Reuse the common translation code
use crate::cloud_storage_adapter::cloud_storage_adapter_new;
// Import the location type - Purpose: Know which container and account to open
use crate::location_resolution::CloudLocation;
// Import the storage trait - Purpose: Return the adapter behind the trait
use crate::storage_adapter::StorageAdapter;
// Import the Azure store builder - Purpose: Use the platform's standard credential search
use object_store::azure::MicrosoftAzureBuilder;
// Import the shared pointer type - Purpose: Hand the store to the adapter
use std::sync::Arc;

// Define a function called microsoft_azure_storage_open taking a cloud location - Purpose: Open an Azure Blob Storage container through the standard credential search
pub fn microsoft_azure_storage_open(location: &CloudLocation) -> AtlasResult<Box<dyn StorageAdapter>> {
    // Read the account name from the address - Purpose: Name the storage account the address carries
    let account = location.account.clone().unwrap_or_default();
    // Build the store from the standard environment variables for the account and container - Purpose: Let the platform find credentials so the core never sees them
    let store = MicrosoftAzureBuilder::from_env().with_account(account).with_container_name(location.container.clone()).build().map_err(|_| error_model_storage(&location.base, "The Azure Blob Storage client could not be configured."))?;
    // Return the adapter to the calling function - Purpose: Give the caller a ready storage adapter
    Ok(Box::new(cloud_storage_adapter_new(location, Arc::new(store))?))
}
