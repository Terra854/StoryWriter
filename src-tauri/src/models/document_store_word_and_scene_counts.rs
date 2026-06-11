// Defines serialized Rust models for Document store word and scene counts. These serde types
// are part of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Word And Scene Counts Request data across the Document store word and scene counts
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WordAndSceneCountsRequest {
    pub content: String,
    pub cursor_offset: Option<usize>,
}

/// Carries Word And Scene Counts Response data across the Document store word and scene counts
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WordAndSceneCountsResponse {
    pub word_count: usize,
    pub scene_count: usize,
    pub line: usize,
    pub column: usize,
}
