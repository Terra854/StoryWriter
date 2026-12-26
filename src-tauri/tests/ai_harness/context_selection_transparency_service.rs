// Exercises Context Selection Transparency service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::ai_harness_context_selection_transparency::ContextSelectionTransparencyRequest;
use storytelling_ai_canvas_lib::models::context::{ContextAssemblyPlan, ContextItem};
use storytelling_ai_canvas_lib::services::ai_harness::context_selection_transparency::summarize_context_selection;

/// Checks that context selection summary counts all selection states.
#[test]
fn context_selection_summary_counts_all_selection_states() {
    let response = summarize_context_selection(ContextSelectionTransparencyRequest {
        context_plan: example_plan(),
    });

    assert_eq!(response.included_count, 1);
    assert_eq!(response.truncated_count, 1);
    assert_eq!(response.excluded_count, 1);
    assert_eq!(response.summary, "1 included · 1 truncated · 1 excluded · 120 / 256 tokens");
}

/// Builds a context-selection plan fixture with included, truncated, and excluded rows.
fn example_plan() -> ContextAssemblyPlan {
    ContextAssemblyPlan {
        id: "context_plan_chapter-1_assistant_chat".to_string(),
        workflow: "assistant_chat".to_string(),
        included: vec![item("entry_lyra", "Lyra", "Pinned by user")],
        truncated: vec![item(
            "entry_home",
            "Home",
            "Pinned by user; truncated to fit context budget",
        )],
        excluded: vec![item(
            "entry_citadel",
            "Citadel",
            "Mentioned in active document or question; excluded by context budget",
        )],
        estimated_input_tokens: 120,
        limit: 256,
        budget: None,
    }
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
