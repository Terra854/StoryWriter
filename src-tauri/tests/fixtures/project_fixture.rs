// Builds minimal on-disk project fixtures for backend integration tests.
use std::path::Path;

use storytelling_ai_canvas_lib::models::project_manifest::ProjectManifest;
use storytelling_ai_canvas_lib::services::project_store::manifest_repository::write_manifest;

/// Writes the smallest valid project fixture needed by backend tests.
pub fn write_minimal_project(root: &Path) -> Result<ProjectManifest, String> {
    let manifest = ProjectManifest {
        format_version: "1.0.0".to_string(),
        id: "fixture-project".to_string(),
        name: "Fixture Project".to_string(),
        created_at: "2026-05-13T00:00:00Z".to_string(),
        updated_at: "2026-05-13T00:00:00Z".to_string(),
        active_story_id: None,
        active_document_id: None,
        is_test_artifact: true,
    };
    write_manifest(root, &manifest)?;
    Ok(manifest)
}
