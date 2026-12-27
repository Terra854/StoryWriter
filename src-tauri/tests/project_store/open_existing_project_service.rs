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

/// A broken tab list must never lock authors out or lose the original bytes on the next save.
#[test]
fn safe_open_preserves_damaged_session_before_repair() {
    let parent = tempfile::tempdir().unwrap();
    let project = project_lifecycle::create_project(parent.path(), "Damaged session").unwrap();
    let root = std::path::Path::new(&project.path);
    let path = root.join("workspace-state.json");
    let damaged = b"{\"open_tabs\": [ broken";
    std::fs::write(&path, damaged).unwrap();
    let workspace = project_lifecycle::read_workspace(root).expect("open healthy writing");
    assert!(!workspace.documents.is_empty());
    assert_eq!(std::fs::read(&path).unwrap(), damaged);
    project_lifecycle::save_workspace_open_tabs(root, vec![], None).unwrap();
    assert!(std::fs::read_dir(root).unwrap().flatten().any(|entry| {
        entry.file_name().to_string_lossy().starts_with("workspace-state.damaged-")
            && std::fs::read(entry.path()).unwrap() == damaged
    }));
    assert!(project_lifecycle::read_workspace_state(root).unwrap().tabs_initialized);
}

/// The same session projection should not touch either file, even after another service formats it.
#[test]
fn unchanged_session_does_not_rewrite_workspace_or_manifest() {
    let parent = tempfile::tempdir().unwrap();
    let project = project_lifecycle::create_project(parent.path(), "No rewrites").unwrap();
    let root = std::path::Path::new(&project.path);
    project_lifecycle::save_workspace_open_tabs(root, vec![], None).unwrap();
    let files = ["workspace-state.json", "storywriter.project.json"].map(|name| root.join(name));
    let expected = files.each_ref().map(|path| {
        let mut bytes = std::fs::read(path).unwrap();
        bytes.extend_from_slice(b"  \n");
        std::fs::write(path, &bytes).unwrap();
        bytes
    });
    project_lifecycle::save_workspace_open_tabs(root, vec![], None).unwrap();
    assert_eq!(files.map(|path| std::fs::read(path).unwrap()), expected);
}

/// Keep unavailable chapter and world-entry references, including their original order, for retry.
#[test]
fn unavailable_tabs_survive_session_updates() {
    let parent = tempfile::tempdir().unwrap();
    let project = project_lifecycle::create_project(parent.path(), "Temporarily offline").unwrap();
    let root = std::path::Path::new(&project.path);
    let state = serde_json::json!({
        "tabs_initialized": true,
        "open_tabs": [
            {"kind": "world_entry", "entry_id": "locked"},
            {"kind": "manuscript", "story_id": "story-main", "document_id": "unavailable"},
            {"kind": "manuscript", "story_id": "story-main", "document_id": "chapter-1"}
        ],
        "active_tab_id": "world-entry:locked"
    });
    std::fs::write(root.join("workspace-state.json"), state.to_string()).unwrap();
    let original = project_lifecycle::read_workspace(root).unwrap();
    assert_eq!(original.open_tabs.len(), 3);
    assert_eq!(original.active_tab_id.as_deref(), Some("world-entry:locked"));
    let changed = project_lifecycle::save_workspace_open_tabs(
        root,
        original.open_tabs.clone(),
        Some("story-main:chapter-1".into()),
    )
    .unwrap();
    assert_eq!(changed.open_tabs, original.open_tabs);
    assert_eq!(changed.active_tab_id.as_deref(), Some("story-main:chapter-1"));
}

/// Session receipts acknowledge only committed identities. Unknown new owners fail before writing.
#[test]
fn tab_receipt_keeps_invalid_changes_off_disk() {
    let parent = tempfile::tempdir().unwrap();
    let project = project_lifecycle::create_project(parent.path(), "Tab receipt").unwrap();
    let root = std::path::Path::new(&project.path);
    let mut tab = ProjectOpenDocumentTab {
        id: "story-main:chapter-1".into(),
        kind: "manuscript".into(),
        story_id: "story-main".into(),
        document_id: "chapter-1".into(),
        entry_id: None,
    };
    let receipt =
        project_lifecycle::persist_open_tabs(root, vec![tab.clone()], Some(tab.id.clone()))
            .unwrap();
    assert_eq!(receipt, Some(tab.id.clone()));
    let before = std::fs::read(root.join("workspace-state.json")).unwrap();
    tab.document_id = "missing".into();
    assert!(project_lifecycle::persist_open_tabs(root, vec![tab], None).is_err());
    assert_eq!(before, std::fs::read(root.join("workspace-state.json")).unwrap());
}
