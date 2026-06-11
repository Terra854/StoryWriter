// Exercises Inline Entity Links service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::context_inline_entity_links::{
    CreateEntityLinkRequest, ListEntityLinksRequest, RemoveEntityLinkRequest,
};
use storytelling_ai_canvas_lib::models::world_store_create_world_categories::CreateWorldCategoryRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_entries::CreateWorldEntryRequest;
use storytelling_ai_canvas_lib::services::context::inline_entity_links::{
    create_entity_link, list_entity_links, remove_entity_link,
};
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::world_store::create_world_categories::create_world_category;
use storytelling_ai_canvas_lib::services::world_store::create_world_entries::create_world_entry;

/// Checks that stores and removes entity links in document metadata.
#[test]
fn stores_and_removes_entity_links_in_document_metadata() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Linked Manuscript").expect("create");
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
        summary: String::new(),
    })
    .expect("entry")
    .entry;
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "Lyra opened the gate.",
    )
    .expect("save doc");

    let linked = create_entity_link(CreateEntityLinkRequest {
        project_path: project.path.clone(),
        story_id: "story-main".to_string(),
        document_id: "chapter-1".to_string(),
        entry_id: entry.id,
        range_start: 0,
        range_end: 4,
        text: None,
    })
    .expect("create link");

    assert_eq!(linked.links.len(), 1);
    assert_eq!(linked.links[0].text, "Lyra");
    assert_eq!(linked.workspace.documents[0].entity_links.len(), 1);

    let listed = list_entity_links(ListEntityLinksRequest {
        project_path: project.path.clone(),
        story_id: "story-main".to_string(),
        document_id: "chapter-1".to_string(),
    })
    .expect("list links");
    assert_eq!(listed.links.len(), 1);

    let removed = remove_entity_link(RemoveEntityLinkRequest {
        project_path: project.path,
        story_id: "story-main".to_string(),
        document_id: "chapter-1".to_string(),
        link_id: listed.links[0].id.clone(),
    })
    .expect("remove link");
    assert!(removed.links.is_empty());
}
