// Import the error helpers - Purpose: Report unknown or unbuilt address forms
use crate::error_model::{error_model_new, error_model_usage, AtlasResult, ErrorKind};
// Import the storage trait and local adapter - Purpose: Return the adapter that serves an address
use crate::storage_adapter::{LocalStorage, StorageAdapter};

// Describe the derived traits of LocationScheme - Purpose: Allow comparing and printing in tests
#[derive(Debug, Clone, PartialEq, Eq)]
// Define an enumeration called LocationScheme - Purpose: Name each address form of the Specification
pub enum LocationScheme {
    // Define the variant Local - Purpose: A plain local path
    Local,
    // Define the variant GoogleCloudStorage - Purpose: A gs:// address
    GoogleCloudStorage,
    // Define the variant AmazonSimpleStorageService - Purpose: An s3:// address
    AmazonSimpleStorageService,
    // Define the variant AzureBlobStorage - Purpose: An abfss:// address
    AzureBlobStorage,
    // Define the variant Unknown carrying the scheme text - Purpose: Report schemes the tool does not know
    Unknown(String),
}

// Define a function called location_resolution_scheme_of taking a location - Purpose: Recognize which address form a location uses
pub fn location_resolution_scheme_of(location: &str) -> LocationScheme {
    // Conditional block: Choose by the text before the separator - Purpose: Map each scheme to its form
    match location.split_once("://") {
        // Match gs:// - Purpose: Google Cloud Storage
        Some(("gs", _)) => LocationScheme::GoogleCloudStorage,
        // Match s3:// - Purpose: Amazon Simple Storage Service
        Some(("s3", _)) => LocationScheme::AmazonSimpleStorageService,
        // Match abfss:// - Purpose: Azure Blob Storage
        Some(("abfss", _)) => LocationScheme::AzureBlobStorage,
        // Match any other scheme - Purpose: Report it as unknown
        Some((other, _)) => LocationScheme::Unknown(other.to_string()),
        // Match no scheme - Purpose: Treat the text as a local path
        None => LocationScheme::Local,
    }
}

// Define a function called location_resolution_choose_storage taking a location - Purpose: Pick the storage adapter that serves a location
pub fn location_resolution_choose_storage(location: &str) -> AtlasResult<Box<dyn StorageAdapter>> {
    // Conditional block: Choose by the scheme - Purpose: Select the adapter or report why none exists
    match location_resolution_scheme_of(location) {
        // Match a local path - Purpose: Return the local adapter
        LocationScheme::Local => Ok(Box::new(LocalStorage)),
        // Match an unknown scheme - Purpose: Report a usage error
        LocationScheme::Unknown(scheme) => Err(error_model_usage("unknown_location_scheme", &format!("The location scheme {} is not supported. Use a local path, gs://, s3://, or abfss://.", scheme))),
        // Match the three cloud forms - Purpose: Report honestly that their adapters are not built in version 0.1.0
        _ => Err(error_model_new(ErrorKind::Storage, "cloud_adapter_not_built", "The cloud storage adapter for this address form is not built in version 0.1.0.", "Copy the files to a local folder, or wait for the cloud adapters.", location)),
    }
}
