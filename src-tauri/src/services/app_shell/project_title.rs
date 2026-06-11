// Implements backend service logic for Project title. Service modules own business rules so
// command handlers remain small and predictable.
use crate::models::app_shell_project_title_and_breadcrumbs::ProjectTitleBreadcrumbs;

/// Implements the title breadcrumbs operation for Project title.
pub fn title_breadcrumbs(project_path: &str) -> Result<ProjectTitleBreadcrumbs, String> {
    let workspace =
        crate::services::project_store::project_lifecycle::read_workspace(project_path)?;
    let story = workspace
        .stories
        .iter()
        .find(|story| Some(&story.id) == workspace.active_story_id.as_ref())
        .or_else(|| workspace.stories.first());
    let document = workspace
        .documents
        .iter()
        .find(|document| {
            Some(&document.story_id) == workspace.active_story_id.as_ref()
                && Some(&document.id) == workspace.active_document_id.as_ref()
        })
        .or_else(|| workspace.documents.first());

    Ok(ProjectTitleBreadcrumbs {
        app_name: "StoryWriter".to_string(),
        project_name: workspace.project_name,
        story_name: story.map(|story| story.name.clone()).unwrap_or_else(|| "Draft".to_string()),
        document_title: document
            .map(|document| document.title.clone())
            .unwrap_or_else(|| "No document".to_string()),
    })
}
