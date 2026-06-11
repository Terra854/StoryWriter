// Exercises the Safety backend feature through its command contracts and service tests.
/// Includes command-contract tests for Safety.
#[path = "command_contracts/safety_contract.rs"]
mod safety_contract;

use storytelling_ai_canvas_lib::models::safety::{
    DestructiveActionConfirmationRequest, EmptyStateRequest, RecoverableErrorRequest,
};
use storytelling_ai_canvas_lib::services::safety::confirm_destructive_actions::destructive_action_confirmation;
use storytelling_ai_canvas_lib::services::safety::empty_states::empty_state_status;
use storytelling_ai_canvas_lib::services::safety::error_recovery::recoverable_error_guidance;

/// Checks that empty state status describes new project surfaces.
#[test]
fn empty_state_status_describes_new_project_surfaces() {
    let response = empty_state_status(EmptyStateRequest {
        story_count: 0,
        document_count: 0,
        world_category_count: 0,
        world_entry_count: 0,
        revision_count: 0,
        model_profile_count: 0,
        active_document: false,
    });

    let surfaces: Vec<_> = response.states.iter().map(|state| state.surface.as_str()).collect();
    assert_eq!(
        surfaces,
        vec!["stories", "worldCategories", "search", "revisions", "context", "assistant"]
    );
    assert_eq!(response.states[0].title, "No stories yet");
}

/// Checks that recoverable error guidance returns actionable steps.
#[test]
fn recoverable_error_guidance_returns_actionable_steps() {
    let response = recoverable_error_guidance(RecoverableErrorRequest {
        code: "search_failed".to_string(),
        message: "Search failed.".to_string(),
        surface: Some("search".to_string()),
    });

    assert_eq!(response.severity, "recoverable");
    assert!(response.recovery.iter().any(|step| step.contains("retry")));
}

/// Checks that destructive action confirmation mentions dirty documents.
#[test]
fn destructive_action_confirmation_mentions_dirty_documents() {
    let response = destructive_action_confirmation(DestructiveActionConfirmationRequest {
        action_type: "deleteDocument".to_string(),
        label: "Chapter 1".to_string(),
        dirty: true,
        child_count: 0,
    });

    assert_eq!(response.title, "Delete document?");
    assert_eq!(response.confirm_label, "Delete document");
    assert!(response.message.contains("discard its unsaved changes"));
}
