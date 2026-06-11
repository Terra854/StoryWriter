// Implements local project-file behavior for Atomic write. This layer preserves project
// Markdown, JSON, and JSONL files as the source of truth.
use std::fs;
use std::io::Write;
use std::path::Path;

/// Implements the write atomic operation for Atomic write.
pub fn write_atomic(path: impl AsRef<Path>, content: &[u8]) -> Result<(), String> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    }

    let tmp = path.with_extension("tmp");
    {
        let mut file = fs::File::create(&tmp).map_err(|err| err.to_string())?;
        file.write_all(content).map_err(|err| err.to_string())?;
        file.sync_all().map_err(|err| err.to_string())?;
    }
    fs::rename(tmp, path).map_err(|err| err.to_string())
}
