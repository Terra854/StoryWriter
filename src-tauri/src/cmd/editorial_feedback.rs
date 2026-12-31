//! Inspect a local reader file without writing editorial items or modifying the manuscript.
use crate::services::feedback;

/// Read and parse away from the UI thread. Approval uses the versioned editorial command.
#[tauri::command]
pub async fn preview_editorial_feedback(
    request: feedback::Request,
) -> Result<feedback::Preview, String> {
    super::project::project_io(move || feedback::preview(request)).await
}
