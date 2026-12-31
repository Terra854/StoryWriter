//! Keep private plan reads and journaled saves off the desktop event loop.
use crate::services::planning;

/// Opening a legacy project does not initialize its optional planning document.
#[tauri::command]
pub async fn read_planning(owner: planning::Owner) -> Result<planning::Snapshot, String> {
    super::project::project_io(move || planning::load(owner)).await
}

/// Replace the reviewed planning snapshot without editing any source material.
#[tauri::command]
pub async fn save_planning(request: planning::Update) -> Result<planning::Snapshot, String> {
    super::project::project_io(move || planning::save(request)).await
}
