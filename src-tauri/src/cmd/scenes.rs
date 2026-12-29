//! Desktop boundary for reading and reviewing local story structure.
use crate::services::document_store::scenes;
use crate::services::project_store::atomic_write::read_consistent_bound;
use std::path::Path;

/// Read one chapter under the same owner lock used by scene navigation.
/// The review must report inaccessible or excessive files as omissions.
#[tauri::command]
pub async fn read_craft_chapter(
    path: String,
    project: String,
    resolved_root: String,
    story: String,
    id: String,
) -> Result<crate::models::project_workspace::ProjectDocumentContent, String> {
    super::project::project_io(move || {
        let root = Path::new(&path);
        read_consistent_bound(root, &project, Path::new(&resolved_root), || {
            craft_chapter_locked(root, &story, &id)
        })
    })
    .await
}

/// Check both sidecars before the standard reader projects metadata and resolves links.
fn craft_chapter_locked(
    root: &Path,
    story: &str,
    id: &str,
) -> Result<crate::models::project_workspace::ProjectDocumentContent, String> {
    use crate::services::project_store::project_lifecycle::{manuscript_metadata_path, read_document_locked};
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    let metadata = manuscript_metadata_path(&root, story, id)?;
    for file in [metadata.with_extension("md"), metadata] {
        if file.canonicalize().map_err(|e| e.to_string())? != file {
            return Err("The chapter points to a different file.".into());
        }
        let info = file.metadata().map_err(|e| e.to_string())?;
        if !info.is_file() || info.len() > 8 * 1024 * 1024 {
            return Err("Review requires chapter files up to 8 MiB each.".into());
        }
    }
    read_document_locked(&root, story, id)
}

#[cfg(test)]
mod craft_tests {
    use super::*;
    use crate::services::project_store::project_lifecycle::create_project;

    /// A replaced root, invalid ID or oversized file must not look like empty prose.
    #[test]
    fn craft_reads_only_the_reviewed_owner_within_budget() {
        let folder = tempfile::tempdir().unwrap();
        let project = create_project(folder.path(), "Craft").unwrap();
        let root = Path::new(&project.path);
        let resolved = root.canonicalize().unwrap().to_string_lossy().into_owned();
        let read = |owner: String, id: &str| tauri::async_runtime::block_on(read_craft_chapter(
            project.path.clone(), owner, resolved.clone(), "story-main".into(), id.to_owned()
        ));
        let owner = project.id.to_string();
        assert!(read(owner.clone(), "chapter-1").unwrap().content.is_empty());
        assert!(read("other".into(), "chapter-1").is_err());
        assert!(read(owner.clone(), "../chapter-1").is_err());
        let body = root.join("stories/story-main/manuscript/chapter-1.md");
        std::fs::OpenOptions::new().write(true).open(body).unwrap().set_len(8 * 1024 * 1024 + 1).unwrap();
        assert!(read(owner, "chapter-1").unwrap_err().contains("8 MiB"));
    }
}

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
