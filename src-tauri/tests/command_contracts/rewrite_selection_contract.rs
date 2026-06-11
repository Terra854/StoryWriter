// Locks the Tauri command contract for Rewrite Selection and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::ai_harness_selection_edit::rewrite_selection;
use storytelling_ai_canvas_lib::models::ai_harness_assistant_chat::AssistantLoadedDocument;
use storytelling_ai_canvas_lib::models::ai_harness_selection_edit::{
    SelectionEditRequest, SelectionTextRange,
};
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that rewrite selection command returns staged diff payload.
#[test]
fn rewrite_selection_command_returns_staged_diff_payload() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Rewrite Contract").expect("create");
    let content = "Lyra ran.";

    let response = tauri::async_runtime::block_on(rewrite_selection(SelectionEditRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        workflow: "rewrite".to_string(),
        instruction: Some("Slow the motion.".to_string()),
        selection: SelectionTextRange {
            start: 5,
            end: 8,
            text: "ran".to_string(),
        },
        model_response: Some(r#"{"workflow":"rewrite","status":"success","user_visible_text":"I slowed the motion and staged it for review.","proposed_actions":[{"action_type":"stage_manuscript_text","replacement_text":"moved carefully"}],"metadata":{},"warnings":[],"errors":[]}"#.to_string()),
        model_responses: Vec::new(),
        loaded_document: AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Chapter 1".to_string(),
            content: content.to_string(),
            word_count: 2,
            scene_count: 0,
        },
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("rewrite response");

    assert_eq!(response.parsed_response.workflow, "rewrite");
    assert_eq!(response.suggestion.original_text, "ran");
    assert_eq!(response.suggestion.replacement_text, "moved carefully");
    assert_eq!(response.suggestion.explanation, "I slowed the motion and staged it for review.");
    assert_eq!(response.suggestion.hunks.len(), 1);
}
