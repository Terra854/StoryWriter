// Exercises Export Project Content service behavior below the Tauri command layer.
use std::fs;

use storytelling_ai_canvas_lib::models::import_export::ExportProjectContentRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_categories::CreateWorldCategoryRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_entries::CreateWorldEntryRequest;
use storytelling_ai_canvas_lib::models::world_store_edit_world_entries::UpdateWorldEntryRequest;
use storytelling_ai_canvas_lib::services::import_export::project_content::export_project_content;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::world_store::create_world_categories::create_world_category;
use storytelling_ai_canvas_lib::services::world_store::create_world_entries::create_world_entry;
use storytelling_ai_canvas_lib::services::world_store::edit_world_entries::update_world_entry;

/// Checks that service exports manuscripts and world entries to clean markdown.
#[test]
fn service_exports_manuscripts_and_world_entries_to_clean_markdown() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Export Project").expect("create");
    project_lifecycle::save_document_with_title_without_revision(
        &project.path,
        "story-main",
        "chapter-1",
        "The bridge bell rang twice.",
        Some("Bridge Memory"),
    )
    .expect("save manuscript");
    let category = create_world_category(CreateWorldCategoryRequest {
        project_path: project.path.clone(),
        name: "Location".to_string(),
        plural_name: Some("Locations".to_string()),
        icon_key: "globe".to_string(),
        accent_color: "#7aa9d6".to_string(),
    })
    .expect("category")
    .category;
    let entry = create_world_entry(CreateWorldEntryRequest {
        project_path: project.path.clone(),
        category_id: category.id.clone(),
        name: "Bell Theatre".to_string(),
        status: "canon".to_string(),
        summary: "A daylight theatre.".to_string(),
    })
    .expect("entry")
    .entry;
    update_world_entry(UpdateWorldEntryRequest {
        project_path: project.path.clone(),
        entry_id: entry.id.clone(),
        category_id: category.id,
        name: entry.name.clone(),
        aliases: Vec::new(),
        status: "canon".to_string(),
        summary: "A daylight theatre.".to_string(),
        notes: "Only certified dancers perform under the glass roof.".to_string(),
        facts: Vec::new(),
    })
    .expect("save entry");

    let output = tempfile::tempdir().expect("export output");
    let result = export_project_content(ExportProjectContentRequest {
        project_path: project.path,
        target_path: output.path().to_string_lossy().to_string(),
        include_manuscripts: true,
        include_world_entries: true,
        story_ids: Vec::new(),
        document_ids: Vec::new(),
        world_entry_ids: Vec::new(),
    })
    .expect("export");

    assert_eq!(result.exported_files.len(), 2);
    assert!(result.skipped.is_empty());
    assert!(output.path().join("manifest.json").exists());
    let manuscript =
        fs::read_to_string(output.path().join("manuscripts/Export-Project/Bridge-Memory.md"))
            .expect("manuscript export");
    assert!(manuscript.contains("# Bridge Memory"));
    assert!(manuscript.contains("The bridge bell rang twice."));
    let world = fs::read_to_string(output.path().join("world/Location/Bell-Theatre.md"))
        .expect("world export");
    assert!(world.contains("# Bell Theatre"));
    assert!(world.contains("Only certified dancers perform"));
}

/// Checks that service reports requested export items that do not exist.
#[test]
fn service_reports_requested_export_items_that_do_not_exist() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Missing Export").expect("create");
    let output = tempfile::tempdir().expect("export output");

    let result = export_project_content(ExportProjectContentRequest {
        project_path: project.path,
        target_path: output.path().to_string_lossy().to_string(),
        include_manuscripts: true,
        include_world_entries: false,
        story_ids: Vec::new(),
        document_ids: vec!["missing-chapter".to_string()],
        world_entry_ids: Vec::new(),
    })
    .expect("export");

    assert!(result.skipped.iter().any(|notice| {
        notice.item_id.as_deref() == Some("missing-chapter") && notice.reason.contains("manuscript")
    }));
}
