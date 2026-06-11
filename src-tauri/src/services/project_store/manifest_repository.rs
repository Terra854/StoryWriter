// Implements local project-file behavior for Manifest repository. This layer preserves project
// Markdown, JSON, and JSONL files as the source of truth.
use std::path::Path;

use crate::models::project_manifest::ProjectManifest;

use super::json_store::{read_json, write_json};

/// Implements the manifest path operation for Manifest repository.
pub fn manifest_path(root: impl AsRef<Path>) -> std::path::PathBuf {
    root.as_ref().join("storywriter.project.json")
}

/// Implements the read manifest operation for Manifest repository.
pub fn read_manifest(root: impl AsRef<Path>) -> Result<ProjectManifest, String> {
    read_json(manifest_path(root))
}

/// Implements the write manifest operation for Manifest repository.
pub fn write_manifest(root: impl AsRef<Path>, manifest: &ProjectManifest) -> Result<(), String> {
    write_json(manifest_path(root), manifest)
}
