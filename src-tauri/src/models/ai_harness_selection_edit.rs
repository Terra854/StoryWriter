// Defines serialized Rust models for Ai harness selection edit. These serde types are part of
// the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use super::ai_harness_assistant_chat::{
    AssistantContextDocumentRequest, AssistantLoadedDocument, AssistantPreparedRequest,
    AssistantRetrievalStep,
};
use super::project_workspace::ProjectWorkspace;
use super::structured_response::StructuredResponse;

/// Carries Selection Edit Request data across the Ai harness selection edit backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SelectionEditRequest {
    pub project_path: String,
    #[serde(default)]
    pub story_id: Option<String>,
    #[serde(default)]
    pub document_id: Option<String>,
    pub workflow: String,
    #[serde(default)]
    pub instruction: Option<String>,
    pub selection: SelectionTextRange,
    #[serde(default)]
    pub model_response: Option<String>,
    #[serde(default)]
    pub model_responses: Vec<String>,
    pub loaded_document: AssistantLoadedDocument,
    #[serde(default)]
    pub loaded_context_documents: Vec<AssistantLoadedDocument>,
    #[serde(default)]
    pub context_documents: Vec<AssistantContextDocumentRequest>,
}

/// Continue shares the edit command's snapshot and review response, but its target
/// is always a zero-width UTF-16 cursor. Only this operation accepts an empty target.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContinueRequest {
    #[serde(flatten)]
    pub edit: SelectionEditRequest,
    #[serde(default = "default_continuation_limit")]
    pub max_words: usize,
    #[serde(default)]
    pub include_following: bool,
}

/// Bound unsolicited prose even for a caller that omitted its preferred length.
fn default_continuation_limit() -> usize {
    120
}

/// Carries Selection Text Range data across the Ai harness selection edit backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SelectionTextRange {
    pub start: usize,
    pub end: usize,
    pub text: String,
}

/// Carries Selection Edit Response data across the Ai harness selection edit backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SelectionEditResponse {
    pub parsed_response: StructuredResponse,
    pub prepared_request: AssistantPreparedRequest,
    pub retrieval_steps: Vec<AssistantRetrievalStep>,
    pub suggestion: InlineSelectionSuggestion,
    pub workspace: ProjectWorkspace,
}

/// Carries Inline Selection Suggestion data across the Ai harness selection edit backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct InlineSelectionSuggestion {
    pub id: String,
    pub workflow: String,
    pub title: String,
    pub explanation: String,
    pub range_start: usize,
    pub range_end: usize,
    pub original_text: String,
    pub replacement_text: String,
    pub hunks: Vec<InlineSelectionSuggestionHunk>,
}

/// Carries Inline Selection Suggestion Hunk data across the Ai harness selection edit backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct InlineSelectionSuggestionHunk {
    pub id: String,
    pub range_start: usize,
    pub range_end: usize,
    pub original_text: String,
    pub replacement_text: String,
    pub status: String,
}
