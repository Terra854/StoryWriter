// Locks the Tauri command contract for Expand Condense and protects the payload shape consumed
// by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::ai_harness_selection_edit::{
    condense_selection, expand_selection,
};
use storytelling_ai_canvas_lib::models::ai_harness_assistant_chat::AssistantLoadedDocument;
use storytelling_ai_canvas_lib::models::ai_harness_selection_edit::{
    SelectionEditRequest, SelectionTextRange,
};
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Builds a request for fixture for the workflow under test.
fn request_for(project_path: String, workflow: &str, replacement: &str) -> SelectionEditRequest {
    let summary = match workflow {
        "expand" => "I expanded the selected text and staged the added detail for review.",
        "condense" => "I condensed the selected text and staged the tighter version for review.",
        _ => "I revised the selected text and staged it for review.",
    };
    SelectionEditRequest {
        project_path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        workflow: workflow.to_string(),
        instruction: None,
        selection: SelectionTextRange { start: 0, end: 11, text: "She waited.".to_string() },
        model_response: Some(format!(
            r#"{{"workflow":"{workflow}","status":"success","user_visible_text":"{summary}","proposed_actions":[{{"action_type":"stage_manuscript_text","replacement_text":"{replacement}"}}],"metadata":{{}},"warnings":[],"errors":[]}}"#
        )),
        model_responses: Vec::new(),
        loaded_document: AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Chapter 1".to_string(),
            content: "She waited.".to_string(),
            word_count: 2,
            scene_count: 0,
        },
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }
}

/// Checks that expand and condense commands return staged payloads.
#[test]
fn expand_and_condense_commands_return_staged_payloads() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Expand Condense Contract")
        .expect("create");

    let expanded = tauri::async_runtime::block_on(expand_selection(request_for(
        project.path.clone(),
        "expand",
        "She waited by the cold gate.",
    )))
    .expect("expand response");
    let condensed = tauri::async_runtime::block_on(condense_selection(request_for(
        project.path,
        "condense",
        "Waited.",
    )))
    .expect("condense response");

    assert_eq!(expanded.suggestion.workflow, "expand");
    assert_eq!(expanded.suggestion.replacement_text, "She waited by the cold gate.");
    assert_eq!(condensed.suggestion.workflow, "condense");
    assert_eq!(condensed.suggestion.replacement_text, "Waited.");
}
