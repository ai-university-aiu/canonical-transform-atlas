// Import the serde_json value type and json macro - Purpose: Build error envelope documents without hand-written text
use serde_json::{json, Value};

// Describe the derived traits of the error kind enumeration - Purpose: Allow kinds to be copied, compared, and printed in tests
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// Define an enumeration called ErrorKind listing every failure category - Purpose: Let one value decide the exit code and the web status
pub enum ErrorKind {
    // Define the variant for bad options or arguments - Purpose: Map command-line mistakes to exit code two
    Usage,
    // Define the variant for bad settings - Purpose: Map configuration mistakes to exit code two
    Configuration,
    // Define the variant for files that break a schema - Purpose: Map malformed atlas or manifest files to exit code two
    Schema,
    // Define the variant for unreadable or unwritable locations - Purpose: Map storage failures to exit code three
    Storage,
    // Define the variant for rejected credentials - Purpose: Map authentication failures to exit code three
    Authentication,
    // Define the variant for repository failures - Purpose: Map unreachable code repositories to exit code three
    Repository,
    // Define the variant for unknown identifiers - Purpose: Give the service a not-found status
    NotFound,
    // Define the variant for bugs inside the tool - Purpose: Map internal failures to exit code four
    Internal,
}

// Describe the derived traits of the error structure - Purpose: Allow errors to be cloned and printed in tests
#[derive(Debug, Clone)]
// Define a structure called AtlasError holding one failure - Purpose: Carry everything an error document needs in one value
pub struct AtlasError {
    // Define the field holding the failure category - Purpose: Decide the exit code
    pub kind: ErrorKind,
    // Define the field holding the stable machine-readable code - Purpose: Let programs react to a specific failure
    pub code: String,
    // Define the field holding the human message - Purpose: Tell the reader what went wrong
    pub message: String,
    // Define the field holding the advice sentence - Purpose: Tell the reader how to fix the problem
    pub remediation: String,
    // Define the field holding the place of the failure - Purpose: Point the reader at the file or option involved
    pub location: String,
}

// Define a type alias called AtlasResult - Purpose: Shorten every fallible function signature in the crate
pub type AtlasResult<T> = Result<T, AtlasError>;

// Define a function called error_model_new taking kind, code, message, remediation, and location - Purpose: Build one error value in a single place
pub fn error_model_new(kind: ErrorKind, code: &str, message: &str, remediation: &str, location: &str) -> AtlasError {
    // Return a new error holding the given texts to the calling function - Purpose: Hand the finished error to the caller
    AtlasError { kind, code: code.to_string(), message: message.to_string(), remediation: remediation.to_string(), location: location.to_string() }
}

// Define a function called error_model_usage taking a code and a message - Purpose: Build a usage error with generic advice
pub fn error_model_usage(code: &str, message: &str) -> AtlasError {
    // Return a usage error to the calling function - Purpose: Report a bad option the same way everywhere
    error_model_new(ErrorKind::Usage, code, message, "Check the option names and values against the command description.", "command_line")
}

// Define a function called error_model_schema taking a location and a message - Purpose: Build a schema error for a malformed file
pub fn error_model_schema(location: &str, message: &str) -> AtlasError {
    // Return a schema error to the calling function - Purpose: Report malformed input the same way everywhere
    error_model_new(ErrorKind::Schema, "schema_violation", message, "Correct the named file so that it follows the published schema.", location)
}

// Define a function called error_model_storage taking a location and a message - Purpose: Build a storage error for an unreadable location
pub fn error_model_storage(location: &str, message: &str) -> AtlasError {
    // Return a storage error to the calling function - Purpose: Report storage problems the same way everywhere
    error_model_new(ErrorKind::Storage, "storage_unavailable", message, "Check that the location exists and can be read or written.", location)
}

// Define a function called error_model_kind_name taking a kind - Purpose: Give the stable text name of a kind for documents
pub fn error_model_kind_name(kind: ErrorKind) -> &'static str {
    // Conditional block: Choose the name that matches the kind - Purpose: Keep the published names in one place
    match kind {
        // Match the usage kind - Purpose: Name it usage_error
        ErrorKind::Usage => "usage_error",
        // Match the configuration kind - Purpose: Name it configuration_error
        ErrorKind::Configuration => "configuration_error",
        // Match the schema kind - Purpose: Name it schema_error
        ErrorKind::Schema => "schema_error",
        // Match the storage kind - Purpose: Name it storage_error
        ErrorKind::Storage => "storage_error",
        // Match the authentication kind - Purpose: Name it authentication_error
        ErrorKind::Authentication => "authentication_error",
        // Match the repository kind - Purpose: Name it repository_error
        ErrorKind::Repository => "repository_error",
        // Match the not-found kind - Purpose: Name it not_found_error
        ErrorKind::NotFound => "not_found_error",
        // Match the internal kind - Purpose: Name it internal_error
        ErrorKind::Internal => "internal_error",
    }
}

// Define a function called error_model_exit_code taking an error - Purpose: Translate a failure into the exit code of the Specification
pub fn error_model_exit_code(error: &AtlasError) -> i32 {
    // Conditional block: Choose the exit code that matches the kind - Purpose: Keep the exit code rules in one place
    match error.kind {
        // Match usage, configuration, schema, and not-found failures - Purpose: Give them exit code two
        ErrorKind::Usage | ErrorKind::Configuration | ErrorKind::Schema | ErrorKind::NotFound => 2,
        // Match storage, authentication, and repository failures - Purpose: Give them exit code three
        ErrorKind::Storage | ErrorKind::Authentication | ErrorKind::Repository => 3,
        // Match internal failures - Purpose: Give them exit code four
        ErrorKind::Internal => 4,
    }
}

// Define a function called error_model_web_status taking an error - Purpose: Translate a failure into a web status code for the service
pub fn error_model_web_status(error: &AtlasError) -> u16 {
    // Conditional block: Choose the web status that matches the kind - Purpose: Keep the status rules in one place
    match error.kind {
        // Match usage failures - Purpose: Give status 400
        ErrorKind::Usage | ErrorKind::Configuration => 400,
        // Match authentication failures - Purpose: Give status 401
        ErrorKind::Authentication => 401,
        // Match not-found failures - Purpose: Give status 404
        ErrorKind::NotFound => 404,
        // Match schema failures - Purpose: Give status 422
        ErrorKind::Schema => 422,
        // Match internal failures - Purpose: Give status 500
        ErrorKind::Internal => 500,
        // Match storage and repository failures - Purpose: Give status 502
        ErrorKind::Storage | ErrorKind::Repository => 502,
    }
}

// Define a function called error_model_envelope taking an error - Purpose: Build the error_envelope document of the Specification
pub fn error_model_envelope(error: &AtlasError) -> Value {
    // Return the envelope document to the calling function - Purpose: Give programs a stable error shape
    json!({"schema_version": "1.0.0", "error": {"error_kind": error_model_kind_name(error.kind), "error_code": error.code, "message": error.message, "remediation": error.remediation, "location": error.location, "details": {}}})
}
