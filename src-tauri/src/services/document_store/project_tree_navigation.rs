// Implements manuscript and document-store behavior for Project tree navigation. Service
// functions own validation and workspace updates behind thin Tauri commands.
use std::fs;
use std::path::Path;

use crate::models::document_store_project_tree_navigation::{
    ProjectTreeDocumentNode, ProjectTreeNavigationRequest, ProjectTreeNavigationResponse,
    ProjectTreeStoryNode,
};
use crate::services::project_store::project_lifecycle;

/// Implements the project tree navigation operation for Project tree navigation.
pub fn project_tree_navigation(
    request: ProjectTreeNavigationRequest,
) -> Result<ProjectTreeNavigationResponse, String> {
    let project_root = Path::new(&request.project_path);
    let workspace = project_lifecycle::read_workspace(project_root)?;

    let stories = workspace
        .stories
        .iter()
        .map(|story| {
            let documents = workspace
                .documents
                .iter()
                .filter(|document| document.story_id == story.id)
                .map(|document| {
                    let active = workspace.active_story_id.as_deref()
                        == Some(document.story_id.as_str())
                        && workspace.active_document_id.as_deref() == Some(document.id.as_str());
                    ProjectTreeDocumentNode {
                        id: format!("{}:{}", document.story_id, document.id),
                        story_id: document.story_id.clone(),
                        document_id: document.id.clone(),
                        title: document.title.clone(),
                        kind: document.kind.clone(),
                        status: document.status.clone(),
                        word_count: document.word_count,
                        scene_count: document.scene_count,
                        active,
                    }
                })
                .collect::<Vec<_>>();

            ProjectTreeStoryNode {
                id: story.id.clone(),
                title: story.name.clone(),
                kind: story.kind.clone(),
                status: story.status.clone(),
                active: workspace.active_story_id.as_deref() == Some(story.id.as_str()),
                document_count: documents.len(),
                documents,
            }
        })
        .collect::<Vec<_>>();

    Ok(ProjectTreeNavigationResponse {
        document_count: workspace.documents.len(),
        world_entry_count: count_world_entries(project_root),
        stories,
    })
}

/// Implements the count world entries operation for Project tree navigation.
fn count_world_entries(project_root: &Path) -> usize {
    let entries_root = project_root.join("world").join("entries");
    let Ok(entries) = fs::read_dir(entries_root) else {
        return 0;
    };

    entries
        .filter_map(Result::ok)
        .filter(|entry| entry.path().extension().and_then(|value| value.to_str()) == Some("json"))
        .count()
}
