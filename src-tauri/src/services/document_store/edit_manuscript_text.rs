// Implements manuscript and document-store behavior for Edit manuscript text. Service
// functions own validation and workspace updates behind thin Tauri commands.
use crate::models::document_store_edit_manuscript_text::{
    EditManuscriptTextRequest, EditManuscriptTextResponse,
};
use crate::services::project_store::project_lifecycle::save_document_with_title_and_revision_source;

/// Implements the edit manuscript text operation for Edit manuscript text.
pub fn edit_manuscript_text(
    request: EditManuscriptTextRequest,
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
    let active_document = save_document_with_title_and_revision_source(
        request.project_path,
        request.story_id.trim(),
        request.document_id.trim(),
        &request.content,
        request.title.as_deref(),
        revision_source,
        revision_summary,
    )?;

    Ok(EditManuscriptTextResponse { active_document })
}
