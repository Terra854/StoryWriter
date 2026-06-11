// Locks the Tauri command contract for Pin Context Entries and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::context_pin_context_entries::{
    list_pinned_context_entries, set_context_entry_pin,
};
use storytelling_ai_canvas_lib::models::context_pin_context_entries::{
    ListPinnedContextEntriesRequest, SetContextEntryPinRequest,
};
use storytelling_ai_canvas_lib::models::world_store_create_world_categories::CreateWorldCategoryRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_entries::CreateWorldEntryRequest;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::world_store::create_world_categories::create_world_category;
use storytelling_ai_canvas_lib::services::world_store::create_world_entries::create_world_entry;

/// Checks that pin context commands persist guaranteed candidates.
#[test]
fn pin_context_commands_persist_guaranteed_candidates() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Pinned Contract").expect("create");
    let category = create_world_category(CreateWorldCategoryRequest {
        project_path: project.path.clone(),
        name: "Character".to_string(),
        plural_name: Some("Characters".to_string()),
        icon_key: "user".to_string(),
        accent_color: "#d8a76f".to_string(),
    })
    .expect("category")
    .category;
    let entry = create_world_entry(CreateWorldEntryRequest {
        project_path: project.path.clone(),
        category_id: category.id,
        name: "Lyra".to_string(),
        status: "draft".to_string(),
        summary: "Bell listener.".to_string(),
    })
    .expect("entry")
    .entry;

    let pinned = set_context_entry_pin(SetContextEntryPinRequest {
        project_path: project.path.clone(),
        entry_id: entry.id.clone(),
        pinned: true,
    })
    .expect("pin");

    assert!(pinned.entry.pinned);
    assert_eq!(pinned.pinned_entries.len(), 1);
    assert_eq!(pinned.context_candidates[0].source, "pinned");
    assert_eq!(pinned.context_candidates[0].inclusion, "guaranteed");
    assert!(pinned.workspace.world_entries.iter().any(|world_entry| world_entry.pinned));

    let listed = list_pinned_context_entries(ListPinnedContextEntriesRequest {
        project_path: project.path.clone(),
    })
    .expect("list pinned");
    assert_eq!(listed.pinned_entries[0].id, entry.id);

    let unpinned = set_context_entry_pin(SetContextEntryPinRequest {
        project_path: project.path,
        entry_id: entry.id,
        pinned: false,
    })
    .expect("unpin");
    assert!(unpinned.pinned_entries.is_empty());
}
