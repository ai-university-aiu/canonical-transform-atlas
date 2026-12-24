// Compile the Amazon adapter only with its feature - Purpose: Keep the default build free of cloud crates
#[cfg(feature = "amazon_web_services")]
// Declare the module of the Amazon adapter - Purpose: Open Amazon Simple Storage Service buckets
pub mod amazon_web_services_storage;
// Declare the module of atlas bundles - Purpose: Compile and read single-file atlases
pub mod bundle_compilation;
// Declare the module of atlas data types - Purpose: Share one data model
pub mod atlas_model;
// Declare the module of atlas loading - Purpose: Read atlases through storage adapters
pub mod atlas_loading;
// Declare the module of atlas validation - Purpose: Check the atlas itself
pub mod atlas_validation;
// Declare the module of checklist generation - Purpose: Compile review checklists
pub mod checklist_generation;
// Declare the module of checking commands - Purpose: Run validation and verification commands
pub mod command_checking;
// Declare the module of command execution - Purpose: Run search, match, show, and checklist
pub mod command_execution;
// Declare the module of the command line - Purpose: Parse arguments and finish runs
pub mod command_line;
// Declare the module of publishing commands - Purpose: Run ownership, site, bundle, and schema commands
pub mod command_publishing;
// Declare the module of date arithmetic - Purpose: Compare dates without a clock or a vendor library
pub mod date_arithmetic;
// Declare the module of deprecation tracking - Purpose: Check manifests against the atlas
pub mod deprecation_tracking;
// Compile the shared cloud adapter only with a cloud feature - Purpose: Keep the default build free of cloud crates
#[cfg(feature = "cloud_storage")]
// Declare the module of the shared cloud adapter - Purpose: Translate locations for every cloud
pub mod cloud_storage_adapter;
// Declare the module of the error model - Purpose: Share one error type and exit code rules
pub mod error_model;
// Compile the Google adapter only with its feature - Purpose: Keep the default build free of cloud crates
#[cfg(feature = "google_cloud")]
// Declare the module of the Google adapter - Purpose: Open Google Cloud Storage buckets
pub mod google_cloud_storage;
// Declare the module of implementation verification - Purpose: Check canonical code references
pub mod implementation_verification;
// Declare the module of location resolution - Purpose: Choose storage adapters by address form
pub mod location_resolution;
// Compile the Azure adapter only with its feature - Purpose: Keep the default build free of cloud crates
#[cfg(feature = "microsoft_azure")]
// Declare the module of the Azure adapter - Purpose: Open Azure Blob Storage containers
pub mod microsoft_azure_storage;
// Declare the module of manifest loading - Purpose: Read project manifests
pub mod manifest_loading;
// Declare the module of observability - Purpose: Write optional summary log lines
pub mod observability;
// Declare the module of ownership mapping - Purpose: Link teams to entries
pub mod ownership_mapping;
// Declare the module of pattern matching - Purpose: Search and match descriptions
pub mod pattern_matching;
// Declare the module of repository adapters - Purpose: Resolve Git tags
pub mod repository_adapter;
// Declare the module of the repeated key check - Purpose: Refuse repeated mapping keys in YAML
pub mod repeated_key_checking;
// Declare the module of the repeated JSON key check - Purpose: Refuse repeated object keys in JSON
pub mod repeated_json_key_checking;
// Declare the module of report rendering - Purpose: Print documents in every format
pub mod report_rendering;
// Declare the module of safe parsing - Purpose: Parse untrusted files within limits
pub mod safe_parsing;
// Declare the module of SARIF rendering - Purpose: Print findings in the open SARIF format
pub mod sarif_rendering;
// Declare the module of schema publication - Purpose: Publish the JSON schemas
pub mod schema_publication;
// Declare the module of site generation - Purpose: Write the static website
pub mod site_generation;
// Declare the module of storage adapters - Purpose: Hide storage services
pub mod storage_adapter;
// Declare the module of text normalization - Purpose: Turn text into terms
pub mod text_normalization;
// Declare the module of waiver handling - Purpose: Validate and apply waivers
pub mod waiver_handling;
