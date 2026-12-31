//! Keep saved-story capture and chapter comparison off the desktop event loop.
use crate::services::milestones::{self, Request};

/// This command can publish a new immutable milestone. It never writes a chapter.
#[tauri::command]
pub async fn manuscript_milestones(request: Request) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || milestones::run(request))
        .await
        .map_err(|_| "The milestone operation was interrupted.".to_string())?
}
