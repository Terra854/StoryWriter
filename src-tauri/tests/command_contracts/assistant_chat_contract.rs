// Locks the Tauri command contract for Assistant Chat and protects the payload shape consumed
// by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::ai_harness_assistant_chat::ask_assistant_chat;
use storytelling_ai_canvas_lib::models::ai_harness_assistant_chat::AssistantChatRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_categories::CreateWorldCategoryRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_entries::CreateWorldEntryRequest;
use storytelling_ai_canvas_lib::services::context::pin_context_entries::set_context_entry_pin;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::world_store::create_world_categories::create_world_category;
use storytelling_ai_canvas_lib::services::world_store::create_world_entries::create_world_entry;

use storytelling_ai_canvas_lib::models::context_pin_context_entries::SetContextEntryPinRequest;

/// Checks that assistant chat command prepares model request with pinned context.
#[test]
fn assistant_chat_command_prepares_model_request_with_pinned_context() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Assistant Contract").expect("create");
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
        "Lyra waits at the gate.",
    )
    .expect("save document");

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        selection_attachment: None,
        creative: None,
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "What should I revise?".to_string(),
        model_profile_id: None,
        sampling_mode: None,
        conversation_turns: Vec::new(),
        model_response: Some(r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"Revise the gate beat.","proposed_actions":[],"metadata":{},"warnings":[],"errors":[]}"#.to_string()),
        model_responses: Vec::new(),
        loaded_document: None,
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    assert_eq!(response.parsed_response.workflow, "assistant_chat");
    assert!(response
        .prepared_request
        .messages
        .iter()
        .any(|message| message.content.contains("Lyra waits at the gate.")));
    assert!(response
        .prepared_request
        .context_candidates
        .iter()
        .any(|candidate| candidate.source == "pinned" && candidate.inclusion == "guaranteed"));
}
