// Defines serialized Rust models for Ai harness assistant chat. These serde types are part of
// the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::ai_conversation::{AiConversation, AiMessage};
use super::ai_harness_selection_edit::InlineSelectionSuggestion;
use super::context::ContextAssemblyPlan;
use super::context_pin_context_entries::ContextEntryCandidate;
use super::project_workspace::ProjectWorkspace;
use super::structured_response::StructuredResponse;

/// The author widens a passage only through another reviewed projection.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AskSelectionScope {
    #[default]
    Selection,
    Scene,
    Chapter,
}

/// Exact, half-open UTF-16 offsets into the original editor draft, including raw CRLF pairs.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct AskSelectionAttachment {
    pub project_id: String,
    pub story_id: String,
    pub document_id: String,
    pub generation: u64,
    pub start: usize,
    pub end: usize,
    pub text: String,
    #[serde(default)]
    pub scope: AskSelectionScope,
}

/// Carries Assistant Chat Request data across the Ai harness assistant chat backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AssistantChatRequest {
    /// Keep the optional passage off the stack of every nested general chat future.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selection_attachment: Option<Box<AskSelectionAttachment>>,
    pub project_path: String,
    #[serde(default)]
    pub story_id: Option<String>,
    #[serde(default)]
    pub document_id: Option<String>,
    pub question: String,
    /// Missing for legacy general chat. Explicit actions take priority over wording.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub creative: Option<Box<AssistantCreativeRequest>>,
    #[serde(default)]
    pub model_profile_id: Option<String>,
    #[serde(default)]
    pub sampling_mode: Option<String>,
    #[serde(default)]
    pub conversation_turns: Vec<AssistantConversationTurn>,
    #[serde(default)]
    pub model_response: Option<String>,
    #[serde(default)]
    pub model_responses: Vec<String>,
    #[serde(default)]
    pub loaded_document: Option<AssistantLoadedDocument>,
    #[serde(default)]
    pub loaded_context_documents: Vec<AssistantLoadedDocument>,
    #[serde(default)]
    pub context_documents: Vec<AssistantContextDocumentRequest>,
}

/// The author can elect to use one answer without granting access to the rest of chat.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct AssistantCreativeRequest {
    pub action: CreativeAction,
    pub focus: CreativeFocus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reuse: Option<CreativeReuse>,
}

/// Explicitly separate advice and provisional ideas from manuscript revision.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CreativeAction {
    Ask,
    Explore,
    Revise,
}

/// A craft lens can shape the answer but never changes authorized retrieval.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CreativeFocus {
    General,
    Plot,
    Scene,
    Motivation,
}

/// The literal reviewed text is bounded separately from the author's current question.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct CreativeReuse {
    pub label: String,
    pub text: String,
}

/// Carries Assistant Conversation Turn data across the Ai harness assistant chat backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AssistantConversationTurn {
    pub role: String,
    pub text: String,
}

/// Carries Assistant Loaded Document data across the Ai harness assistant chat backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AssistantLoadedDocument {
    pub story_id: String,
    pub document_id: String,
    pub title: String,
    pub content: String,
    pub word_count: usize,
    pub scene_count: usize,
}

/// Carries Assistant Context Document Request data across the Ai harness assistant chat
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AssistantContextDocumentRequest {
    pub story_id: String,
    pub document_id: String,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default)]
    pub priority: Option<i32>,
}

/// Carries Assistant Active Document data across the Ai harness assistant chat backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AssistantActiveDocument {
    pub story_id: String,
    pub document_id: String,
    pub title: String,
    pub excerpt: String,
    pub word_count: usize,
    pub scene_count: usize,
}

/// Carries Assistant Available Document data across the Ai harness assistant chat backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AssistantAvailableDocument {
    pub story_id: String,
    pub document_id: String,
    pub title: String,
    pub document_type: String,
    pub status: String,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub pinned: bool,
}

/// Carries Assistant Model Message data across the Ai harness assistant chat backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AssistantModelMessage {
    pub role: String,
    pub content: String,
}

/// Carries Assistant Prepared Request data across the Ai harness assistant chat backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AssistantPreparedRequest {
    pub workflow: String,
    pub instruction_template_id: String,
    #[serde(default)]
    pub model_profile_id: Option<String>,
    #[serde(default)]
    pub model_profile_name: Option<String>,
    #[serde(default)]
    pub model_name: Option<String>,
    pub active_document: AssistantActiveDocument,
    pub document_catalog: Vec<AssistantAvailableDocument>,
    pub context_plan: ContextAssemblyPlan,
    pub context_candidates: Vec<ContextEntryCandidate>,
    pub messages: Vec<AssistantModelMessage>,
}

/// Carries Assistant Retrieval Document data across the Ai harness assistant chat backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AssistantRetrievalDocument {
    pub story_id: String,
    pub document_id: String,
    pub title: String,
    pub document_type: String,
    #[serde(default)]
    pub reason: Option<String>,
    pub resolution: String,
}

/// Carries Assistant Retrieval Step data across the Ai harness assistant chat backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AssistantRetrievalStep {
    pub pass_number: usize,
    pub requested_documents: Vec<AssistantRetrievalDocument>,
    pub continued: bool,
}

/// Carries Assistant Chat Progress Event data across the Ai harness assistant chat backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AssistantChatProgressEvent {
    pub request_id: String,
    pub project_path: String,
    #[serde(default)]
    pub story_id: Option<String>,
    #[serde(default)]
    pub document_id: Option<String>,
    pub workflow: String,
    pub task: String,
    pub label: String,
    pub status: String,
    #[serde(default)]
    pub detail: Option<String>,
    pub pass_number: usize,
    #[serde(default)]
    pub attempt: Option<usize>,
    pub task_elapsed_seconds: u64,
    pub overall_elapsed_seconds: u64,
}

/// Carries Assistant Rewrite Phase Trace data across the Ai harness assistant chat backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AssistantRewritePhaseTrace {
    pub phase: String,
    pub status: String,
    pub summary: String,
}

/// Carries Assistant Rewrite Section Plan data across the Ai harness assistant chat backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AssistantRewriteSectionPlan {
    pub section_id: String,
    pub title: String,
    pub range_start: usize,
    pub range_end: usize,
    pub reason: String,
}

/// Carries Assistant Rewrite Section Trace data across the Ai harness assistant chat backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AssistantRewriteSectionTrace {
    pub section_id: String,
    pub title: String,
    pub range_start: usize,
    pub range_end: usize,
    pub status: String,
    pub attempts: usize,
    pub summary: String,
    pub validation_errors: Vec<String>,
}

/// Carries Assistant Decomposed Rewrite Trace data across the Ai harness assistant chat
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AssistantDecomposedRewriteTrace {
    pub status: String,
    pub phases: Vec<AssistantRewritePhaseTrace>,
    pub planned_sections: Vec<AssistantRewriteSectionPlan>,
    pub section_traces: Vec<AssistantRewriteSectionTrace>,
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
}

/// Carries Assistant Chat Response data across the Ai harness assistant chat backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AssistantChatResponse {
    pub conversation: AiConversation,
    pub assistant_message: AiMessage,
    pub parsed_response: StructuredResponse,
    pub prepared_request: AssistantPreparedRequest,
    pub retrieval_steps: Vec<AssistantRetrievalStep>,
    #[serde(default)]
    pub staged_edit: Option<InlineSelectionSuggestion>,
    #[serde(default)]
    pub decomposed_rewrite: Option<AssistantDecomposedRewriteTrace>,
    pub workspace: ProjectWorkspace,
}

/// Implements the empty metadata operation for Ai harness assistant chat.
pub fn empty_metadata(summary: &str) -> Value {
    serde_json::json!({ "summary": summary })
}
