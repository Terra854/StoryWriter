//! Local guide management is independent of model execution and never grants provider access.
use crate::services::ai_harness::writing_guides as guides;

/// Refresh the library and its current source availability.
#[tauri::command]
pub async fn read_writing_guides(request: guides::Owner) -> Result<guides::Saved, String> {
    super::project::project_io(move || guides::load(request)).await
}

/// Read a named saved chapter for the local passage picker.
#[tauri::command]
pub async fn read_guide_passage(
    request: guides::PassageRequest,
) -> Result<guides::Passage, String> {
    super::project::project_io(move || guides::read_passage(request)).await
}

/// Apply one author-directed, version-guarded library change.
#[tauri::command]
pub async fn save_writing_guides(request: guides::Change) -> Result<guides::Saved, String> {
    super::project::project_io(move || guides::save(request)).await
}
