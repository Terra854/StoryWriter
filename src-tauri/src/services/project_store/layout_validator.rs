// Implements local project-file behavior for Layout validator. This layer preserves project
// Markdown, JSON, and JSONL files as the source of truth.
use std::path::Path;

/// Implements the validate project root operation for Layout validator.
pub fn validate_project_root(path: impl AsRef<Path>) -> Result<(), String> {
    if !path.as_ref().join("storywriter.project.json").exists() {
        return Err("Missing storywriter.project.json".to_string());
    }
    Ok(())
}
