// Exposes Document store edit manuscript text operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::document_store_edit_manuscript_text::{
    EditManuscriptTextRequest, EditManuscriptTextResponse,
};

/// Handles the edit manuscript text Tauri command by validating inputs and delegating to
/// backend services.
pub fn edit_manuscript_text(
    request: EditManuscriptTextRequest,
) -> Result<EditManuscriptTextResponse, String> {
    crate::services::document_store::edit_manuscript_text::edit_manuscript_text(request)
}

/// Reject legacy renderer requests that never observed the current document version.
#[tauri::command(rename = "edit_manuscript_text")]
pub async fn dispatch_manuscript_edit(
    request: EditManuscriptTextRequest,
    guard: Option<crate::models::document_store_edit_manuscript_text::SaveGuard>,
) -> Result<EditManuscriptTextResponse, String> {
    crate::cmd::project::project_io(move || edit_manuscript_text_checked(request, guard)).await
}

/// Enforce the same precondition for the desktop adapter and direct contract tests.
pub fn edit_manuscript_text_checked(
    request: EditManuscriptTextRequest,
    guard: Option<crate::models::document_store_edit_manuscript_text::SaveGuard>,
) -> Result<EditManuscriptTextResponse, String> {
    let expected = super::project::reviewed_write_version(
        guard.as_ref().and_then(|g| g.expected_disk_version.as_deref()),
    )?;
    let owner = guard
        .as_ref()
        .and_then(|g| g.expected_project_id.as_deref().zip(g.expected_root.as_deref()))
        .ok_or("save_conflict: Reopen the project before saving this document.")?;
    crate::services::document_store::edit_manuscript_text::edit_bound(
        request,
        Some(expected),
        Some((owner.0, std::path::Path::new(owner.1))),
    )
}

/// Manage only editor recovery data under the private application data directory.
#[tauri::command]
pub async fn recover_editor_draft(
    project_path: String,
    action: String,
    draft: crate::services::document_store::draft_recovery::EditorDraft,
) -> Result<Option<crate::services::document_store::draft_recovery::EditorDraft>, String> {
    crate::cmd::project::project_io(move || {
        crate::services::document_store::draft_recovery::recover(&project_path, &action, draft)
    })
    .await
}

/// Write only a fresh Markdown file chosen in the recovery dialog. Never replace an existing file.
#[tauri::command]
pub fn save_draft_copy(path: String, content: String) -> Result<(), String> {
    use std::io::Write;
    let path = std::path::Path::new(&path);
    if !path.is_absolute() || !path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("md")) {
        return Err("Choose a new Markdown file (.md).".into());
    }
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| format!("Choose a new file for the recovery copy. {e}"))?;
    file.write_all(content.as_bytes())
        .and_then(|_| file.sync_all())
        .map_err(|e| format!("The copy may be incomplete. Your draft is still available. {e}"))
}
