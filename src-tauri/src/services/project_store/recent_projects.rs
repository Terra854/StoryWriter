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

/// Implements the list recent projects operation for Recent projects.
pub fn list_recent_projects(app_data_dir: impl AsRef<Path>) -> Result<Vec<RecentProject>, String> {
    let path = recent_projects_path(app_data_dir.as_ref().to_path_buf());
    if !path.exists() {
        return Ok(Vec::new());
    }

    let contents = fs::read_to_string(&path).map_err(|error| error.to_string())?;
    let mut projects: Vec<RecentProject> = serde_json::from_str(&contents).unwrap_or_default();
    let mut refreshed = false;
    for project in &mut projects {
        let project_root = Path::new(&project.root_path);
        let missing = !project_root.join("storywriter.project.json").exists();
        if project.missing != missing {
            project.missing = missing;
            refreshed = true;
        }
        if !missing {
            if let Ok(manifest) = read_manifest(project_root) {
                let (word_count, story_count) = project_stats_for_root(project_root, &manifest);
                if project.name != recent_display_name(&manifest) {
                    project.name = recent_display_name(&manifest);
                    refreshed = true;
                }
                if project.project_id != manifest.id {
                    project.project_id = manifest.id.clone();
                    refreshed = true;
                }
                if project.last_active_story_id != manifest.active_story_id {
                    project.last_active_story_id = manifest.active_story_id.clone();
                    refreshed = true;
                }
                if project.last_active_document_id != manifest.active_document_id {
                    project.last_active_document_id = manifest.active_document_id.clone();
                    refreshed = true;
                }
                if project.word_count != word_count {
                    project.word_count = word_count;
                    refreshed = true;
                }
                if project.story_count != story_count {
                    project.story_count = story_count;
                    refreshed = true;
                }
            }
        }
    }
    projects.sort_by(|left, right| right.last_opened_at.cmp(&left.last_opened_at));
    if refreshed {
        write_recent_projects(app_data_dir, &projects)?;
    }
    Ok(projects)
}

/// Implements the remember project operation for Recent projects.
pub fn remember_project(
    app_data_dir: impl AsRef<Path>,
    root_path: impl AsRef<Path>,
    manifest: &ProjectManifest,
) -> Result<Vec<RecentProject>, String> {
    let app_data_dir = app_data_dir.as_ref();
    fs::create_dir_all(app_data_dir).map_err(|error| error.to_string())?;

    // Opening a generated fixture must never promote it into an author's recent projects.
    if manifest.is_test_artifact {
        return remove_recent_project(app_data_dir, root_path);
    }
    let root_path_ref = root_path.as_ref();
    let (word_count, story_count) = project_stats_for_root(root_path_ref, manifest);
    let root_path = root_path_ref.to_string_lossy().to_string();
    let mut projects = list_recent_projects(app_data_dir)?;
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
    let mut projects = list_recent_projects(app_data_dir)?;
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

/// Implements the project stats for root operation for Recent projects.
fn project_stats_for_root(root: &Path, manifest: &ProjectManifest) -> (u32, u32) {
    match super::project_lifecycle::read_workspace(root) {
        Ok(workspace) => {
            let word_count =
                workspace.documents.iter().map(|document| document.word_count as u32).sum();
            let story_count = workspace.stories.len() as u32;
            (word_count, story_count)
        }
        Err(_) => (0, u32::from(manifest.active_story_id.is_some())),
    }
}
