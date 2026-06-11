// Locks the Tauri command contract for Context Budget Awareness and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::context_budget_awareness::summarize_context_budget;
use storytelling_ai_canvas_lib::models::context_budget_awareness::{
    ContextBudgetAwarenessRequest, ContextBudgetDocument,
};
use storytelling_ai_canvas_lib::models::context_pin_context_entries::ContextEntryCandidate;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that context budget command warns when full selected context exceeds limit.
#[test]
fn context_budget_command_warns_when_full_selected_context_exceeds_limit() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Budget Contract").expect("create");

    let response = summarize_context_budget(ContextBudgetAwarenessRequest {
        project_path: project.path,
        workflow: Some("assistant_chat".to_string()),
        active_document: Some(ContextBudgetDocument {
            story_id: "story_1".to_string(),
            document_id: "chapter_1".to_string(),
            title: "Chapter 1".to_string(),
            content: "word ".repeat(120),
        }),
        context_candidates: vec![ContextEntryCandidate {
            item_type: "world_entry".to_string(),
            id: "entry_1".to_string(),
            title: "Entry".to_string(),
            content: "context ".repeat(120),
            reason: "Pinned by user".to_string(),
            priority: 0,
            source: "pinned".to_string(),
            inclusion: "guaranteed".to_string(),
        }],
        context_limit: Some(20),
    })
    .expect("budget");

    assert_eq!(response.summary.severity, "over_limit");
    assert_eq!(response.context_plan.truncated.len(), 0);
    assert_eq!(response.context_plan.included.len(), 1);
    assert!(response.warnings.iter().any(|warning| warning.contains("not truncated")));
}
