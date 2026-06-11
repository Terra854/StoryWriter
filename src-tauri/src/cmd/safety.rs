// Exposes Safety operations as Tauri commands. Command functions deserialize renderer
// payloads, delegate to services, and return frontend-safe errors.
use crate::models::safety::{
    DestructiveActionConfirmationRequest, DestructiveActionConfirmationResponse, EmptyStateRequest,
    EmptyStateResponse, RecoverableErrorRequest, RecoverableErrorResponse,
};

/// Handles the empty state status Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn empty_state_status(request: EmptyStateRequest) -> EmptyStateResponse {
    crate::services::safety::empty_states::empty_state_status(request)
}

/// Handles the recoverable error guidance Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn recoverable_error_guidance(request: RecoverableErrorRequest) -> RecoverableErrorResponse {
    crate::services::safety::error_recovery::recoverable_error_guidance(request)
}

/// Handles the destructive action confirmation Tauri command by validating inputs and
/// delegating to backend services.
#[tauri::command]
pub fn destructive_action_confirmation(
    request: DestructiveActionConfirmationRequest,
) -> DestructiveActionConfirmationResponse {
    crate::services::safety::confirm_destructive_actions::destructive_action_confirmation(request)
}
