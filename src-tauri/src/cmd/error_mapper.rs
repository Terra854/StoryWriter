// Exposes Error mapper operations as Tauri commands. Command functions deserialize renderer
// payloads, delegate to services, and return frontend-safe errors.
use crate::models::error::CommandError;

/// Handles the recoverable error Tauri command by validating inputs and delegating to backend
/// services.
pub fn recoverable_error(
    code: impl Into<String>,
    message: impl Into<String>,
    recovery: &[&str],
) -> CommandError {
    CommandError::new(code, message).with_recovery(recovery.iter().copied())
}
