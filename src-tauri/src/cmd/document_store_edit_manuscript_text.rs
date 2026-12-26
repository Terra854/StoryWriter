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

/// Keep the existing wire name while allowing version-aware editors to supply a save guard.
#[tauri::command(rename = "edit_manuscript_text")]
pub fn edit_manuscript_text_checked(
    request: EditManuscriptTextRequest,
    guard: Option<crate::models::document_store_edit_manuscript_text::SaveGuard>,
) -> Result<EditManuscriptTextResponse, String> {
    crate::services::document_store::edit_manuscript_text::edit_checked(
        request,
        guard.as_ref().and_then(|g| g.expected_disk_version.as_deref()),
    )
}

/// Manage only editor recovery data under the private application data directory.
#[tauri::command]
pub fn recover_editor_draft(
    project_path: String,
    action: String,
    draft: crate::services::document_store::draft_recovery::EditorDraft,
) -> Result<Option<crate::services::document_store::draft_recovery::EditorDraft>, String> {
    crate::services::document_store::draft_recovery::recover(&project_path, &action, draft)
}
