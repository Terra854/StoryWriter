// Implements local project-file behavior for Markdown store. This layer preserves project
// Markdown, JSON, and JSONL files as the source of truth.
use std::fs;
use std::path::Path;

use super::atomic_write::write_atomic;

/// Implements the read markdown operation for Markdown store.
pub fn read_markdown(path: impl AsRef<Path>) -> Result<String, String> {
    fs::read_to_string(path).map_err(|err| err.to_string())
}

/// Implements the write markdown operation for Markdown store.
pub fn write_markdown(path: impl AsRef<Path>, content: &str) -> Result<(), String> {
    write_atomic(path, content.as_bytes())
}
