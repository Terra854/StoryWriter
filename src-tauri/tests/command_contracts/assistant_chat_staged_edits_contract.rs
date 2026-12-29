// Locks the Tauri command contract for Assistant Chat Staged Edits and protects the payload
// shape consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::ai_harness_assistant_chat::ask_assistant_chat;
use storytelling_ai_canvas_lib::models::ai_harness_assistant_chat::{
    AssistantChatRequest, AssistantLoadedDocument,
};
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that assistant chat command returns staged edit payload.
#[test]
fn assistant_chat_command_returns_staged_edit_payload() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Assistant Edit Contract")
        .expect("create");
    let content = "Mara crossed the glass bridge.";

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        selection_attachment: None,
        creative: None,
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Rewrite the sentence.".to_string(),
        model_profile_id: None,
        sampling_mode: None,
        conversation_turns: Vec::new(),
        model_response: Some(r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"I staged a revision.","proposed_actions":[{"action_type":"stage_manuscript_text","original_text":"Mara crossed the glass bridge.","replacement_text":"Mara stepped onto the glass bridge.","review_mode":"replace"}],"metadata":{},"warnings":[],"errors":[]}"#.to_string()),
        model_responses: Vec::new(),
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Chapter 1".to_string(),
            content: content.to_string(),
            word_count: 5,
            scene_count: 0,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let staged = response.staged_edit.expect("staged edit");
    assert_eq!(response.parsed_response.workflow, "assistant_chat");
    assert_eq!(staged.original_text, "Mara crossed the glass bridge.");
    assert_eq!(staged.replacement_text, "Mara stepped onto the glass bridge.");
    assert_eq!(staged.hunks.len(), 1);
}
