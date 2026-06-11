// Defines serialized Rust models for Command. These serde types are part of the JSON boundary
// between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::error::CommandError;

/// Enumerates the supported Command Envelope states for Command.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "ok")]
pub enum CommandEnvelope<T> {
    #[serde(rename = "true")]
    Success {
        data: T,
        #[serde(default)]
        warnings: Vec<String>,
        trace_id: String,
    },
    #[serde(rename = "false")]
    Failure { error: CommandError, trace_id: String },
}

/// Provides constructors for success and failure command envelopes.
impl<T> CommandEnvelope<T> {
    /// Wraps successful command data with the trace id that produced it.
    pub fn success(data: T, trace_id: impl Into<String>) -> Self {
        Self::Success { data, warnings: Vec::new(), trace_id: trace_id.into() }
    }

    /// Wraps a command error with the trace id that produced it.
    pub fn failure(error: CommandError, trace_id: impl Into<String>) -> Self {
        Self::Failure { error, trace_id: trace_id.into() }
    }
}

pub type EmptyCommandData = Value;
