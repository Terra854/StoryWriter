// Locks the Tauri command contract for Context Assembly From Worldbuilding and protects the
// payload shape consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::ai_harness_context_assembly::assemble_context_from_worldbuilding;
use storytelling_ai_canvas_lib::models::ai_harness_context_assembly::ContextAssemblyRequest;
use storytelling_ai_canvas_lib::models::context_pin_context_entries::SetContextEntryPinRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_categories::CreateWorldCategoryRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_entries::CreateWorldEntryRequest;
use storytelling_ai_canvas_lib::services::context::pin_context_entries::set_context_entry_pin;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::world_store::create_world_categories::create_world_category;
use storytelling_ai_canvas_lib::services::world_store::create_world_entries::create_world_entry;

/// Checks that context assembly command returns traceable included context.
#[test]
fn context_assembly_command_returns_traceable_included_context() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Context Contract")
        .expect("create project");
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
        summary: "Pinned bell listener.".to_string(),
    })
    .expect("entry")
    .entry;
    set_context_entry_pin(SetContextEntryPinRequest {
        project_path: project.path.clone(),
        entry_id: entry.id,
        pinned: true,
    })
    .expect("pin");
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "Lyra hears the bell.",
    )
    .expect("save active");

    let response = assemble_context_from_worldbuilding(ContextAssemblyRequest {
        project_path: project.path,
        workflow: Some("assistant_chat".to_string()),
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: Some("What context applies?".to_string()),
        loaded_document: None,
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
        context_limit: Some(32_768),
    })
    .expect("command response");

    assert_eq!(response.active_document.document_id, "chapter-1");
    assert_eq!(response.context_plan.workflow, "assistant_chat");
    assert_eq!(response.context_plan.included[0].title, "Lyra");
    assert_eq!(response.context_candidates[0].source, "pinned");
    assert_eq!(response.context_candidates[0].inclusion, "guaranteed");
}
