// Import the library pieces main needs - Purpose: Keep main to argument reading and exit code choice only
use canonical_transform_atlas::command_line::{command_line_deliver, command_line_run};
// Import the date formatter - Purpose: Turn the clock into the default as-of date
use canonical_transform_atlas::date_arithmetic::date_arithmetic_format;
// Import the location chooser - Purpose: Find the adapter of the output location
use canonical_transform_atlas::location_resolution::location_resolution_choose_storage;
// Import the exit code rule - Purpose: Map delivery failures to exit codes
use canonical_transform_atlas::error_model::error_model_exit_code;

// Define the main function - Purpose: Run one command and exit with the right code
fn main() {
    // Read the program arguments after the program name - Purpose: Hand them to the library
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    // Read the clock once - Purpose: Provide the default as-of date, the only place the clock is read
    let seconds = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|elapsed| elapsed.as_secs() as i64).unwrap_or(0);
    // Run the command - Purpose: Get the document, exit code, and notices
    let result = command_line_run(&arguments, &date_arithmetic_format(seconds / 86_400));
    // Loop block: For each line for standard error, repeat the following steps - Purpose: Show notices and short error messages
    for line in &result.stderr_lines {
        // Print the line to standard error - Purpose: Keep standard output for the document
        eprintln!("{}", line);
    }
    // Create a number variable called exit_code from the result - Purpose: Allow delivery failures to change it
    let mut exit_code = result.exit_code;
    // Conditional block: If an output location was given, then perform the following actions - Purpose: Store the document there
    if let Some(location) = &result.output_location {
        // Choose the adapter and deliver the document - Purpose: Write through the storage adapter
        if let Err(error) = location_resolution_choose_storage(location).and_then(|storage| command_line_deliver(&result, storage.as_ref())) {
            // Print the short message to standard error - Purpose: Never print a stack trace
            eprintln!("error: {} ({})", error.message, error.code);
            // Set the exit code from the error - Purpose: Report storage problems as exit code three
            exit_code = error_model_exit_code(&error);
        }
    // Conditional block: Otherwise, perform the following actions - Purpose: Print the document to standard output
    } else {
        // Print the document without adding a newline - Purpose: Keep output byte-exact
        print!("{}", result.document);
    }
    // Exit with the chosen code - Purpose: Tell the caller how the run ended
    std::process::exit(exit_code);
}
