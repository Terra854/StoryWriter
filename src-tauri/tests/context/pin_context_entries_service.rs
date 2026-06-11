// Exercises Pin Context Entries service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::context_pin_context_entries::{
    ContextEntryCandidate, ListPinnedContextEntriesRequest, SetContextEntryPinRequest,
};
use storytelling_ai_canvas_lib::models::world_store_create_world_categories::CreateWorldCategoryRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_entries::CreateWorldEntryRequest;
use storytelling_ai_canvas_lib::services::context::pin_context_entries::{
    list_pinned_context_entries, set_context_entry_pin,
};
use storytelling_ai_canvas_lib::services::context::pin_context_entries_projection::{
    merge_context_entry_candidates, project_pinned_context_entries,
};
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::world_store::create_world_categories::create_world_category;
use storytelling_ai_canvas_lib::services::world_store::create_world_entries::create_world_entry;

/// Checks that pinning world entries is durable.
#[test]
fn pinning_world_entries_is_durable() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Pinned Service").expect("create");
    let category = create_world_category(CreateWorldCategoryRequest {
        project_path: project.path.clone(),
        name: "Location".to_string(),
        plural_name: Some("Locations".to_string()),
        icon_key: "globe".to_string(),
        accent_color: "#8bd5ca".to_string(),
    })
    .expect("category")
    .category;
    let entry = create_world_entry(CreateWorldEntryRequest {
        project_path: project.path.clone(),
        category_id: category.id,
        name: "Citadel".to_string(),
        status: "canon".to_string(),
        summary: "Broken spires.".to_string(),
    })
    .expect("entry")
    .entry;

    set_context_entry_pin(SetContextEntryPinRequest {
        project_path: project.path.clone(),
        entry_id: entry.id.clone(),
        pinned: true,
    })
    .expect("pin");

    let listed =
        list_pinned_context_entries(ListPinnedContextEntriesRequest { project_path: project.path })
            .expect("list");

    assert_eq!(listed.pinned_entries[0].id, entry.id);
    assert_eq!(listed.context_candidates[0].title, "Citadel");
}

/// Checks that pinned projection preserves automatic candidates.
#[test]
fn pinned_projection_preserves_automatic_candidates() {
    let pinned_entry = storytelling_ai_canvas_lib::models::world_entry::WorldEntry {
        id: "entry_lyra".to_string(),
        project_id: "project-1".to_string(),
        category_id: "cat_character".to_string(),
        name: "Lyra".to_string(),
        aliases: Vec::new(),
        status: "draft".to_string(),
        summary: "Bell listener.".to_string(),
        notes_path: "world/entries/entry_lyra.md".to_string(),
        pinned: true,
    };
    let automatic = ContextEntryCandidate {
        item_type: "world_entry".to_string(),
        id: "entry_vex".to_string(),
        title: "Vex".to_string(),
        content: "Relevant to active scene.".to_string(),
        reason: "Mentioned in active manuscript".to_string(),
        priority: 10,
        source: "automatic".to_string(),
        inclusion: "selected".to_string(),
    };

    let pinned = project_pinned_context_entries(&[pinned_entry]);
    let merged = merge_context_entry_candidates(pinned, vec![automatic]);

    assert_eq!(merged.len(), 2);
    assert_eq!(merged[0].source, "pinned");
    assert_eq!(merged[0].inclusion, "guaranteed");
    assert_eq!(merged[1].source, "automatic");
}
