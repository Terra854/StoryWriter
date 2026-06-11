// Exercises Rewrite Selection service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::ai_harness_assistant_chat::AssistantLoadedDocument;
use storytelling_ai_canvas_lib::models::ai_harness_selection_edit::{
    SelectionEditRequest, SelectionTextRange,
};
use storytelling_ai_canvas_lib::services::ai_harness::selection_edit::rewrite_selection;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that rewrite selection stages replacement without applying it.
#[test]
fn rewrite_selection_stages_replacement_without_applying_it() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Rewrite Selection").expect("create");
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "Saved version should not be used.",
    )
    .expect("save document");
    let content = "The bell rang quickly.";
    let selected = "rang quickly";
    let start = content.find(selected).expect("selected text");
    let end = start + selected.len();

    let response = tauri::async_runtime::block_on(rewrite_selection(SelectionEditRequest {
        project_path: project.path.clone(),
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        workflow: "rewrite".to_string(),
        instruction: Some("Make the bell slower.".to_string()),
        selection: SelectionTextRange {
            start,
            end,
            text: selected.to_string(),
        },
        model_response: Some(r#"{"workflow":"rewrite","status":"success","user_visible_text":"I slowed the bell action and staged it for review.","proposed_actions":[{"action_type":"stage_manuscript_text","replacement_text":"tolled once, slowly"}],"metadata":{},"warnings":[],"errors":[]}"#.to_string()),
        model_responses: Vec::new(),
        loaded_document: AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Chapter 1".to_string(),
            content: content.to_string(),
            word_count: 4,
            scene_count: 0,
        },
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("rewrite response");

    let prompt = response
        .prepared_request
        .messages
        .iter()
        .map(|message| message.content.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(prompt.contains("The bell rang quickly."));
    assert!(!prompt.contains("Saved version should not be used."));
    assert!(prompt.contains("Rewrite the whole selected range"));
    assert!(prompt.contains("Do not merely add a prefix, suffix, or explanation"));
    assert_eq!(response.suggestion.original_text, "rang quickly");
    assert_eq!(response.suggestion.replacement_text, "tolled once, slowly");
    assert_eq!(
        response.suggestion.explanation,
        "I slowed the bell action and staged it for review."
    );
    assert_eq!(response.suggestion.range_start, start);
    assert_eq!(response.suggestion.range_end, end);
}

/// Checks that rewrite selection repairs edge only text.
#[test]
fn rewrite_selection_repairs_edge_only_text() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Rewrite Whole Selection")
        .expect("create");
    let content = "The bell rang quickly.";

    let response = tauri::async_runtime::block_on(rewrite_selection(SelectionEditRequest {
        project_path: project.path.clone(),
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        workflow: "rewrite".to_string(),
        instruction: Some("Make the bell slower.".to_string()),
        selection: SelectionTextRange { start: 0, end: content.len(), text: content.to_string() },
        model_response: None,
        model_responses: vec![
            r#"{"workflow":"rewrite","status":"success","user_visible_text":"I added a slower echo.","proposed_actions":[{"action_type":"stage_manuscript_text","replacement_text":"The bell rang quickly. The sound dragged afterward."}],"metadata":{},"warnings":[],"errors":[]}"#.to_string(),
            r#"{"workflow":"rewrite","status":"success","user_visible_text":"I rewrote the whole bell beat more slowly.","proposed_actions":[{"action_type":"stage_manuscript_text","replacement_text":"The bell tolled once, slow enough for the room to hold its breath."}],"metadata":{},"warnings":[],"errors":[]}"#.to_string(),
        ],
        loaded_document: AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Chapter 1".to_string(),
            content: content.to_string(),
            word_count: 4,
            scene_count: 0,
        },
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("edge-only rewrite should be repaired");

    assert_eq!(
        response.suggestion.replacement_text,
        "The bell tolled once, slow enough for the room to hold its breath."
    );
}

/// Checks that rewrite selection recovers top level stage text and scopes to first paragraph.
#[test]
fn rewrite_selection_recovers_top_level_stage_text_and_scopes_to_first_paragraph() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Rewrite Top Level").expect("create");
    let content = "The bell rang quickly.";

    let response = tauri::async_runtime::block_on(rewrite_selection(SelectionEditRequest {
        project_path: project.path.clone(),
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        workflow: "rewrite".to_string(),
        instruction: Some("Make the bell slower.".to_string()),
        selection: SelectionTextRange { start: 0, end: content.len(), text: content.to_string() },
        model_response: Some(
            r#"{"workflow":"rewrite","user_visible_text":"I rewrote the selected range.","stage_manuscript_text":"The bell tolled once, slow enough for the room to hold its breath.\n\n## Extra material\nThis section should not replace the selected range."}"#
                .to_string(),
        ),
        model_responses: Vec::new(),
        loaded_document: AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Chapter 1".to_string(),
            content: content.to_string(),
            word_count: 4,
            scene_count: 0,
        },
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("top-level staged text should be recovered");

    assert_eq!(
        response.suggestion.replacement_text,
        "The bell tolled once, slow enough for the room to hold its breath."
    );
    assert!(response
        .parsed_response
        .warnings
        .iter()
        .any(|warning| { warning.contains("Recovered proposed_actions") }));
}
