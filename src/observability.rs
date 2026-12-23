// Import the JSON macro - Purpose: Build one log line as JSON
use serde_json::json;

// Define a trait called LogSink - Purpose: Hide where log lines go so tests can capture them
pub trait LogSink {
    // Declare the write operation - Purpose: Accept one finished log line
    fn write_line(&mut self, line: &str);
}

// Describe the derived traits of StandardErrorSink - Purpose: Allow cheap creation
#[derive(Debug, Default)]
// Define a structure called StandardErrorSink - Purpose: Send log lines to standard error
pub struct StandardErrorSink;

// Describe the implementation of the sink trait - Purpose: Make standard error usable as a sink
impl LogSink for StandardErrorSink {
    // Define the write operation - Purpose: Print the line to standard error
    fn write_line(&mut self, line: &str) {
        // Print the line to standard error - Purpose: Keep logs out of the result document on standard output
        eprintln!("{}", line);
    }
}

// Define a function called observability_summary_line taking a command and counts - Purpose: Build the one summary log line of a run, with no clock time
pub fn observability_summary_line(command: &str, entries_read: usize, errors: usize, warnings: usize) -> String {
    // Return the JSON text to the calling function - Purpose: Give one machine-readable line per run
    json!({"level": "info", "module": "observability", "command": command, "message": "run finished", "entries_read": entries_read, "error_count": errors, "warning_count": warnings}).to_string()
}

// Define a function called observability_emit_summary taking a sink, a log level, and the line - Purpose: Write the summary only when the level asks for it
pub fn observability_emit_summary(sink: &mut dyn LogSink, log_level: &str, line: &str) {
    // Conditional block: If the log level is info or debug, then perform the following actions - Purpose: Stay quiet at the default warning level
    if log_level == "info" || log_level == "debug" {
        // Write the line to the sink - Purpose: Report the run
        sink.write_line(line);
    }
}
