// Defines serialized Rust models for Document store outline navigation. These serde types are
// part of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Outline Navigation Request data across the Document store outline navigation
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OutlineNavigationRequest {
    pub document_key: Option<String>,
    pub document_title: Option<String>,
    pub content: String,
    pub enabled: Option<bool>,
}

/// Carries Outline Navigation Item data across the Document store outline navigation backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OutlineNavigationItem {
    pub id: String,
    pub kind: String,
    pub level: usize,
    pub title: String,
    pub marker: String,
    pub line: usize,
    pub position: usize,
}

/// Carries Outline Navigation Response data across the Document store outline navigation
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OutlineNavigationResponse {
    pub document_key: Option<String>,
    pub document_title: String,
    pub enabled: bool,
    pub items: Vec<OutlineNavigationItem>,
}
