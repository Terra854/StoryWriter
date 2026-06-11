// Implements revision tracking for Snapshot store. Revision records preserve preview, restore,
// and attribution data around user-approved changes.
use std::path::Path;

use crate::services::project_store::markdown_store::write_markdown;

/// Implements the write snapshot operation for Snapshot store.
pub fn write_snapshot(path: impl AsRef<Path>, content: &str) -> Result<(), String> {
    write_markdown(path, content)
}
