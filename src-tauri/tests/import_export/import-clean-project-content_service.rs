// Exercises Import Clean Project Content service behavior below the Tauri command layer.
use std::fs;

use storytelling_ai_canvas_lib::models::import_export::ImportCleanProjectContentRequest;
use storytelling_ai_canvas_lib::models::world_store_edit_world_entries::ReadWorldEntryRequest;
use storytelling_ai_canvas_lib::services::import_export::project_content::import_clean_project_content;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::world_store::edit_world_entries::read_world_entry;

/// Checks that service imports clean markdown as manuscript chapters.
#[test]
fn service_imports_clean_markdown_as_manuscript_chapters() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Import Project").expect("create");
    let source_dir = tempfile::tempdir().expect("source");
    let source_path = source_dir.path().join("glass-bridge.md");
    fs::write(&source_path, "# Glass Bridge\n\nMara crossed the glass bridge before dawn.")
        .expect("write source");

    let result = import_clean_project_content(ImportCleanProjectContentRequest {
        project_path: project.path.clone(),
        source_paths: vec![source_path.to_string_lossy().to_string()],
        import_as: "manuscript".to_string(),
        target_story_id: Some("story-main".to_string()),
        world_category_id: None,
    })
    .expect("import");

    assert_eq!(result.imported_items.len(), 1);
    let imported = &result.imported_items[0];
    assert_eq!(imported.kind, "manuscript");
    assert_eq!(imported.title, "Glass Bridge");
    let document = project_lifecycle::read_document(&project.path, "story-main", &imported.item_id)
        .expect("read imported document");
    assert_eq!(document.title, "Glass Bridge");
    assert_eq!(document.content.trim(), "Mara crossed the glass bridge before dawn.");
}

/// Checks that service imports clean markdown as world entries.
#[test]
fn service_imports_clean_markdown_as_world_entries() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "World Import").expect("create");
    let source_dir = tempfile::tempdir().expect("source");
    let source_path = source_dir.path().join("archive.md");
    fs::write(&source_path, "# Archive Under Glass\n\nA hidden archive below the theatre.")
        .expect("write source");

    let result = import_clean_project_content(ImportCleanProjectContentRequest {
        project_path: project.path.clone(),
        source_paths: vec![source_path.to_string_lossy().to_string()],
        import_as: "world_entry".to_string(),
        target_story_id: None,
        world_category_id: None,
    })
    .expect("import");

    assert_eq!(result.imported_items.len(), 1);
    assert_eq!(result.workspace.world_categories.len(), 1);
    let imported = &result.imported_items[0];
    assert_eq!(imported.kind, "world_entry");
    let details = read_world_entry(ReadWorldEntryRequest {
        project_path: project.path,
        entry_id: imported.item_id.clone(),
    })
    .expect("read entry");
    assert_eq!(details.entry.name, "Archive Under Glass");
    assert_eq!(details.notes.trim(), "A hidden archive below the theatre.");
}

/// Checks that service reports skipped import files without touching workspace.
#[test]
fn service_reports_skipped_import_files_without_touching_workspace() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Skipped Import").expect("create");

    let result = import_clean_project_content(ImportCleanProjectContentRequest {
        project_path: project.path,
        source_paths: vec!["/definitely/missing/file.md".to_string()],
        import_as: "manuscript".to_string(),
        target_story_id: None,
        world_category_id: None,
    })
    .expect("import");

    assert!(result.imported_items.is_empty());
    assert_eq!(result.batch.status, "skipped");
    assert_eq!(result.skipped.len(), 1);
}
