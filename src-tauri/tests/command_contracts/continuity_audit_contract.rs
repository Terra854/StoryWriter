// Locks the Tauri command contract for Continuity Audit and protects the payload shape consumed
// by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::continuity_audit::run_continuity_audit;
use storytelling_ai_canvas_lib::models::context_pin_context_entries::SetContextEntryPinRequest;
use storytelling_ai_canvas_lib::models::continuity_audit::ContinuityAuditRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_categories::CreateWorldCategoryRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_entries::CreateWorldEntryRequest;
use storytelling_ai_canvas_lib::services::context::pin_context_entries::set_context_entry_pin;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::world_store::create_world_categories::create_world_category;
use storytelling_ai_canvas_lib::services::world_store::create_world_entries::create_world_entry;

/// Checks that continuity audit command returns traceable issues and context.
#[test]
fn continuity_audit_command_returns_traceable_issues_and_context() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Continuity Contract")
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
        status: "canon".to_string(),
        summary: "Lyra never leaves the Citadel.".to_string(),
    })
    .expect("entry")
    .entry;
    set_context_entry_pin(SetContextEntryPinRequest {
        project_path: project.path.clone(),
        entry_id: entry.id.clone(),
        pinned: true,
    })
    .expect("pin");
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "Lyra leaves the Citadel before dawn.",
    )
    .expect("save document");

    let model_response = format!(
        r#"{{"workflow":"continuity_audit","status":"success","user_visible_text":"Found two contradictions.","proposed_actions":[{{"action_type":"create_continuity_issue","severity":"High","message":"Lyra leaves the Citadel despite the pinned entry saying she never leaves.","related_entry_ids":["{}"],"suggested_action":"Clarify whether this is an exception.","suggested_edit":{{"original_text":"Lyra leaves the Citadel before dawn.","replacement_text":"Lyra remains inside the Citadel before dawn.","review_mode":"replace"}}}},{{"action_type":"create_continuity_issue","severity":"Warning","message":"The chapter premise may need rebuilding because the departure drives the scene.","related_entry_ids":["{}"],"suggested_action":"Delete or rebuild the chapter if Lyra leaving is not an intentional canon change."}}],"metadata":{{}},"warnings":[],"errors":[]}}"#,
        entry.id, entry.id
    );

    let response = tauri::async_runtime::block_on(run_continuity_audit(ContinuityAuditRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        model_response: Some(model_response),
        model_responses: Vec::new(),
        loaded_document: None,
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
        max_passes: None,
    }))
    .expect("command response");

    assert_eq!(response.prepared_request.workflow, "continuity_audit");
    assert_eq!(response.prepared_request.active_document.document_id, "chapter-1");
    assert_eq!(response.prepared_request.worldbuilding_catalog[0].title, "Lyra");
    assert_eq!(response.prepared_request.context_candidates[0].source, "pinned");
    assert_eq!(response.issues.len(), 2);
    assert_eq!(response.issues[0].severity, "High");
    assert_eq!(response.issues[0].related_entry_ids, vec![entry.id]);
    assert_eq!(
        response.issues[0].suggested_action.as_deref(),
        Some("Clarify whether this is an exception.")
    );
    let suggested_edit = response.issues[0].suggested_edit.as_ref().expect("suggested edit");
    assert_eq!(suggested_edit.original_text, "Lyra leaves the Citadel before dawn.");
    assert_eq!(suggested_edit.replacement_text, "Lyra remains inside the Citadel before dawn.");
    assert!(response.issues[1]
        .suggested_action
        .as_deref()
        .expect("broad suggestion")
        .contains("Delete or rebuild the chapter"));
}
