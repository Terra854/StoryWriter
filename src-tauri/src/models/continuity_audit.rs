// Defines serialized Rust models for Continuity audit. These serde types are part of the JSON
// boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::ai_harness_assistant_chat::{
    AssistantActiveDocument, AssistantContextDocumentRequest, AssistantLoadedDocument,
    AssistantModelMessage, AssistantRetrievalStep,
};
use super::context::ContextAssemblyPlan;
use super::context_pin_context_entries::ContextEntryCandidate;
use super::continuity_issue::ContinuityIssue;
use super::project_workspace::ProjectWorkspace;
use super::structured_response::StructuredResponse;

/// Carries Continuity Audit Request data across the Continuity audit backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContinuityAuditRequest {
    pub project_path: String,
    #[serde(default)]
    pub story_id: Option<String>,
    #[serde(default)]
    pub document_id: Option<String>,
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
    #[serde(default)]
    pub max_passes: Option<usize>,
}

/// Carries Continuity Worldbuilding Catalog Item data across the Continuity audit backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContinuityWorldbuildingCatalogItem {
    pub id: String,
    pub entry_id: String,
    pub title: String,
    pub category_id: String,
    #[serde(default)]
    pub category_name: Option<String>,
    pub status: String,
    pub aliases: Vec<String>,
    pub summary: String,
    pub pinned: bool,
    #[serde(default)]
    pub timeline_hints: Vec<i32>,
}

/// Carries Continuity Prepared Request data across the Continuity audit backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContinuityPreparedRequest {
    pub workflow: String,
    pub instruction_template_id: String,
    #[serde(default)]
    pub model_profile_id: Option<String>,
    #[serde(default)]
    pub model_profile_name: Option<String>,
    #[serde(default)]
    pub model_name: Option<String>,
    pub active_document: AssistantActiveDocument,
    pub worldbuilding_catalog: Vec<ContinuityWorldbuildingCatalogItem>,
    pub context_plan: ContextAssemblyPlan,
    pub context_candidates: Vec<ContextEntryCandidate>,
    pub messages: Vec<AssistantModelMessage>,
}

/// One quote verified against the authorized source snapshot. UI offsets use UTF-16 code units.
#[derive(Debug, Clone, PartialOrd, Ord, Serialize, Deserialize, PartialEq, Eq)]
pub struct AuditCitation {
    pub section_id: String,
    pub start: usize,
    pub end: usize,
}

/// Record every section outcome to distinguish unexamined sources from a clean audit.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct AuditCoverage {
    pub completed: Vec<String>,
    pub missing: Vec<String>,
    /// Local, non-disclosing explanations for incomplete targets.
    #[serde(default)]
    pub gaps: std::collections::BTreeMap<String, String>,
    /// Old decisions with ambiguous ownership are inspectable, never silently applied.
    #[serde(default)]
    pub unresolved_decisions: Vec<super::continuity_issue_state::ContinuityIssueState>,
    pub evidence: std::collections::BTreeMap<String, Vec<AuditCitation>>,
}

/// Carries Continuity Audit Response data across the Continuity audit backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ContinuityAuditResponse {
    pub parsed_response: StructuredResponse,
    pub prepared_request: ContinuityPreparedRequest,
    pub retrieval_steps: Vec<AssistantRetrievalStep>,
    pub issues: Vec<ContinuityIssue>,
    #[serde(default)]
    pub route_mode: String,
    #[serde(default)]
    pub route_reason: String,
    #[serde(default)]
    pub coverage: Option<AuditCoverage>,
    #[serde(default)]
    pub phase_trace: Vec<ContinuityAuditPhaseTrace>,
    pub workspace: ProjectWorkspace,
}

/// Carries Continuity Audit Phase Trace data across the Continuity audit backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContinuityAuditPhaseTrace {
    pub phase: String,
    pub status: String,
    pub summary: String,
    pub pass_number: usize,
    #[serde(default)]
    pub bounded_target: Option<String>,
    pub task_elapsed_seconds: u64,
    pub overall_elapsed_seconds: u64,
}

/// Implements the empty continuity metadata operation for Continuity audit.
pub fn empty_continuity_metadata(summary: &str) -> Value {
    serde_json::json!({ "summary": summary })
}
