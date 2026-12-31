// Exposes Project operations as Tauri commands. Command functions deserialize renderer
// payloads, delegate to services, and return frontend-safe errors.
use crate::models::project::{Project, RecentProject};
use crate::models::project_store_create_a_project::{CreateProjectRequest, CreateProjectResponse};
use crate::models::project_store_open_existing_project::{
    OpenExistingProjectRequest, OpenExistingProjectResponse,
};
use crate::models::project_workspace::{
    ProjectDocumentContent, ProjectOpenDocumentTab, ProjectWorkspace,
};
use crate::services::project_store::recent_projects::{
    default_app_data_dir, list_recent_projects as list_recent_projects_from_store,
    remember_project_from_root, remove_recent_project as remove_recent_project_from_store,
};
use std::fs;
use std::path::Path;

/// Handles the create project Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn create_project(name: String, path: String) -> Result<Project, String> {
    let project = crate::services::project_store::project_lifecycle::create_project(path, &name)?;
    // A successful project creation must stay usable even if Home cannot load its history.
    if let Ok(base) = default_app_data_dir() {
        let _ = remember_project_from_root(base, &project.path);
    }
    Ok(project)
}

/// Handles the create project from home Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn create_project_from_home(
    request: CreateProjectRequest,
) -> Result<CreateProjectResponse, String> {
    let project = create_project(request.name, request.parent_path)?;
    Ok(CreateProjectResponse { project })
}

/// Handles the load all lore Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn load_all_lore(path: String) -> Result<Vec<String>, String> {
    let world_dir = Path::new(&path).join("world");
    if !world_dir.exists() {
        return Ok(vec![]);
    }

    let mut lore_contents = Vec::new();
    for entry in fs::read_dir(world_dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        if entry.path().extension().and_then(|s| s.to_str()) == Some("md") {
            let content = fs::read_to_string(entry.path()).map_err(|e| e.to_string())?;
            lore_contents.push(content);
        }
    }
    Ok(lore_contents)
}

/// Opening can include journal recovery or a slow external drive. Keep desktop input responsive.
#[tauri::command(rename = "open_project")]
pub async fn dispatch_open_project(path: String) -> Result<Project, String> {
    project_io(move || open_project(path)).await
}

/// Home checks availability in the background, independently of the selected project.
#[tauri::command(rename = "list_recent_projects")]
pub async fn dispatch_recent_projects() -> Result<Vec<RecentProject>, String> {
    project_io(list_recent_projects).await
}

/// Handles the open project Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn open_project(path: String) -> Result<Project, String> {
    let project = crate::services::project_store::project_lifecycle::open_project(&path)?;
    if let Ok(base) = default_app_data_dir() {
        let _ = crate::services::project_store::recent_projects::remember_for_open(
            &base,
            Path::new(&path),
        );
    }
    Ok(project)
}

/// Handles the open existing project Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn open_existing_project(
    request: OpenExistingProjectRequest,
) -> Result<OpenExistingProjectResponse, String> {
    let project = open_project(request.root_path.clone())?;
    let workspace =
        crate::services::project_store::project_lifecycle::read_workspace(request.root_path)?;
    Ok(OpenExistingProjectResponse { project, workspace })
}

/// Dispatch filesystem work away from the desktop event loop, including guarded writes.
pub(crate) async fn project_io<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|_| "The project operation was interrupted.".to_string())?
}

/// Fetch the workspace without blocking the desktop. The synchronous API remains available to tools.
#[tauri::command(rename = "get_workspace_summary")]
pub async fn workspace_summary_async(path: String) -> Result<ProjectWorkspace, String> {
    project_io(move || get_workspace_summary(path)).await
}

/// Handles the get workspace summary Tauri command by validating inputs and delegating to
/// backend services.
pub fn get_workspace_summary(path: String) -> Result<ProjectWorkspace, String> {
    crate::services::project_store::project_lifecycle::read_workspace(path)
}

/// Handles the read active document Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command(rename = "read_active_document")]
pub async fn dispatch_active_document(
    path: String,
) -> Result<Option<ProjectDocumentContent>, String> {
    project_io(move || read_active_document(path)).await
}

/// Preserve the direct command contract for non-webview callers.
pub fn read_active_document(path: String) -> Result<Option<ProjectDocumentContent>, String> {
    crate::services::project_store::project_lifecycle::read_active_document(path)
}

/// Handles the read project document Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub async fn read_project_document(
    path: String,
    story_id: String,
    document_id: String,
) -> Result<ProjectDocumentContent, String> {
    crate::cmd::project::project_io(move || {
        crate::services::project_store::project_lifecycle::read_document(
            path,
            &story_id,
            &document_id,
        )
    })
    .await
}

/// Handles the focus project document Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub async fn focus_project_document(
    path: String,
    story_id: String,
    document_id: String,
) -> Result<ProjectDocumentContent, String> {
    crate::cmd::project::project_io(move || {
        crate::services::project_store::project_lifecycle::focus_document(
            path,
            &story_id,
            &document_id,
        )
    })
    .await
}

/// Handles the save workspace open tabs Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub async fn save_workspace_open_tabs(
    path: String,
    open_tabs: Vec<ProjectOpenDocumentTab>,
    active_tab_id: Option<String>,
) -> Result<Option<String>, String> {
    crate::cmd::project::project_io(move || {
        crate::services::project_store::project_lifecycle::persist_open_tabs(
            path,
            open_tabs,
            active_tab_id,
        )
    })
    .await
}

/// Every exposed save path must present the exact version that was reviewed in the editor.
pub(crate) fn reviewed_write_version(expected: Option<&str>) -> Result<&str, String> {
    expected.filter(|value| !value.trim().is_empty()).ok_or_else(|| {
        "save_conflict: Refresh the document and review its current version before writing.".into()
    })
}

/// In-process compatibility only. Desktop writes must also bind the reviewed project and root.
pub fn save_project_document_checked(
    path: String,
    story_id: String,
    document_id: String,
    content: String,
    expected_disk_version: Option<String>,
) -> Result<ProjectDocumentContent, String> {
    let expected = reviewed_write_version(expected_disk_version.as_deref())?;
    crate::services::project_store::project_lifecycle::save_versioned_document(
        path,
        &story_id,
        &document_id,
        &content,
        None,
        "manual",
        "Saved manuscript document",
        Some(expected),
    )
}

/// Compatibility helper for in-process callers only. It is deliberately not registered with Tauri.
pub fn save_project_document(
    path: String,
    story_id: String,
    document_id: String,
    content: String,
) -> Result<ProjectDocumentContent, String> {
    crate::services::project_store::project_lifecycle::save_document(
        path,
        &story_id,
        &document_id,
        &content,
    )
}

/// Handles the list recent projects Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn list_recent_projects() -> Result<Vec<RecentProject>, String> {
    list_recent_projects_from_store(default_app_data_dir()?)
}

/// Handles the remove recent project Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn remove_recent_project(path: String) -> Result<Vec<RecentProject>, String> {
    remove_recent_project_from_store(default_app_data_dir()?, path)
}
