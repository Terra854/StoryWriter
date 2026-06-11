// Implements local project-file behavior for Json store. This layer preserves project
// Markdown, JSON, and JSONL files as the source of truth.
use serde::{de::DeserializeOwned, Serialize};
use std::fs;
use std::path::Path;

use super::atomic_write::write_atomic;

/// Implements the read json operation for Json store.
pub fn read_json<T: DeserializeOwned>(path: impl AsRef<Path>) -> Result<T, String> {
    let content = fs::read_to_string(path).map_err(|err| err.to_string())?;
    serde_json::from_str(&content).map_err(|err| err.to_string())
}

/// Implements the write json operation for Json store.
pub fn write_json<T: Serialize>(path: impl AsRef<Path>, value: &T) -> Result<(), String> {
    let content = serde_json::to_vec_pretty(value).map_err(|err| err.to_string())?;
    write_atomic(path, &content)
}
