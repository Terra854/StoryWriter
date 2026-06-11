// Implements local project-file behavior for Cache. This layer preserves project Markdown,
// JSON, and JSONL files as the source of truth.
use std::fs;
use std::path::Path;

/// Implements the clear cache operation for Cache.
pub fn clear_cache(root: impl AsRef<Path>) -> Result<(), String> {
    let cache = root.as_ref().join("cache");
    if cache.exists() {
        fs::remove_dir_all(&cache).map_err(|err| err.to_string())?;
    }
    fs::create_dir_all(cache).map_err(|err| err.to_string())
}
