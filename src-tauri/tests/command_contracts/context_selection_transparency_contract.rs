// Locks the Tauri command contract for Context Selection Transparency and protects the payload
// shape consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::ai_harness_context_selection_transparency::summarize_context_selection;
use storytelling_ai_canvas_lib::models::ai_harness_context_selection_transparency::ContextSelectionTransparencyRequest;
use storytelling_ai_canvas_lib::models::context::{ContextAssemblyPlan, ContextItem};

/// Checks that context selection command returns budget summary.
#[test]
fn context_selection_command_returns_budget_summary() {
    let response = summarize_context_selection(ContextSelectionTransparencyRequest {
        context_plan: ContextAssemblyPlan {
            id: "context_plan_chapter-1_assistant_chat".to_string(),
            workflow: "assistant_chat".to_string(),
            included: vec![item("entry_lyra", "Lyra", "Pinned by user")],
            truncated: Vec::new(),
            excluded: vec![item(
                "entry_citadel",
                "Citadel",
                "Mentioned in active document or question; excluded by context budget",
            )],
            estimated_input_tokens: 80,
            limit: 32768,
            budget: None,
        },
    });

    assert_eq!(response.summary, "1 included · 0 truncated · 1 excluded · 80 / 32768 tokens");
    assert_eq!(response.context_plan.included[0].title, "Lyra");
}

/// Builds a context item fixture with the supplied identity and selection reason.
fn item(id: &str, title: &str, reason: &str) -> ContextItem {
    ContextItem {
        item_type: "world_entry".to_string(),
        id: id.to_string(),
        title: title.to_string(),
        content: String::new(),
        reason: reason.to_string(),
        priority: 0,
    }
}
