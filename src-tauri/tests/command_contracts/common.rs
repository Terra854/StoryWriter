// Provides shared command-contract assertions for Tauri envelope tests.
use storytelling_ai_canvas_lib::models::command::CommandEnvelope;

/// Unwraps a successful command envelope and fails the test on command errors.
pub fn assert_success<T>(envelope: CommandEnvelope<T>) -> T {
    match envelope {
        CommandEnvelope::Success { data, .. } => data,
        CommandEnvelope::Failure { error, .. } => panic!("expected success, got {}", error.message),
    }
}
