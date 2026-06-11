// Exercises Context Budget Awareness service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::context_budget_awareness::{
    ContextBudgetAwarenessRequest, ContextBudgetDocument,
};
use storytelling_ai_canvas_lib::models::context_pin_context_entries::ContextEntryCandidate;
use storytelling_ai_canvas_lib::services::context::budget_awareness::summarize_context_budget;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that context budget summary counts included context and reports safe usage.
#[test]
fn context_budget_summary_counts_included_context_and_reports_safe_usage() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Budget Service").expect("create");

    let response = summarize_context_budget(ContextBudgetAwarenessRequest {
        project_path: project.path,
        workflow: Some("assistant_chat".to_string()),
        active_document: Some(ContextBudgetDocument {
            story_id: "story_1".to_string(),
            document_id: "chapter_1".to_string(),
            title: "Chapter 1".to_string(),
            content: "Short active document.".to_string(),
        }),
        context_candidates: vec![
            ContextEntryCandidate {
                item_type: "world_entry".to_string(),
                id: "entry_lyra".to_string(),
                title: "Lyra".to_string(),
                content: "Bell listener.".to_string(),
                reason: "Pinned by user".to_string(),
                priority: 0,
                source: "pinned".to_string(),
                inclusion: "guaranteed".to_string(),
            },
            ContextEntryCandidate {
                item_type: "world_entry".to_string(),
                id: "entry_citadel".to_string(),
                title: "Citadel".to_string(),
                content: "Mentioned in active document.".to_string(),
                reason: "Mentioned in active document".to_string(),
                priority: 10,
                source: "automatic".to_string(),
                inclusion: "selected".to_string(),
            },
        ],
        context_limit: Some(4096),
    })
    .expect("budget");

    assert_eq!(response.summary.included_count, 2);
    assert_eq!(response.summary.severity, "ok");
    assert_eq!(response.context_plan.included[0].title, "Lyra");
    assert!(response.context_plan.estimated_input_tokens > 0);
}
