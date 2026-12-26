// Exercises the Rewrite Selection backend feature through its command contracts and service tests.
/// Includes command-contract tests for Rewrite Selection.
#[path = "command_contracts/rewrite_selection_contract.rs"]
mod rewrite_selection_contract;

/// Includes command-contract tests for Expand Condense.
#[path = "command_contracts/expand_condense_contract.rs"]
mod expand_condense_contract;

/// Includes parser recovery tests for Rewrite Selection.
#[path = "ai_harness/rewrite_selection_parser.rs"]
mod rewrite_selection_parser;

/// Includes parser recovery tests for Expand Condense.
#[path = "ai_harness/expand_condense_parser.rs"]
mod expand_condense_parser;

/// Includes service-level tests for Rewrite Selection.
#[path = "ai_harness/rewrite_selection_service.rs"]
mod rewrite_selection_service;

/// Includes service-level tests for Expand Condense Selection.
#[path = "ai_harness/expand_condense_selection_service.rs"]
mod expand_condense_selection_service;

/// Selection dispatch checks exact UTF-16 ranges before any model or context work.
#[test]
fn selection_rejects_stale_or_foreign_ranges_and_accepts_quiet_prose_once() {
    use storytelling_ai_canvas_lib::models::{
        ai_harness_assistant_chat::AssistantLoadedDocument,
        ai_harness_selection_edit::{SelectionEditRequest, SelectionTextRange},
    };
    use storytelling_ai_canvas_lib::services::{
        ai_harness::selection_edit::rewrite_selection, project_store::project_lifecycle,
    };
    let parent = tempfile::tempdir().unwrap();
    let project = project_lifecycle::create_project(parent.path(), "Review offsets").unwrap();
    let request = SelectionEditRequest {
        project_path: project.path,
        story_id: Some("story-main".into()), document_id: Some("chapter-1".into()),
        workflow: "rewrite".into(), instruction: None,
        selection: SelectionTextRange { start: 3, end: 7, text: "hush".into() },
        loaded_document: AssistantLoadedDocument {
            story_id: "story-main".into(), document_id: "chapter-1".into(),
            title: "Quiet".into(), content: "🌔 hush".into(), word_count: 2, scene_count: 0,
        },
        loaded_context_documents: vec![], context_documents: vec![], model_response: None,
        model_responses: vec![r#"{"workflow":"rewrite","status":"success","user_visible_text":"A quiet scene.","proposed_actions":[{"action_type":"stage_manuscript_text","replacement_text":"Still, still, the lake was glass."}],"metadata":{},"warnings":[],"errors":[]}"#.into()],
    };
    for (start, end, text) in [(1, 7, "hush"), (3, 7, "gone"), (3, 9, "hush")] {
        let mut stale = request.clone();
        stale.selection = SelectionTextRange { start, end, text: text.into() };
        assert!(tauri::async_runtime::block_on(rewrite_selection(stale))
            .unwrap_err()
            .contains("stale_source"));
    }
    let mut foreign = request.clone();
    foreign.document_id = Some("chapter-2".into());
    assert!(tauri::async_runtime::block_on(rewrite_selection(foreign))
        .unwrap_err()
        .contains("stale_source"));
    let result = tauri::async_runtime::block_on(rewrite_selection(request)).unwrap();
    assert_eq!(result.suggestion.range_start, 3);
    assert_eq!(result.suggestion.replacement_text, "Still, still, the lake was glass.");
}

/// A malformed or unchanged operation cannot become an actionable diff.
#[test]
fn review_range_resolution_rejects_ambiguous_and_unchanged_edits() {
    use storytelling_ai_canvas_lib::services::ai_harness::text_edit::{
        resolve_text_edit_for_content as resolve, text_edit_ranges_overlap,
    };
    let edit = resolve("🌔 hush", Some("hush"), Some("still"), None, "review").unwrap();
    assert_eq!((edit.range_start, edit.range_end), (3, 7));
    assert!(resolve("aaa", Some("aa"), Some("bb"), None, "review").is_err());
    assert!(resolve("abc", Some("abc"), Some("abc"), None, "review").is_err());
    assert!(resolve("abc", Some("abc"), Some(" "), None, "review").is_err());
    assert!(text_edit_ranges_overlap(0, 4, 2, 5));
    assert!(!text_edit_ranges_overlap(1, 2, 2, 3));
}
