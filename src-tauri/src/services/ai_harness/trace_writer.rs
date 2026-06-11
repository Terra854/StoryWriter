// Implements AI harness behavior for Trace writer. Model output is parsed, repaired, traced,
// or staged so author content is never silently overwritten.
use std::path::Path;

use crate::services::project_store::jsonl_store::append_jsonl;

/// Implements the write trace operation for Trace writer.
pub fn write_trace<T: serde::Serialize>(path: impl AsRef<Path>, event: &T) -> Result<(), String> {
    append_jsonl(path, event)
}
