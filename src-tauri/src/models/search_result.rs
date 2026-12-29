// Defines serialized Rust models for Search result. These serde types are part of the JSON
// boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Search Filters data across the Search result backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct SearchFilters {
    #[serde(default, rename = "contentTypes", alias = "content_types")]
    pub content_types: Vec<String>,
    #[serde(default, rename = "storyIds", alias = "story_ids")]
    pub story_ids: Vec<String>,
    #[serde(default, rename = "categoryIds", alias = "category_ids")]
    pub category_ids: Vec<String>,
    #[serde(default)]
    pub statuses: Vec<String>,
}

/// Carries Search Loaded Document data across the Search result backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SearchLoadedDocument {
    pub story_id: String,
    pub document_id: String,
    pub title: String,
    pub content: String,
    #[serde(default)]
    pub target_type: Option<String>,
}

/// Carries Search Query Request data across the Search result backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SearchQueryRequest {
    pub project_path: String,
    pub query: String,
    #[serde(default)]
    pub filters: SearchFilters,
    #[serde(default)]
    pub limit: Option<usize>,
    #[serde(default)]
    pub loaded_documents: Vec<SearchLoadedDocument>,
}

/// Carries Search Filter Options Request data across the Search result backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SearchFilterOptionsRequest {
    pub project_path: String,
}

/// Carries Search Result data across the Search result backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SearchResult {
    pub id: String,
    pub target_type: String,
    pub target_id: String,
    pub story_id: Option<String>,
    pub document_id: Option<String>,
    pub entry_id: Option<String>,
    pub category_id: Option<String>,
    pub status: Option<String>,
    pub title: String,
    pub source_label: String,
    pub snippet: String,
    pub line: Option<usize>,
    pub match_start: Option<usize>,
    pub match_end: Option<usize>,
    pub open_target_id: String,
    pub is_open_editor_version: bool,
    pub score: i32,
}

/// Carries Search Response data across the Search result backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SearchResponse {
    pub query: String,
    pub result_count: usize,
    pub results: Vec<SearchResult>,
    pub filters: SearchFilters,
}

/// Carries Search Filter Option data across the Search result backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SearchFilterOption {
    pub id: String,
    pub label: String,
    pub count: usize,
}

/// Carries Search Filter Options Response data across the Search result backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SearchFilterOptionsResponse {
    pub content_types: Vec<SearchFilterOption>,
    pub stories: Vec<SearchFilterOption>,
    pub categories: Vec<SearchFilterOption>,
    pub statuses: Vec<SearchFilterOption>,
}

use super::story_memory::{EvidenceAnchor, ScenePolicy, SourceDependency, SourceKey};

/// Local lookup is paged separately from the legacy one-row-per-document interface.
#[derive(Debug, Clone, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct StoryMemoryRequest {
    pub project_path: String,
    pub query: String,
    /// Only an explicit opt-in loads the device-local encoder. Legacy requests stay literal.
    pub semantic: bool,
    /// Explicitly omit uncertain prose when the author selects scene-aware search.
    pub strict_scene: bool,
    /// Semantic Find may reuse saved bytes after comparing the full open chapter to disk.
    pub verify_open_chapters: bool,
    pub filters: SearchFilters,
    pub loaded_documents: Vec<SearchLoadedDocument>,
    pub page: usize,
    pub page_size: usize,
    pub temporal: Option<ScenePolicy>,
    pub current_story_id: Option<String>,
    pub allowed_sources: Option<Vec<SourceKey>>,
}

/// An original field match with human-readable provenance and a safe navigation target.
#[derive(Debug, Clone, Serialize)]
pub struct StoryMemoryHit {
    pub anchor: EvidenceAnchor,
    pub reason: String,
    pub snippet: String,
    pub score: i32,
}

/// Count only selected sources. Missing text is distinguishable from a complete search with no hits.
#[derive(Debug, Default, Serialize)]
pub struct SearchCoverage {
    pub searched: usize,
    pub failed: Vec<String>,
    pub reused: usize,
    pub reindexed: usize,
    /// Uncached overlay encodes never enter the saved-vector store.
    pub draft_encoded: usize,
    /// Exact saved passages reused while ranking a private draft.
    pub draft_reused: usize,
}

/// Total counts every reachable occurrence before applying the one-based page.
#[derive(Debug, Serialize)]
pub struct StoryMemoryResponse {
    pub results: Vec<StoryMemoryHit>,
    pub total: usize,
    pub returned: usize,
    pub page: usize,
    pub page_size: usize,
    pub coverage: SearchCoverage,
}

/// Evaluate references against current project ownership and authoritative open buffers.
#[derive(Debug, Clone, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct ValidateStoryEvidenceRequest {
    pub project_path: String,
    pub anchors: Vec<EvidenceAnchor>,
    pub dependencies: Vec<SourceDependency>,
    pub loaded_documents: Vec<SearchLoadedDocument>,
    pub allowed_sources: Option<Vec<SourceKey>>,
}

/// An unresolved or ambiguous passage never returns an actionable position.
#[derive(Debug, Serialize)]
pub struct AnchorValidation {
    pub status: String,
    pub anchor: Option<EvidenceAnchor>,
}

/// Relocation can allow a jump while an associated edit remains stale.
#[derive(Debug, Serialize)]
pub struct EvidenceValidation {
    pub results: Vec<AnchorValidation>,
    pub dependencies_current: bool,
}
