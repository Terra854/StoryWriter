//! Desktop boundary for reading and reviewing local story structure.
use crate::services::document_store::scenes;
use std::path::Path;

/// Load only the requested story, independently of the active editor tab.
#[tauri::command]
pub async fn read_story_scenes(
    path: String,
    project: String,
    story: String,
) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        scenes::read_story(Path::new(&path), &project, &story)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// An omitted token is strictly a preview. Apply recomputes all changes under the writer lock.
#[tauri::command]
pub async fn review_scene_change(
    path: String,
    request: serde_json::Value,
    token: Option<String>,
) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        crate::services::document_store::scene_history::review(
            Path::new(&path),
            &request,
            token.as_deref(),
        )
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Resolve the active editor's optional scene context without reading other manuscripts.
#[tauri::command]
pub async fn read_scene_defaults(
    path: String,
    project: String,
    story: String,
    id: String,
    version: String,
) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        scenes::scene_defaults(Path::new(&path), &project, &story, &id, &version)
    })
    .await
    .map_err(|e| e.to_string())?
}
