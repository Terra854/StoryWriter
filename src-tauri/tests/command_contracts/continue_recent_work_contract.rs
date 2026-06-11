// Locks the Tauri command contract for Continue Recent Work and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::project::{
    get_workspace_summary, read_active_document, save_project_document,
};
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that workspace commands continue the active document.
#[test]
fn workspace_commands_continue_the_active_document() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Continue Command").expect("create");

    save_project_document(
        project.path.clone(),
        "story-main".to_string(),
        "chapter-1".to_string(),
        "Continue command content.".to_string(),
    )
    .expect("save");

    let workspace = get_workspace_summary(project.path.clone()).expect("workspace");
    let active = read_active_document(project.path).expect("read active").expect("active");

    assert_eq!(workspace.active_document_id.as_deref(), Some("chapter-1"));
    assert_eq!(active.content, "Continue command content.");
}
