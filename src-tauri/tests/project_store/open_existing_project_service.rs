// Exercises Open Existing Project service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::document_store_create_chapters::CreateChapterRequest;
use storytelling_ai_canvas_lib::models::project_workspace::ProjectOpenDocumentTab;
use storytelling_ai_canvas_lib::models::world_store_create_world_categories::CreateWorldCategoryRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_entries::CreateWorldEntryRequest;
use storytelling_ai_canvas_lib::services::document_store::create_chapters::create_chapter;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::world_store::create_world_categories::create_world_category;
use storytelling_ai_canvas_lib::services::world_store::create_world_entries::create_world_entry;

/// Checks that open project restores saved document state.
#[test]
fn open_project_restores_saved_document_state() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Reopen Me").expect("create project");

    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "The first saved sentence.",
    )
    .expect("save document");

    let opened = project_lifecycle::open_project(&project.path).expect("open project");
    let document = project_lifecycle::read_active_document(&opened.path)
        .expect("read active")
        .expect("active document");

    assert_eq!(opened.name, "Reopen Me");
    assert_eq!(document.content, "The first saved sentence.");
    assert_eq!(document.word_count, 4);
}

/// Checks that open project restores workspace document tabs.
#[test]
fn open_project_restores_workspace_document_tabs() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Tabbed Project").expect("create project");
    let second = create_chapter(CreateChapterRequest {
        project_path: project.path.clone(),
        story_id: None,
        title: "Chapter 2".to_string(),
        kind: "Chapter".to_string(),
        status: "Draft".to_string(),
    })
    .expect("second chapter");
    let active_tab_id = format!("story-main:{}", second.document.id);

    project_lifecycle::save_workspace_open_tabs(
        &project.path,
        vec![
            ProjectOpenDocumentTab {
                id: "story-main:chapter-1".to_string(),
                kind: "manuscript".to_string(),
                story_id: "story-main".to_string(),
                document_id: "chapter-1".to_string(),
                entry_id: None,
            },
            ProjectOpenDocumentTab {
                id: active_tab_id.clone(),
                kind: "manuscript".to_string(),
                story_id: "story-main".to_string(),
                document_id: second.document.id.clone(),
                entry_id: None,
            },
        ],
        Some(active_tab_id.clone()),
    )
    .expect("save tabs");

    let workspace = project_lifecycle::read_workspace(&project.path).expect("workspace");

    assert_eq!(workspace.open_tabs.len(), 2);
    assert_eq!(workspace.active_tab_id.as_deref(), Some(active_tab_id.as_str()));
    assert_eq!(workspace.active_document_id.as_deref(), Some(second.document.id.as_str()));
    assert!(workspace.tabs_initialized);
}

/// Checks that open project restores workspace world entry tabs.
#[test]
fn open_project_restores_workspace_world_entry_tabs() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "World Tabs").expect("create project");
    let category = create_world_category(CreateWorldCategoryRequest {
        project_path: project.path.clone(),
        name: "Location".to_string(),
        plural_name: Some("Locations".to_string()),
        icon_key: "globe".to_string(),
        accent_color: "#8bd5ca".to_string(),
    })
    .expect("category");
    let entry = create_world_entry(CreateWorldEntryRequest {
        project_path: project.path.clone(),
        category_id: category.category.id,
        name: "Home".to_string(),
        status: "draft".to_string(),
        summary: "Primary location.".to_string(),
    })
    .expect("entry")
    .entry;
    let active_tab_id = format!("world-entry:{}", entry.id);

    project_lifecycle::save_workspace_open_tabs(
        &project.path,
        vec![ProjectOpenDocumentTab {
            id: active_tab_id.clone(),
            kind: "world_entry".to_string(),
            story_id: String::new(),
            document_id: String::new(),
            entry_id: Some(entry.id.clone()),
        }],
        Some(active_tab_id.clone()),
    )
    .expect("save world tab");

    let workspace = project_lifecycle::read_workspace(&project.path).expect("workspace");

    assert_eq!(workspace.open_tabs.len(), 1);
    assert_eq!(workspace.open_tabs[0].kind, "world_entry");
    assert_eq!(workspace.open_tabs[0].entry_id.as_deref(), Some(entry.id.as_str()));
    assert_eq!(workspace.active_tab_id.as_deref(), Some(active_tab_id.as_str()));
    assert_eq!(workspace.active_story_id, None);
    assert_eq!(workspace.active_document_id, None);
}

/// Checks that open project reports non revamp error for invalid folder.
#[test]
fn open_project_reports_non_revamp_error_for_invalid_folder() {
    let parent = tempfile::tempdir().expect("temp parent");
    let error = project_lifecycle::open_project(parent.path()).expect_err("invalid project");

    assert_eq!(error, "The selected folder is not a StoryWriter project.");
}
