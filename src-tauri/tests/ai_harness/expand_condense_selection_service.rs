// Exercises Expand Condense Selection service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::ai_harness_assistant_chat::AssistantLoadedDocument;
use storytelling_ai_canvas_lib::models::ai_harness_selection_edit::{
    SelectionEditRequest, SelectionTextRange,
};
use storytelling_ai_canvas_lib::services::ai_harness::selection_edit::{
    condense_selection, expand_selection,
};
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Builds a request for fixture for the workflow under test.
fn request_for(project_path: String, workflow: &str, model_response: &str) -> SelectionEditRequest {
    request_for_responses(project_path, workflow, vec![model_response])
}

/// Builds a request for responses fixture for the workflow under test.
fn request_for_responses(
    project_path: String,
    workflow: &str,
    model_responses: Vec<&str>,
) -> SelectionEditRequest {
    let content = "She waited by the gate.";

    SelectionEditRequest {
        project_path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        workflow: workflow.to_string(),
        instruction: None,
        selection: SelectionTextRange { start: 0, end: content.len(), text: content.to_string() },
        model_response: None,
        model_responses: model_responses.into_iter().map(str::to_string).collect(),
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
    }
}

/// Checks that expand selection stages expanded text.
#[test]
fn expand_selection_stages_expanded_text() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Selection Expand").expect("create");
    let response = tauri::async_runtime::block_on(expand_selection(request_for(
        project.path,
        "expand",
        r#"{"workflow":"expand","status":"success","user_visible_text":"I added cold gate detail to ground the waiting beat.","proposed_actions":[{"action_type":"stage_manuscript_text","replacement_text":"She waited by the cold gate."}],"metadata":{},"warnings":[],"errors":[]}"#,
    )))
    .expect("expand response");

    assert_eq!(response.suggestion.workflow, "expand");
    assert_eq!(response.suggestion.replacement_text, "She waited by the cold gate.");
    assert_eq!(
        response.suggestion.explanation,
        "I added cold gate detail to ground the waiting beat."
    );
    let user_prompt =
        response.prepared_request.messages.last().expect("user message").content.as_str();
    assert!(user_prompt.contains("longer than the selected text"));
    assert!(user_prompt.contains("Rewrite the whole selected range"));
    assert!(user_prompt.contains("Do not merely append"));
}

/// Checks that condense selection stages condensed text.
#[test]
fn condense_selection_stages_condensed_text() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Selection Condense").expect("create");
    let response = tauri::async_runtime::block_on(condense_selection(request_for(
        project.path,
        "condense",
        r#"{"workflow":"condense","status":"success","user_visible_text":"I tightened the line to its core action.","proposed_actions":[{"action_type":"stage_manuscript_text","replacement_text":"She lingered."}],"metadata":{},"warnings":[],"errors":[]}"#,
    )))
    .expect("condense response");

    assert_eq!(response.suggestion.workflow, "condense");
    assert_eq!(response.suggestion.replacement_text, "She lingered.");
    assert_eq!(response.suggestion.explanation, "I tightened the line to its core action.");
    let user_prompt =
        response.prepared_request.messages.last().expect("user message").content.as_str();
    assert!(user_prompt.contains("shorter than the selected text"));
    assert!(user_prompt.contains("Condense the whole selected range"));
    assert!(user_prompt.contains("Do not add new sensory detail"));
}

/// Checks that condense selection repairs expanded text with valid fallback.
#[test]
fn condense_selection_repairs_expanded_text_with_valid_fallback() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Selection Condense Guard")
        .expect("create");
    let response = tauri::async_runtime::block_on(condense_selection(request_for_responses(
        project.path,
        "condense",
        vec![
            r#"{"workflow":"condense","status":"success","user_visible_text":"She waited by the cold gate for a very long time.","proposed_actions":[{"action_type":"stage_manuscript_text","replacement_text":"She waited by the cold gate for a very long time."}],"metadata":{},"warnings":[],"errors":[]}"#,
            r#"{"workflow":"condense","status":"success","user_visible_text":"I tightened the line to its core action.","proposed_actions":[{"action_type":"stage_manuscript_text","replacement_text":"She lingered."}],"metadata":{},"warnings":[],"errors":[]}"#,
        ],
    )))
    .expect("invalid condense should be repaired");

    assert_eq!(response.suggestion.workflow, "condense");
    assert!(
        response.suggestion.replacement_text.trim().chars().count()
            < "She waited by the gate.".chars().count()
    );
}

/// Checks that condense selection repairs equal length text with valid fallback.
#[test]
fn condense_selection_repairs_equal_length_text_with_valid_fallback() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Selection Condense Strict")
        .expect("create");
    let response = tauri::async_runtime::block_on(condense_selection(request_for_responses(
        project.path,
        "condense",
        vec![
            r#"{"workflow":"condense","status":"success","user_visible_text":"She waited by the gate.","proposed_actions":[{"action_type":"stage_manuscript_text","replacement_text":"She waited by the gate."}],"metadata":{},"warnings":[],"errors":[]}"#,
            r#"{"workflow":"condense","status":"success","user_visible_text":"I tightened the line to its core action.","proposed_actions":[{"action_type":"stage_manuscript_text","replacement_text":"She lingered."}],"metadata":{},"warnings":[],"errors":[]}"#,
        ],
    )))
    .expect("equal-length condense should be repaired");

    assert_eq!(response.suggestion.workflow, "condense");
    assert!(
        response.suggestion.replacement_text.trim().chars().count()
            < "She waited by the gate.".chars().count()
    );
}

/// Checks that condense selection repairs tail trim text.
#[test]
fn condense_selection_repairs_tail_trim_text() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Selection Condense Whole Range")
            .expect("create");
    let response = tauri::async_runtime::block_on(condense_selection(request_for_responses(
        project.path,
        "condense",
        vec![
            r#"{"workflow":"condense","status":"success","user_visible_text":"I trimmed the ending.","proposed_actions":[{"action_type":"stage_manuscript_text","replacement_text":"She waited."}],"metadata":{},"warnings":[],"errors":[]}"#,
            r#"{"workflow":"condense","status":"success","user_visible_text":"I condensed the whole waiting beat.","proposed_actions":[{"action_type":"stage_manuscript_text","replacement_text":"She lingered."}],"metadata":{},"warnings":[],"errors":[]}"#,
        ],
    )))
    .expect("tail-trim condense should be repaired");

    assert_eq!(response.suggestion.replacement_text, "She lingered.");
}

/// Checks that expand selection repairs non expanded text with valid fallback.
#[test]
fn expand_selection_repairs_non_expanded_text_with_valid_fallback() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Selection Expand Guard").expect("create");
    let response = tauri::async_runtime::block_on(expand_selection(request_for_responses(
        project.path,
        "expand",
        vec![
            r#"{"workflow":"expand","status":"success","user_visible_text":"She waited.","proposed_actions":[{"action_type":"stage_manuscript_text","replacement_text":"She waited."}],"metadata":{},"warnings":[],"errors":[]}"#,
            r#"{"workflow":"expand","status":"success","user_visible_text":"I expanded the waiting beat with concrete detail.","proposed_actions":[{"action_type":"stage_manuscript_text","replacement_text":"She waited by the gate as cold mist threaded through the iron bars."}],"metadata":{},"warnings":[],"errors":[]}"#,
        ],
    )))
    .expect("shorter expand should be repaired");

    assert_eq!(response.suggestion.workflow, "expand");
    assert_ne!(response.suggestion.replacement_text, "I expanded the selected text.");
    assert!(
        response.suggestion.replacement_text.trim().chars().count()
            > "She waited by the gate.".chars().count()
    );
}

/// Checks that expand selection repairs append only text.
#[test]
fn expand_selection_repairs_append_only_text() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Selection Expand Whole Range")
        .expect("create");
    let response = tauri::async_runtime::block_on(expand_selection(request_for_responses(
        project.path,
        "expand",
        vec![
            r#"{"workflow":"expand","status":"success","user_visible_text":"I added one detail to the end.","proposed_actions":[{"action_type":"stage_manuscript_text","replacement_text":"She waited by the gate. The night felt heavy."}],"metadata":{},"warnings":[],"errors":[]}"#,
            r#"{"workflow":"expand","status":"success","user_visible_text":"I expanded the whole waiting beat.","proposed_actions":[{"action_type":"stage_manuscript_text","replacement_text":"The wait stretched beside the gate as the night pressed close around her."}],"metadata":{},"warnings":[],"errors":[]}"#,
        ],
    )))
    .expect("append-only expand should be repaired");

    assert_eq!(
        response.suggestion.replacement_text,
        "The wait stretched beside the gate as the night pressed close around her."
    );
}

/// Checks that expand selection recovers top level stage text and scopes to first paragraph.
#[test]
fn expand_selection_recovers_top_level_stage_text_and_scopes_to_first_paragraph() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Selection Expand Top Level")
        .expect("create");
    let response = tauri::async_runtime::block_on(expand_selection(request_for_responses(
        project.path,
        "expand",
        vec![r#"{"workflow":"expand","user_visible_text":"I expanded the selected range.","stage_manuscript_text":"The wait stretched beside the gate as the night pressed close around her.\n\n## Extra material\nThis section should not replace the selected range."}"#],
    )))
    .expect("top-level staged text should be recovered");

    assert_eq!(response.suggestion.workflow, "expand");
    assert_eq!(
        response.suggestion.replacement_text,
        "The wait stretched beside the gate as the night pressed close around her."
    );
    assert!(response
        .parsed_response
        .warnings
        .iter()
        .any(|warning| { warning.contains("Recovered proposed_actions") }));
}

/// Checks that expand selection rejects repeated plain text response without fallback.
#[test]
fn expand_selection_rejects_repeated_plain_text_response_without_fallback() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Selection Expand Plain Text")
        .expect("create");
    let error = tauri::async_runtime::block_on(expand_selection(request_for_responses(
        project.path,
        "expand",
        vec![
            "I expanded the selected text.",
            "Still not valid.",
            "Still not valid.",
            "Still not valid.",
            "Still not valid.",
        ],
    )))
    .expect_err("repeated plain text should not stage generic fallback prose");

    assert!(error.contains("could not satisfy local validation"));
}
