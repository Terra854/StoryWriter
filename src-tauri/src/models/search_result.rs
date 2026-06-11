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
