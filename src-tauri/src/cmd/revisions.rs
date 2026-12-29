// Exposes Revisions operations as Tauri commands. Command functions deserialize renderer
// payloads, delegate to services, and return frontend-safe errors.
use crate::models::revision::{
    ListRevisionsRequest, ListRevisionsResponse, PreviewRevisionRequest, PreviewRevisionResponse,
    RestoreRevisionRequest, RestoreRevisionResponse, RevisionOwner,
};

/// Handles the revision command status Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn revision_command_status() -> &'static str {
    "revision commands registered"
}

/// Handles the list revisions Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn list_revisions(request: ListRevisionsRequest) -> Result<ListRevisionsResponse, String> {
    crate::services::revisions::revision_history::list_revisions(request)
}

/// Rebuild only the reviewed index, returning the project-relative path to its exact original.
#[tauri::command]
pub fn repair_revision_history(
    project_path: String,
    expected_manifest_version: String,
    owner: RevisionOwner,
) -> Result<String, String> {
    crate::services::revisions::revision_history::repair_reviewed_history(
        std::path::Path::new(&project_path),
        &expected_manifest_version,
        &owner,
    )
}

/// Copy a blocked project to a new folder without opening it or replaying its journal.
#[tauri::command]
pub fn rescue_pending_save(
    project_path: String,
    destination_parent: String,
) -> Result<String, String> {
    crate::services::revisions::revision_history::rescue_pending_save(
        std::path::Path::new(&project_path),
        std::path::Path::new(&destination_parent),
    )
}

/// Handles the preview revision Tauri command by validating inputs and delegating to backend
/// services.
pub fn preview_revision(
    request: PreviewRevisionRequest,
) -> Result<PreviewRevisionResponse, String> {
    crate::services::revisions::revision_history::preview_revision(request)
}

/// Do not present a snapshot from a replacement project, even with identical local IDs.
#[tauri::command(rename = "preview_revision")]
pub fn preview_revision_checked(
    request: PreviewRevisionRequest,
    owner: RevisionOwner,
) -> Result<PreviewRevisionResponse, String> {
    crate::services::project_store::atomic_write::verify_project(
        std::path::Path::new(&request.project_path),
        &owner.project_id,
        std::path::Path::new(&owner.resolved_root),
    )?;
    preview_revision(request)
}

/// Require the aggregate version of the entry that was visibly reviewed before restoring.
#[tauri::command(rename = "restore_revision")]
pub fn restore_revision_checked(
    request: RestoreRevisionRequest,
    expected_disk_version: String,
    preview_token: String,
    owner: RevisionOwner,
) -> Result<RestoreRevisionResponse, String> {
    crate::services::revisions::revision_history::restore_reviewed_world(
        request,
        &expected_disk_version,
        &preview_token,
        &owner,
    )
}

/// Handles the restore revision Tauri command by validating inputs and delegating to backend
/// services.
pub fn restore_revision(
    request: RestoreRevisionRequest,
) -> Result<RestoreRevisionResponse, String> {
    crate::services::revisions::revision_history::restore_revision(request)
}
