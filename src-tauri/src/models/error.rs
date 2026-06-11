// Defines serialized Rust models for Error. These serde types are part of the JSON boundary
// between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Command Error data across the Error backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CommandError {
    pub code: String,
    pub message: String,
    #[serde(default)]
    pub recovery: Vec<String>,
}

/// Builds command errors with optional recovery guidance for the renderer.
impl CommandError {
    /// Creates a command error with a stable code and display message.
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self { code: code.into(), message: message.into(), recovery: Vec::new() }
    }

    /// Attaches recovery suggestions that UI surfaces can show to the user.
    pub fn with_recovery(mut self, recovery: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.recovery = recovery.into_iter().map(Into::into).collect();
        self
    }
}
