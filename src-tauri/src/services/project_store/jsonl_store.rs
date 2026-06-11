// Implements local project-file behavior for Jsonl store. This layer preserves project
// Markdown, JSON, and JSONL files as the source of truth.
use serde::Serialize;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

/// Implements the append jsonl operation for Jsonl store.
pub fn append_jsonl<T: Serialize>(path: impl AsRef<Path>, value: &T) -> Result<(), String> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    }

    let mut file =
        OpenOptions::new().append(true).create(true).open(path).map_err(|err| err.to_string())?;
    let line = serde_json::to_string(value).map_err(|err| err.to_string())?;
    writeln!(file, "{line}").map_err(|err| err.to_string())
}
