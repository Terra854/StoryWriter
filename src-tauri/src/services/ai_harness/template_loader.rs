// Implements AI harness behavior for Template loader. Model output is parsed, repaired,
// traced, or staged so author content is never silently overwritten.
use std::fs;
use std::path::Path;

/// Implements the load template operation for Template loader.
pub fn load_template(path: impl AsRef<Path>) -> Result<String, String> {
    fs::read_to_string(path).map_err(|err| err.to_string())
}
