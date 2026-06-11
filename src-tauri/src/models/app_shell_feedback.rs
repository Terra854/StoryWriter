// Defines serialized Rust models for App shell feedback. These serde types are part of the
// JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Feedback Event Request data across the App shell feedback backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FeedbackEventRequest {
    pub message: String,
    #[serde(default)]
    pub tone: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub recovery: Vec<String>,
    #[serde(default, alias = "ttlMs")]
    pub ttl_ms: Option<u64>,
}

/// Carries Feedback Toast data across the App shell feedback backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FeedbackToast {
    pub id: String,
    pub message: String,
    pub tone: String,
    pub icon: Option<String>,
    pub recovery: Vec<String>,
    pub ttl_ms: u64,
}

/// Carries Feedback Event Response data across the App shell feedback backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FeedbackEventResponse {
    pub toast: FeedbackToast,
    pub aria_live: String,
}
