// Locks the Tauri command contract for Inline Entity Links and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::context_inline_entity_links::{
    create_entity_link, list_entity_links,
};
use storytelling_ai_canvas_lib::models::context_inline_entity_links::LinkReviewOwner;
use storytelling_ai_canvas_lib::models::context_inline_entity_links::{
    CreateEntityLinkRequest, ListEntityLinksRequest,
};
use storytelling_ai_canvas_lib::models::world_store_create_world_categories::CreateWorldCategoryRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_entries::CreateWorldEntryRequest;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::world_store::create_world_categories::create_world_category;
use storytelling_ai_canvas_lib::services::world_store::create_world_entries::create_world_entry;

/// Checks that inline entity link commands persist document links.
#[test]
fn inline_entity_link_commands_persist_document_links() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Link Contract").expect("create");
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
        status: "draft".to_string(),
        summary: String::new(),
    })
    .expect("entry")
    .entry;
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "The Citadel waited.",
    )
    .expect("save doc");

    let workspace = project_lifecycle::read_workspace(std::path::Path::new(&project.path)).unwrap();
    let owner = LinkReviewOwner {
        project_id: workspace.project_id,
        resolved_root: workspace.resolved_root,
    };
    let request = CreateEntityLinkRequest {
        project_path: project.path.clone(),
        story_id: "story-main".to_string(),
        document_id: "chapter-1".to_string(),
        entry_id: entry.id,
        range_start: 4,
        range_end: 11,
        text: None,
    };
    create_entity_link(request, owner).expect("create link");

    let listed = list_entity_links(ListEntityLinksRequest {
        project_path: project.path,
        story_id: "story-main".to_string(),
        document_id: "chapter-1".to_string(),
    })
    .expect("list links");

    assert_eq!(listed.links.len(), 1);
    assert_eq!(listed.links[0].text, "Citadel");
}
