// Implements manuscript and document-store behavior for Edit manuscript text. Service
// functions own validation and workspace updates behind thin Tauri commands.
use crate::models::document_store_edit_manuscript_text::{
    EditManuscriptTextRequest, EditManuscriptTextResponse,
};
use crate::services::project_store::project_lifecycle::save_document_bound;
use std::path::Path;

/// Implements the edit manuscript text operation for Edit manuscript text.
pub fn edit_manuscript_text(
    request: EditManuscriptTextRequest,
) -> Result<EditManuscriptTextResponse, String> {
    edit_checked(request, None)
}

/// Guard the author's last observed disk version when saving the captured draft.
pub fn edit_checked(
    request: EditManuscriptTextRequest,
    expected: Option<&str>,
) -> Result<EditManuscriptTextResponse, String> {
    edit_bound(request, expected, None)
}

/// Desktop callers bind the reviewed version to both an immutable UUID and resolved root.
pub fn edit_bound(
    request: EditManuscriptTextRequest,
    expected: Option<&str>,
    owner: Option<(&str, &Path)>,
) -> Result<EditManuscriptTextResponse, String> {
    if request.story_id.trim().is_empty() {
        return Err("Story id is required before saving manuscript text.".to_string());
    }
    if request.document_id.trim().is_empty() {
        return Err("Document id is required before saving manuscript text.".to_string());
    }

    let revision_source = request.revision_source.as_deref().unwrap_or("manual");
    let revision_summary =
        request.revision_summary.as_deref().unwrap_or("Saved manuscript document");
    let (active_document, _) = save_document_bound(
        Path::new(&request.project_path),
        request.story_id.trim(),
        request.document_id.trim(),
        &request.content,
        request.title.as_deref(),
        Some((revision_source, revision_summary)),
        expected,
        owner,
    )?;

    Ok(EditManuscriptTextResponse { active_document })
}
