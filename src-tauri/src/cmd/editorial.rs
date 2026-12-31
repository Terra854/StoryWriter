//! Editorial commands use the same off-thread project I/O path as other guarded writes.
use crate::services::editorial;

/// Read the opened project's private review records without creating a sidecar.
#[tauri::command]
pub async fn read_editorial(owner: editorial::Owner) -> Result<editorial::Snapshot, String> {
    super::project::project_io(move || editorial::load(owner)).await
}

/// Apply one reviewed mutation or an all-or-nothing import, never a manuscript edit.
#[tauri::command]
pub async fn update_editorial(request: editorial::Update) -> Result<editorial::Snapshot, String> {
    super::project::project_io(move || editorial::update(request)).await
}
