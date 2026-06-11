// Exercises Continue Recent Work service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::project_store::recent_projects;

/// Checks that recent project points to active saved document.
#[test]
fn recent_project_points_to_active_saved_document() {
    let parent = tempfile::tempdir().expect("temp parent");
    let app_data = tempfile::tempdir().expect("temp app data");
    let project =
        project_lifecycle::create_project(parent.path(), "Continue Me").expect("create project");

    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "Continue from this exact line.",
    )
    .expect("save document");
    recent_projects::remember_project_from_root(app_data.path(), &project.path).expect("remember");

    let recents = recent_projects::list_recent_projects(app_data.path()).expect("recents");
    let document = project_lifecycle::read_active_document(&recents[0].root_path)
        .expect("document")
        .expect("active document");

    assert_eq!(recents[0].name, "Continue Me");
    assert_eq!(recents[0].last_active_story_id.as_deref(), Some("story-main"));
    assert_eq!(recents[0].last_active_document_id.as_deref(), Some("chapter-1"));
    assert_eq!(document.content, "Continue from this exact line.");
}
