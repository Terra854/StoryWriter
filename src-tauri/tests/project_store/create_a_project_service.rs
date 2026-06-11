// Exercises Create A Project service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that create project creates active story and editable document.
#[test]
fn create_project_creates_active_story_and_editable_document() {
    let parent = tempfile::tempdir().expect("temp parent");

    let project =
        project_lifecycle::create_project(parent.path(), "Usable Project").expect("create project");
    let workspace = project_lifecycle::read_workspace(&project.path).expect("workspace");
    let active_document = project_lifecycle::read_active_document(&project.path)
        .expect("document")
        .expect("active document");

    assert_eq!(workspace.project_name, "Usable Project");
    assert_eq!(workspace.stories.len(), 1);
    assert_eq!(workspace.documents.len(), 1);
    assert_eq!(workspace.active_story_id.as_deref(), Some("story-main"));
    assert_eq!(workspace.active_document_id.as_deref(), Some("chapter-1"));
    assert_eq!(active_document.title, "Chapter 1");
    assert_eq!(active_document.content, "");
}
