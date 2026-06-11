// Defines serialized Rust models for Ai harness context assembly. These serde types are part
// of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use super::ai_harness_assistant_chat::{
    AssistantActiveDocument, AssistantContextDocumentRequest, AssistantLoadedDocument,
};
use super::context::ContextAssemblyPlan;
use super::context_pin_context_entries::ContextEntryCandidate;
use super::project_workspace::ProjectWorkspace;

/// Carries Context Assembly Request data across the Ai harness context assembly backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContextAssemblyRequest {
    pub project_path: String,
    #[serde(default)]
    pub workflow: Option<String>,
    #[serde(default)]
    pub story_id: Option<String>,
    #[serde(default)]
    pub document_id: Option<String>,
    #[serde(default)]
    pub question: Option<String>,
    #[serde(default)]
    pub loaded_document: Option<AssistantLoadedDocument>,
    #[serde(default)]
    pub loaded_context_documents: Vec<AssistantLoadedDocument>,
    #[serde(default)]
    pub context_documents: Vec<AssistantContextDocumentRequest>,
    #[serde(default)]
    pub context_limit: Option<usize>,
}

/// Carries Context Assembly Response data across the Ai harness context assembly backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContextAssemblyResponse {
    pub active_document: AssistantActiveDocument,
    pub context_plan: ContextAssemblyPlan,
    pub context_candidates: Vec<ContextEntryCandidate>,
    pub workspace: ProjectWorkspace,
}
