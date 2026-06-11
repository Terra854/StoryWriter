// Locks the Tauri command contract for Safety and protects the payload shape consumed by the
// TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::safety::{
    destructive_action_confirmation, empty_state_status, recoverable_error_guidance,
};
use storytelling_ai_canvas_lib::models::safety::{
    DestructiveActionConfirmationRequest, EmptyStateRequest, RecoverableErrorRequest,
};

/// Checks that empty state command returns contract shape.
#[test]
fn empty_state_command_returns_contract_shape() {
    let response = empty_state_status(EmptyStateRequest {
        story_count: 0,
        document_count: 0,
        world_category_count: 0,
        world_entry_count: 0,
        revision_count: 0,
        model_profile_count: 0,
        active_document: false,
    });

    assert!(response.states.iter().any(|state| state.surface == "stories"));
}

/// Checks that error recovery command returns recovery steps.
#[test]
fn error_recovery_command_returns_recovery_steps() {
    let response = recoverable_error_guidance(RecoverableErrorRequest {
        code: "project_missing".to_string(),
        message: "Project folder is missing.".to_string(),
        surface: None,
    });

    assert_eq!(response.code, "project_missing");
    assert!(!response.recovery.is_empty());
}

/// Checks that destructive confirmation command returns required copy.
#[test]
fn destructive_confirmation_command_returns_required_copy() {
    let response = destructive_action_confirmation(DestructiveActionConfirmationRequest {
        action_type: "deleteWorldEntry".to_string(),
        label: "Lyra".to_string(),
        dirty: false,
        child_count: 0,
    });

    assert!(response.required);
    assert_eq!(response.confirm_label, "Delete entry");
    assert!(response.message.contains("Lyra"));
}
