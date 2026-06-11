// Implements backend service logic for File. Service modules own business rules so command
// handlers remain small and predictable.
use std::fs;
use std::io::Result;
use std::path::Path;

/// Implements the read file content operation for File.
pub fn read_file_content<P: AsRef<Path>>(path: P) -> Result<String> {
    fs::read_to_string(path)
}

/// Implements the write file content operation for File.
pub fn write_file_content<P: AsRef<Path>>(path: P, content: &str) -> Result<()> {
    if let Some(parent) = path.as_ref().parent() {
        if !parent.exists() {
            fs::create_dir_all(parent)?;
        }
    }
    fs::write(path, content)
}
