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

// Describe the derived traits of CloudPlatform - Purpose: Allow comparing and printing in tests
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// Define an enumeration called CloudPlatform - Purpose: Name the three object storage services the optional adapters serve
pub enum CloudPlatform {
    // Define the variant GoogleCloud - Purpose: Google Cloud Storage addressed by gs://
    GoogleCloud,
    // Define the variant AmazonWebServices - Purpose: Amazon Simple Storage Service addressed by s3://
    AmazonWebServices,
    // Define the variant MicrosoftAzure - Purpose: Azure Blob Storage addressed by abfss://
    MicrosoftAzure,
}

// Describe the derived traits of CloudLocation - Purpose: Allow comparing and printing in tests
#[derive(Debug, Clone, PartialEq, Eq)]
// Define a structure called CloudLocation - Purpose: Hold a cloud address split into platform, container, and path
pub struct CloudLocation {
    // Define the field platform - Purpose: Say which cloud serves the address
    pub platform: CloudPlatform,
    // Define the field container - Purpose: Hold the bucket or container name
    pub container: String,
    // Define the field account - Purpose: Hold the storage account name, which only Azure addresses carry
    pub account: Option<String>,
    // Define the field base - Purpose: Hold the address text before the path so listings can be rebuilt exactly
    pub base: String,
    // Define the field path - Purpose: Hold the object path with no leading or trailing slash, empty for the container root
    pub path: String,
}

// Define a function called location_resolution_bad_cloud taking a location and a reason - Purpose: Build the one error every malformed cloud address gets
fn location_resolution_bad_cloud(location: &str, reason: &str) -> crate::error_model::AtlasError {
    // Return a storage error to the calling function - Purpose: Give exit code 3 and name the address without guessing a repair
    error_model_new(ErrorKind::Storage, "cloud_location_invalid", &format!("The cloud location is not valid: {}.", reason), "Write gs://bucket/path, s3://bucket/path, or abfss://container@account.dfs.core.windows.net/path.", location)
}

// Define a function called location_resolution_check_path taking a location and a path - Purpose: Refuse empty, dotted, backslash, query, and control segments
fn location_resolution_check_path(location: &str, path: &str) -> AtlasResult<()> {
    // Conditional block: If the path has a doubled slash at the start, then perform the following actions - Purpose: Refuse empty segments instead of guessing
    if path.starts_with('/') {
        // Return the error to the calling function - Purpose: Name the empty segment
        return Err(location_resolution_bad_cloud(location, "the path has an empty segment"));
    }
    // Conditional block: If any character is unsafe, then perform the following actions - Purpose: Keep backslashes, query marks, fragments, and control characters out of object names
    if path.chars().any(|character| character.is_control() || matches!(character, '\\' | '?' | '#')) {
        // Return the error to the calling function - Purpose: Explain the rule
        return Err(location_resolution_bad_cloud(location, "the path holds a backslash, a query mark, a fragment mark, or a control character"));
    }
    // Conditional block: If the path is not empty, then perform the following actions - Purpose: Check every segment
    if !path.is_empty() {
        // Loop block: For each segment, repeat the following steps - Purpose: Find empty and dotted segments
        for segment in path.split('/') {
            // Conditional block: If the segment is empty or dotted, then perform the following actions - Purpose: Block path traversal
            if segment.is_empty() || segment == "." || segment == ".." {
                // Return the error to the calling function - Purpose: Name the offending rule
                return Err(location_resolution_bad_cloud(location, "the path has an empty or dotted segment"));
            }
        }
    }
    // Return success to the calling function - Purpose: Signal that the path is safe
    Ok(())
}

// Define a function called location_resolution_split_authority taking a location, a platform, and an authority - Purpose: Turn the text after the scheme into a container and an optional account
fn location_resolution_split_authority(location: &str, platform: CloudPlatform, authority: &str) -> AtlasResult<(String, Option<String>)> {
    // Conditional block: If the authority is empty or holds odd characters, then perform the following actions - Purpose: Refuse a missing container
    if authority.is_empty() || authority.chars().any(|character| character.is_control() || character.is_whitespace() || matches!(character, '\\' | '?' | '#' | ':')) {
        // Return the error to the calling function - Purpose: Name the missing container
        return Err(location_resolution_bad_cloud(location, "the container name is missing or has odd characters"));
    }
    // Conditional block: If the platform is not Azure, then perform the following actions - Purpose: Buckets have no account part
    if platform != CloudPlatform::MicrosoftAzure {
        // Conditional block: If the bucket name holds an at sign, then perform the following actions - Purpose: Refuse the Azure form on the wrong scheme
        if authority.contains('@') {
            // Return the error to the calling function - Purpose: Explain the mistake
            return Err(location_resolution_bad_cloud(location, "a bucket name cannot hold an at sign"));
        }
        // Return the bucket to the calling function - Purpose: Finish the simple case
        return Ok((authority.to_string(), None));
    }
    // Split the Azure authority at the at sign - Purpose: Separate the container from the account host
    let (container, host) = authority.split_once('@').ok_or_else(|| location_resolution_bad_cloud(location, "an abfss address must be abfss://container@account.dfs.core.windows.net/path"))?;
    // Remove the fixed host ending to find the account - Purpose: Learn which storage account to use
    let account = host.strip_suffix(".dfs.core.windows.net").unwrap_or("");
    // Conditional block: If the container or account is missing or dotted, then perform the following actions - Purpose: Refuse unknown hosts
    if container.is_empty() || account.is_empty() || account.contains('.') || container.contains('@') {
        // Return the error to the calling function - Purpose: Explain the required form
        return Err(location_resolution_bad_cloud(location, "an abfss address must be abfss://container@account.dfs.core.windows.net/path"));
    }
    // Return the container and account to the calling function - Purpose: Finish the Azure case
    Ok((container.to_string(), Some(account.to_string())))
}

// Define a function called location_resolution_parse_cloud taking a location - Purpose: Split gs, s3, and abfss addresses into platform, container, and path
pub fn location_resolution_parse_cloud(location: &str) -> AtlasResult<CloudLocation> {
    // Split the address at the scheme separator - Purpose: Find the scheme and the rest
    let (scheme, rest) = location.split_once("://").ok_or_else(|| location_resolution_bad_cloud(location, "there is no scheme"))?;
    // Conditional block: Choose the platform by scheme - Purpose: Map each scheme to its cloud
    let platform = match scheme {
        // Match gs - Purpose: Google Cloud Storage
        "gs" => CloudPlatform::GoogleCloud,
        // Match s3 - Purpose: Amazon Simple Storage Service
        "s3" => CloudPlatform::AmazonWebServices,
        // Match abfss - Purpose: Azure Blob Storage
        "abfss" => CloudPlatform::MicrosoftAzure,
        // Match anything else - Purpose: Refuse non-cloud schemes
        _ => return Err(location_resolution_bad_cloud(location, "the scheme is not gs, s3, or abfss")),
    };
    // Split the rest into authority and path - Purpose: Separate the container from the object path
    let (authority, path) = rest.split_once('/').unwrap_or((rest, ""));
    // Remove one trailing slash but keep a lone doubled slash for rejection - Purpose: Treat a folder address with and without a closing slash alike
    let path = if path == "/" { path } else { path.strip_suffix('/').unwrap_or(path) };
    // Check the path - Purpose: Reject traversal and empty segments
    location_resolution_check_path(location, path)?;
    // Split the authority - Purpose: Learn the container and account
    let (container, account) = location_resolution_split_authority(location, platform, authority)?;
    // Return the parts to the calling function - Purpose: Give adapters a checked address
    Ok(CloudLocation { platform, container, account, base: format!("{}://{}", scheme, authority), path: path.to_string() })
}

// Compile the Google Cloud opener only when its feature is on - Purpose: Keep the default build free of the cloud crates
#[cfg(feature = "google_cloud")]
// Define a function called location_resolution_open_google taking a location - Purpose: Open the Google Cloud Storage adapter
fn location_resolution_open_google(location: &str) -> AtlasResult<Box<dyn StorageAdapter>> {
    // Return the opened adapter to the calling function - Purpose: Let the platform module do the work
    crate::google_cloud_storage::google_cloud_storage_open(&location_resolution_parse_cloud(location)?)
}

// Compile the Amazon opener only when its feature is on - Purpose: Keep the default build free of the cloud crates
#[cfg(feature = "amazon_web_services")]
// Define a function called location_resolution_open_amazon taking a location - Purpose: Open the Amazon Simple Storage Service adapter
fn location_resolution_open_amazon(location: &str) -> AtlasResult<Box<dyn StorageAdapter>> {
    // Return the opened adapter to the calling function - Purpose: Let the platform module do the work
    crate::amazon_web_services_storage::amazon_web_services_storage_open(&location_resolution_parse_cloud(location)?)
}

// Compile the Azure opener only when its feature is on - Purpose: Keep the default build free of the cloud crates
#[cfg(feature = "microsoft_azure")]
// Define a function called location_resolution_open_azure taking a location - Purpose: Open the Azure Blob Storage adapter
fn location_resolution_open_azure(location: &str) -> AtlasResult<Box<dyn StorageAdapter>> {
    // Return the opened adapter to the calling function - Purpose: Let the platform module do the work
    crate::microsoft_azure_storage::microsoft_azure_storage_open(&location_resolution_parse_cloud(location)?)
}

// Compile the not-built reporter unless every cloud feature is on - Purpose: Avoid an unused function in the full build
#[cfg(not(all(feature = "google_cloud", feature = "amazon_web_services", feature = "microsoft_azure")))]
// Define a function called location_resolution_not_built taking a location - Purpose: Report an address form whose feature was not compiled in
fn location_resolution_not_built(location: &str) -> AtlasResult<Box<dyn StorageAdapter>> {
    // Return the not built error to the calling function - Purpose: Keep the default build behaving exactly as version 0.1.0 did
    Err(error_model_new(ErrorKind::Storage, "cloud_adapter_not_built", "The cloud storage adapter for this address form is not built in version 0.1.0.", "Copy the files to a local folder, or wait for the cloud adapters.", location))
}

// Define a function called location_resolution_choose_storage taking a location - Purpose: Pick the storage adapter that serves a location
pub fn location_resolution_choose_storage(location: &str) -> AtlasResult<Box<dyn StorageAdapter>> {
    // Conditional block: Choose by the scheme - Purpose: Select the adapter or report why none exists
    match location_resolution_scheme_of(location) {
        // Match a local path - Purpose: Return the local adapter
        LocationScheme::Local => Ok(Box::new(LocalStorage)),
        // Match an unknown scheme - Purpose: Report a usage error
        LocationScheme::Unknown(scheme) => Err(error_model_usage("unknown_location_scheme", &format!("The location scheme {} is not supported. Use a local path, gs://, s3://, or abfss://.", scheme))),
        // Match gs:// when the feature is compiled in - Purpose: Open Google Cloud Storage
        #[cfg(feature = "google_cloud")]
        // Open the adapter for this arm - Purpose: Open Google Cloud Storage
        LocationScheme::GoogleCloudStorage => location_resolution_open_google(location),
        // Match s3:// when the feature is compiled in - Purpose: Open Amazon Simple Storage Service
        #[cfg(feature = "amazon_web_services")]
        // Open the adapter for this arm - Purpose: Open Amazon Simple Storage Service
        LocationScheme::AmazonSimpleStorageService => location_resolution_open_amazon(location),
        // Match abfss:// when the feature is compiled in - Purpose: Open Azure Blob Storage
        #[cfg(feature = "microsoft_azure")]
        // Open the adapter for this arm - Purpose: Open Azure Blob Storage
        LocationScheme::AzureBlobStorage => location_resolution_open_azure(location),
        // Match googlecloudstorage when its feature is off - Purpose: Report honestly that its adapter is not built into this binary
        #[cfg(not(feature = "google_cloud"))]
        // Report the missing adapter - Purpose: Keep the default build behaving exactly as before
        LocationScheme::GoogleCloudStorage => location_resolution_not_built(location),
        // Match amazonsimplestorageservice when its feature is off - Purpose: Report honestly that its adapter is not built into this binary
        #[cfg(not(feature = "amazon_web_services"))]
        // Report the missing adapter - Purpose: Keep the default build behaving exactly as before
        LocationScheme::AmazonSimpleStorageService => location_resolution_not_built(location),
        // Match azureblobstorage when its feature is off - Purpose: Report honestly that its adapter is not built into this binary
        #[cfg(not(feature = "microsoft_azure"))]
        // Report the missing adapter - Purpose: Keep the default build behaving exactly as before
        LocationScheme::AzureBlobStorage => location_resolution_not_built(location),
    }
}
