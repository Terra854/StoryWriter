// Implements local project-file behavior for Recent projects. This layer preserves project
// Markdown, JSON, and JSONL files as the source of truth.
use std::fs;
use std::path::{Path, PathBuf};

use crate::models::project::RecentProject;
use crate::models::project_manifest::ProjectManifest;

use super::manifest_repository::read_manifest;
use super::project_lifecycle::now_rfc3339;

/// Defines the MAX RECENT PROJECTS constant used by Recent projects.
pub const MAX_RECENT_PROJECTS: usize = 12;

/// Implements the recent projects path operation for Recent projects.
pub fn recent_projects_path(app_data_dir: PathBuf) -> PathBuf {
    app_data_dir.join("recent-projects.json")
}

/// Implements the recent display name operation for Recent projects.
pub fn recent_display_name(manifest: &ProjectManifest) -> String {
    manifest.name.clone()
}

/// Implements the default app data dir operation for Recent projects.
pub fn default_app_data_dir() -> PathBuf {
    if let Ok(path) = std::env::var("STORYWRITER_APP_DATA_DIR") {
        return PathBuf::from(path);
    }

    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home).join(".storywriter");
    }

    std::env::temp_dir().join("storywriter")
}

/// Never probe unrelated drives while recording a selection or removing a stale shortcut.
fn stored_projects(base: &Path) -> Result<Vec<RecentProject>, String> {
    let path = recent_projects_path(base.to_path_buf());
    match fs::read_to_string(path) {
        Ok(content) => serde_json::from_str(&content).map_err(|error| error.to_string()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error.to_string()),
    }
}

/// Serialize only local list mutations. A slow drive must not block a concurrent open.
static RECENTS: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Refresh availability and labels from manifests. Never write back an old list after slow I/O.
pub fn list_recent_projects(app_data_dir: impl AsRef<Path>) -> Result<Vec<RecentProject>, String> {
    let mut projects = stored_projects(app_data_dir.as_ref())?;
    for (index, project) in projects.iter_mut().enumerate() {
        let root = Path::new(&project.root_path);
        project.missing = !root.join("storywriter.project.json").exists();
        if let Ok(manifest) = read_manifest(root) {
            if project.project_id != manifest.id {
                project.word_count = 0;
                project.story_count = 0;
            }
            // Only the last opened project needs live counts as the author saves. This runs
            // in the background, without world entries, chapter bodies or session restoration.
            if index == 0 {
                if let Ok((words, stories)) = project_stats_for_root(root) {
                    project.word_count = words;
                    project.story_count = stories;
                    let _ = cache_counts(app_data_dir.as_ref(), root, &manifest.id, words, stories);
                }
            }
            project.name = recent_display_name(&manifest);
            project.project_id = manifest.id;
            project.last_active_story_id = manifest.active_story_id;
            project.last_active_document_id = manifest.active_document_id;
        }
    }
    projects.sort_by(|left, right| right.last_opened_at.cmp(&left.last_opened_at));
    Ok(projects)
}

/// Merge only the refreshed fields into the latest list. Never recreate a removed row.
fn cache_counts(
    base: &Path,
    root: &Path,
    id: &str,
    words: u32,
    stories: u32,
) -> Result<(), String> {
    let _lock = RECENTS.lock().map_err(|_| "Recent projects are busy.")?;
    let mut projects = stored_projects(base)?;
    if let Some(item) =
        projects.iter_mut().find(|p| p.project_id == id && Path::new(&p.root_path) == root)
    {
        if (item.word_count, item.story_count) != (words, stories) {
            item.word_count = words;
            item.story_count = stories;
            write_recent_projects(base, &projects)?;
        }
    }
    Ok(())
}

/// Opening a project leaves optional counts to the background Home refresh.
pub fn remember_for_open(base: &Path, root: &Path) -> Result<Vec<RecentProject>, String> {
    remember(base, root, &read_manifest(root)?, None)
}

/// Implements the remember project operation for Recent projects.
pub fn remember_project(
    app_data_dir: impl AsRef<Path>,
    root_path: impl AsRef<Path>,
    manifest: &ProjectManifest,
) -> Result<Vec<RecentProject>, String> {
    let root = root_path.as_ref();
    remember(app_data_dir.as_ref(), root, manifest, project_stats_for_root(root).ok())
}

/// Preserve cached counts only while the path and immutable identity both match.
fn remember(
    app_data_dir: &Path,
    root_path: &Path,
    manifest: &ProjectManifest,
    stats: Option<(u32, u32)>,
) -> Result<Vec<RecentProject>, String> {
    // Opening a generated fixture must never promote it into an author's recent projects.
    if manifest.is_test_artifact {
        return remove_recent_project(app_data_dir, root_path);
    }
    let _lock = RECENTS.lock().map_err(|_| "Recent projects are busy.")?;
    let root_path = root_path.to_string_lossy().to_string();
    let mut projects = stored_projects(app_data_dir)?;
    let (word_count, story_count) = stats
        .or_else(|| {
            projects
                .iter()
                .find(|p| p.root_path == root_path && p.project_id == manifest.id)
                .map(|p| (p.word_count, p.story_count))
        })
        .unwrap_or((0, u32::from(manifest.active_story_id.is_some())));
    projects.retain(|project| project.root_path != root_path);
    projects.insert(
        0,
        RecentProject {
            project_id: manifest.id.clone(),
            name: recent_display_name(manifest),
            root_path,
            last_opened_at: now_rfc3339(),
            last_active_story_id: manifest.active_story_id.clone(),
            last_active_document_id: manifest.active_document_id.clone(),
            last_workspace_mode: "files".to_string(),
            missing: false,
            word_count,
            story_count,
            active_branch: None,
        },
    );
    projects.truncate(MAX_RECENT_PROJECTS);
    write_recent_projects(app_data_dir, &projects)?;
    Ok(projects)
}

/// Implements the remember project from root operation for Recent projects.
pub fn remember_project_from_root(
    app_data_dir: impl AsRef<Path>,
    root_path: impl AsRef<Path>,
) -> Result<Vec<RecentProject>, String> {
    let manifest = read_manifest(root_path.as_ref())?;
    remember_project(app_data_dir, root_path, &manifest)
}

/// Implements the remove recent project operation for Recent projects.
pub fn remove_recent_project(
    app_data_dir: impl AsRef<Path>,
    root_path: impl AsRef<Path>,
) -> Result<Vec<RecentProject>, String> {
    let app_data_dir = app_data_dir.as_ref();
    let root_path = root_path.as_ref().to_string_lossy().to_string();
    let _lock = RECENTS.lock().map_err(|_| "Recent projects are busy.")?;
    let mut projects = stored_projects(app_data_dir)?;
    projects.retain(|project| project.root_path != root_path);
    write_recent_projects(app_data_dir, &projects)?;
    Ok(projects)
}

/// Implements the write recent projects operation for Recent projects.
fn write_recent_projects(
    app_data_dir: impl AsRef<Path>,
    projects: &[RecentProject],
) -> Result<(), String> {
    let app_data_dir = app_data_dir.as_ref();
    fs::create_dir_all(app_data_dir).map_err(|error| error.to_string())?;
    let path = recent_projects_path(app_data_dir.to_path_buf());
    let contents = serde_json::to_string_pretty(projects).map_err(|error| error.to_string())?;
    // A crash while updating recents must leave the previous list readable.
    super::atomic_write::write_atomic(path, format!("{contents}\n").as_bytes())
}

/// Count saved chapter metadata only. Damaged optional statistics leave the last count intact.
fn project_stats_for_root(root: &Path) -> Result<(u32, u32), String> {
    #[derive(serde::Deserialize)]
    struct Count {
        word_count: u64,
    }
    let mut words = 0u32;
    let mut stories = 0u32;
    for entry in fs::read_dir(root.join("stories")).map_err(|e| e.to_string())? {
        let story = entry.map_err(|e| e.to_string())?.path();
        if !story.join("story.json").is_file() {
            continue;
        }
        stories += 1;
        let folder = story.join("manuscript");
        if !folder.is_dir() {
            continue;
        }
        for count in super::json_store::read_metadata_folder(&folder, &|| Ok(()), |path| {
            super::json_store::read_json::<Count>(path).map(Some)
        })? {
            words = words.saturating_add(count.word_count.try_into().unwrap_or(u32::MAX));
        }
    }
    Ok((words, stories))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::project_store::project_lifecycle::{create_project, save_document};

    /// Background refresh touches only the latest project's counts. Choosing a project must
    /// not depend on the health, existence or current word count of a different project.
    #[test]
    fn deferred_counts_are_bound_to_the_selected_project() {
        let home = tempfile::tempdir().unwrap();
        let base = tempfile::tempdir().unwrap();
        let first = create_project(base.path(), "Earlier").unwrap();
        let second = create_project(base.path(), "Latest").unwrap();
        save_document(&first.path, "story-main", "chapter-1", "one two").unwrap();
        remember_project_from_root(home.path(), &first.path).unwrap();
        save_document(&first.path, "story-main", "chapter-1", "one two three").unwrap();
        save_document(&second.path, "story-main", "chapter-1", "four").unwrap();
        let opened = remember_for_open(home.path(), Path::new(&second.path)).unwrap();
        assert_eq!((opened[0].word_count, opened[1].word_count), (0, 2));
        let background = list_recent_projects(home.path()).unwrap();
        assert_eq!((background[0].word_count, background[1].word_count), (1, 2));
        remember_for_open(home.path(), Path::new(&first.path)).unwrap();
        let reopened = list_recent_projects(home.path()).unwrap();
        assert_eq!((reopened[0].word_count, reopened[1].word_count), (3, 1));
        // A late refresh cannot put back a removed shortcut.
        remove_recent_project(home.path(), &first.path).unwrap();
        cache_counts(home.path(), Path::new(&first.path), &first.id.to_string(), 9, 1).unwrap();
        assert_eq!(stored_projects(home.path()).unwrap().len(), 1);
    }
}
