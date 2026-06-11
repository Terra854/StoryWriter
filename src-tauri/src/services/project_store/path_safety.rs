// Implements local project-file behavior for Path safety. This layer preserves project
// Markdown, JSON, and JSONL files as the source of truth.
use std::path::{Component, Path, PathBuf};

/// Implements the normalize project relative operation for Path safety.
pub fn normalize_project_relative(path: impl AsRef<Path>) -> Result<PathBuf, String> {
    let mut normalized = PathBuf::new();
    for component in path.as_ref().components() {
        match component {
            Component::Normal(part) => normalized.push(part),
            Component::CurDir => {}
            _ => return Err("Path must stay inside the project directory".to_string()),
        }
    }
    Ok(normalized)
}

/// Implements the join project path operation for Path safety.
pub fn join_project_path(
    root: impl AsRef<Path>,
    relative: impl AsRef<Path>,
) -> Result<PathBuf, String> {
    Ok(root.as_ref().join(normalize_project_relative(relative)?))
}
