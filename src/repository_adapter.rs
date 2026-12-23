// Import the error helpers - Purpose: Report repository failures in the shared shape
use crate::error_model::{error_model_new, AtlasError, AtlasResult, ErrorKind};
// Import the process command type - Purpose: Call the installed Git program
use std::process::Command;

// Define a trait called RepositoryAdapter - Purpose: Hide the Git program behind two operations so tests can use fakes
pub trait RepositoryAdapter {
    // Declare the tag resolution operation - Purpose: Turn a tag into the commit hash it points at
    fn resolve_tag(&self, repository_location: &str, version_tag: &str) -> AtlasResult<String>;
    // Declare the checkout operation - Purpose: Place a commit into a fresh folder
    fn check_out_commit(&self, repository_location: &str, commit_hash: &str, destination: &str) -> AtlasResult<()>;
}

// Describe the derived traits of GitRepository - Purpose: Allow cheap creation
#[derive(Debug, Clone, Copy, Default)]
// Define a structure called GitRepository - Purpose: Use the Git program already installed on the machine
pub struct GitRepository;

// Define a function called repository_adapter_failure taking a location and a message - Purpose: Build a repository error
fn repository_adapter_failure(location: &str, message: &str) -> AtlasError {
    // Return the error to the calling function - Purpose: Report repository problems the same way everywhere
    error_model_new(ErrorKind::Repository, "repository_unavailable", message, "Check the repository location, the tag, and your Git credentials.", location)
}

// Define a function called repository_adapter_run_git taking a list of arguments and a location - Purpose: Run Git without prompts and return its standard output
fn repository_adapter_run_git(arguments: &[&str], location: &str) -> AtlasResult<String> {
    // Conditional block: If the location starts with a hyphen, then perform the following actions - Purpose: Stop a hostile location from being read as an option
    if location.starts_with('-') {
        // Return a repository error to the calling function - Purpose: Refuse the location
        return Err(repository_adapter_failure(location, "The repository location may not start with a hyphen."));
    }
    // Run Git with prompts turned off - Purpose: Never hang waiting for a password
    let output = Command::new("git").args(arguments).env("GIT_TERMINAL_PROMPT", "0").output().map_err(|failure| repository_adapter_failure(location, &format!("Git could not be started: {}", failure)))?;
    // Conditional block: If Git failed, then perform the following actions - Purpose: Report the failure
    if !output.status.success() {
        // Return a repository error to the calling function - Purpose: Include only the first line of Git's complaint
        return Err(repository_adapter_failure(location, &format!("Git failed: {}", String::from_utf8_lossy(&output.stderr).lines().next().unwrap_or("no message"))));
    }
    // Return the standard output text to the calling function - Purpose: Give the caller Git's answer
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

// Describe the implementation of the repository trait for GitRepository - Purpose: Make Git usable wherever a repository adapter is wanted
impl RepositoryAdapter for GitRepository {
    // Define the tag resolution operation - Purpose: Ask the repository which commit the tag points at
    fn resolve_tag(&self, repository_location: &str, version_tag: &str) -> AtlasResult<String> {
        // Create the two reference patterns for the tag and its peeled form - Purpose: Resolve annotated tags to their commit
        let (plain, peeled) = (format!("refs/tags/{}", version_tag), format!("refs/tags/{}^{{}}", version_tag));
        // Run ls-remote - Purpose: Read the tag without cloning
        let output = repository_adapter_run_git(&["ls-remote", "--", repository_location, &plain, &peeled], repository_location)?;
        // Find the peeled line first, then the plain line - Purpose: Prefer the commit an annotated tag points at
        let line = output.lines().find(|line| line.ends_with("^{}")).or_else(|| output.lines().next());
        // Conditional block: Return the first word of the line or an error - Purpose: Report a missing tag
        match line.and_then(|text| text.split_whitespace().next()) {
            // Match a found hash - Purpose: Return it
            Some(hash) => Ok(hash.to_string()),
            // Match no line - Purpose: Report that the tag does not exist
            None => Err(repository_adapter_failure(repository_location, &format!("The tag {} does not exist.", version_tag))),
        }
    }

    // Define the checkout operation - Purpose: Clone the repository and check out one commit
    fn check_out_commit(&self, repository_location: &str, commit_hash: &str, destination: &str) -> AtlasResult<()> {
        // Conditional block: If the commit is not hexadecimal, then perform the following actions - Purpose: Never pass odd text to Git
        if commit_hash.len() < 7 || !commit_hash.chars().all(|letter| letter.is_ascii_hexdigit()) {
            // Return a repository error to the calling function - Purpose: Name the bad commit text
            return Err(repository_adapter_failure(repository_location, "The recorded commit_hash is not a hexadecimal commit name."));
        }
        // Clone the repository into the destination - Purpose: Get the code
        repository_adapter_run_git(&["clone", "--quiet", "--", repository_location, destination], repository_location)?;
        // Check out the commit inside the clone and return the result to the calling function - Purpose: Test exactly the recorded code
        repository_adapter_run_git(&["-C", destination, "checkout", "--quiet", commit_hash], repository_location).map(|_| ())
    }
}
