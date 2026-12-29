//! Desktop boundary for reading and reviewing local story structure.
use crate::services::document_store::scenes;
use crate::services::project_store::atomic_write::read_consistent_bound;
use std::path::Path;

/// Load only the requested story, independently of the active editor tab.
#[tauri::command]
pub async fn read_story_scenes(
    path: String,
    project: String,
    resolved_root: String,
    story: String,
    ids: Option<Vec<String>>,
    catalog: Option<bool>,
) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let root = Path::new(&path);
        read_consistent_bound(root, &project, Path::new(&resolved_root), || match &ids {
            Some(ids) => {
                scenes::read_batch_locked(root, &project, &story, ids, catalog.unwrap_or(false))
            }
            None => scenes::read_story_locked(root, &project, &story),
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Verify only one page of history when the author opens the disclosure.
#[tauri::command]
pub async fn read_scene_history(
    path: String,
    project: String,
    resolved_root: String,
    story: String,
    offset: usize,
) -> Result<serde_json::Value, String> {
    super::project::project_io(move || {
        let root = Path::new(&path);
        read_consistent_bound(root, &project, Path::new(&resolved_root), || {
            crate::services::document_store::scene_history::history_page_locked(
                root, &project, &story, offset,
            )
        })
    })
    .await
}

/// Explicit inspection may disclose old private plans for one immutable group only.
#[tauri::command]
pub async fn inspect_scene_history(
    path: String,
    project: String,
    resolved_root: String,
    story: String,
    group: String,
) -> Result<serde_json::Value, String> {
    super::project::project_io(move || {
        crate::services::document_store::scene_history::inspect(
            Path::new(&path),
            &project,
            Path::new(&resolved_root),
            &story,
            &group,
        )
    })
    .await
}

/// An omitted token is strictly a preview. Apply recomputes all changes under the writer lock.
#[tauri::command]
pub async fn review_scene_change(
    path: String,
    request: serde_json::Value,
    token: Option<String>,
) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        if !request["resolvedRoot"].is_string() {
            return Err("Reopen the project before reviewing scene changes.".into());
        }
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
    resolved_root: String,
    story: String,
    id: String,
    version: String,
) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let root = Path::new(&path);
        read_consistent_bound(root, &project, Path::new(&resolved_root), || {
            scenes::scene_defaults_locked(root, &project, &story, &id, &version)
        })
    })
    .await
    .map_err(|e| e.to_string())?
}
