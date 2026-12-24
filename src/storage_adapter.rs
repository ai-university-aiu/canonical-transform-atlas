// Import the error helpers - Purpose: Report storage failures in the shared error shape
use crate::error_model::{error_model_schema, error_model_storage, AtlasResult};
// Import the file system module - Purpose: Read and write local files
use std::fs;
// Import the path type - Purpose: Walk folders safely
use std::path::Path;

// Define a constant called MAXIMUM_STORED_FILE_BYTES - Purpose: Refuse to read absurdly large files into memory
pub const MAXIMUM_STORED_FILE_BYTES: u64 = 67_108_864;

// Define a trait called StorageAdapter - Purpose: Hide every storage service behind four small operations so tests can use fakes
pub trait StorageAdapter {
    // Declare the read operation - Purpose: Fetch the bytes of one file
    fn read_file(&self, location: &str) -> AtlasResult<Vec<u8>>;
    // Declare the size operation with a default - Purpose: Learn how large a file is without downloading it, so a caller can refuse an oversized file early; the default reads the file and is meant only for simple fakes
    fn file_size(&self, location: &str) -> AtlasResult<u64> {
        // Read the file and return its length to the calling function - Purpose: Give a correct answer even for adapters that cannot ask for the size alone
        self.read_file(location).map(|bytes| bytes.len() as u64)
    }
    // Declare the list operation - Purpose: Fetch the sorted paths of every file under a folder
    fn list_files(&self, location: &str) -> AtlasResult<Vec<String>>;
    // Declare the write operation - Purpose: Store bytes at a location
    fn write_file(&self, location: &str, bytes: &[u8]) -> AtlasResult<()>;
    // Declare the existence check - Purpose: Tell files apart from missing paths
    fn file_exists(&self, location: &str) -> bool;
}

// Describe the derived traits of LocalStorage - Purpose: Allow creating the adapter cheaply
#[derive(Debug, Clone, Copy, Default)]
// Define a structure called LocalStorage - Purpose: Serve ordinary folders and files on the local machine
pub struct LocalStorage;

// Define a function called storage_adapter_collect_files taking a folder and a list - Purpose: Gather files recursively and refuse symbolic links
fn storage_adapter_collect_files(folder: &Path, files: &mut Vec<String>) -> AtlasResult<()> {
    // Read the folder entries - Purpose: Visit every child
    let children = fs::read_dir(folder).map_err(|failure| error_model_storage(&folder.to_string_lossy(), &format!("The folder cannot be read: {}", failure)))?;
    // Loop block: For each child, repeat the following steps - Purpose: Recurse into folders and record files
    for child in children {
        // Unwrap the child or fail with a storage error - Purpose: Report unreadable children
        let path = child.map_err(|failure| error_model_storage(&folder.to_string_lossy(), &failure.to_string()))?.path();
        // Read the metadata without following links - Purpose: Detect symbolic links that could climb out of the atlas
        let metadata = fs::symlink_metadata(&path).map_err(|failure| error_model_storage(&path.to_string_lossy(), &failure.to_string()))?;
        // Conditional block: If the path is a symbolic link, then perform the following actions - Purpose: Refuse paths that may leave the atlas folder
        if metadata.file_type().is_symlink() {
            // Return a schema error to the calling function - Purpose: Name the link
            return Err(error_model_schema(&path.to_string_lossy(), "Symbolic links are not allowed inside an atlas."));
        }
        // Conditional block: If the path is a folder, then perform the following actions - Purpose: Walk the whole tree
        if metadata.is_dir() {
            // Recurse into the folder - Purpose: Collect nested files
            storage_adapter_collect_files(&path, files)?;
        // Conditional block: Otherwise, perform the following actions - Purpose: Record plain files
        } else {
            // Add the path text to the list - Purpose: Report the file
            files.push(path.to_string_lossy().to_string());
        }
    }
    // Return success to the calling function - Purpose: Signal that the walk finished
    Ok(())
}

// Describe the implementation of the storage trait for LocalStorage - Purpose: Make local folders usable wherever a storage adapter is wanted
impl StorageAdapter for LocalStorage {
    // Define the read operation - Purpose: Read a local file, refusing huge ones
    fn read_file(&self, location: &str) -> AtlasResult<Vec<u8>> {
        // Read the metadata of the file - Purpose: Check the size before reading
        let metadata = fs::metadata(location).map_err(|failure| error_model_storage(location, &format!("The file cannot be read: {}", failure)))?;
        // Conditional block: If the file is too large, then perform the following actions - Purpose: Protect memory
        if metadata.len() > MAXIMUM_STORED_FILE_BYTES {
            // Return a schema error to the calling function - Purpose: Name the oversized file
            return Err(error_model_schema(location, "The file is larger than the allowed size limit."));
        }
        // Return the file bytes to the calling function - Purpose: Give the caller the content
        fs::read(location).map_err(|failure| error_model_storage(location, &format!("The file cannot be read: {}", failure)))
    }

    // Define the size operation - Purpose: Report the size of a local file from its metadata, without reading it
    fn file_size(&self, location: &str) -> AtlasResult<u64> {
        // Return the length from the metadata to the calling function - Purpose: Report an unreadable file the same way the read does
        fs::metadata(location).map(|metadata| metadata.len()).map_err(|failure| error_model_storage(location, &format!("The file cannot be read: {}", failure)))
    }

    // Define the list operation - Purpose: List files under a folder in sorted order
    fn list_files(&self, location: &str) -> AtlasResult<Vec<String>> {
        // Create a list variable called files with initial value empty list - Purpose: Collect the paths
        let mut files: Vec<String> = Vec::new();
        // Conditional block: If the folder exists, then perform the following actions - Purpose: Treat a missing folder as empty
        if Path::new(location).is_dir() {
            // Collect the files recursively - Purpose: Fill the list
            storage_adapter_collect_files(Path::new(location), &mut files)?;
        }
        // Sort the list - Purpose: Make the order identical on every machine
        files.sort();
        // Return the list to the calling function - Purpose: Give the caller the paths
        Ok(files)
    }

    // Define the write operation - Purpose: Write a local file, creating folders as needed
    fn write_file(&self, location: &str, bytes: &[u8]) -> AtlasResult<()> {
        // Conditional block: If the file has a parent folder, then perform the following actions - Purpose: Create missing folders
        if let Some(parent) = Path::new(location).parent() {
            // Create the folders - Purpose: Allow writing into new locations
            fs::create_dir_all(parent).map_err(|failure| error_model_storage(location, &format!("The folder cannot be created: {}", failure)))?;
        }
        // Write the bytes and return the result to the calling function - Purpose: Store the output
        fs::write(location, bytes).map_err(|failure| error_model_storage(location, &format!("The file cannot be written: {}", failure)))
    }

    // Define the existence check - Purpose: Tell whether a local file exists
    fn file_exists(&self, location: &str) -> bool {
        // Return whether the path is a file to the calling function - Purpose: Answer the question
        Path::new(location).is_file()
    }
}
