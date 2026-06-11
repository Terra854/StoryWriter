// Defines serialized Rust models for Ai conversation. These serde types are part of the JSON
// boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Ai Message data across the Ai conversation backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AiMessage {
    pub id: String,
    pub role: String,
    pub text: String,
    pub created_at: String,
}

/// Carries Ai Conversation data across the Ai conversation backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AiConversation {
    pub id: String,
    pub project_id: String,
    pub active_document_id: Option<String>,
    pub messages: Vec<AiMessage>,
}
