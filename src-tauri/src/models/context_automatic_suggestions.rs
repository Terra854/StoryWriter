// Defines serialized Rust models for Context automatic suggestions. These serde types are part
// of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use super::context_pin_context_entries::ContextEntryCandidate;
use super::project_workspace::ProjectWorkspace;

/// Carries Automatic Context Suggestions Request data across the Context automatic suggestions
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AutomaticContextSuggestionsRequest {
    pub project_path: String,
    #[serde(default)]
    pub active_text: String,
    #[serde(default)]
    pub selection_text: String,
    #[serde(default)]
    pub question: String,
    #[serde(default)]
    pub ignored_entry_ids: Vec<String>,
}

/// Carries Automatic Context Suggestion data across the Context automatic suggestions backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AutomaticContextSuggestion {
    pub candidate: ContextEntryCandidate,
    pub matched_labels: Vec<String>,
    pub mention_count: usize,
}

/// Carries Automatic Context Suggestions Response data across the Context automatic
/// suggestions backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AutomaticContextSuggestionsResponse {
    pub suggestions: Vec<AutomaticContextSuggestion>,
    pub context_candidates: Vec<ContextEntryCandidate>,
    pub workspace: ProjectWorkspace,
}
