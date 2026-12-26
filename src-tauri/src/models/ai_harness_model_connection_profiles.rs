// Defines serialized Rust models for Ai harness model connection profiles. These serde types
// are part of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use super::model_profile::{PublicModelProfile, TemperatureDefaults};

/// Carries List Model Profiles Request data across the Ai harness model connection profiles
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ListModelProfilesRequest {}

/// Carries Model Profile Draft data across the Ai harness model connection profiles backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ModelProfileDraft {
    #[serde(default)]
    pub id: Option<String>,
    pub name: String,
    pub model_service_address: String,
    pub model_name: String,
    pub request_mode: String,
    pub context_limit: usize,
    #[serde(default)]
    pub api_key: Option<String>,
    #[serde(default)]
    pub temperature_defaults: TemperatureDefaults,
    #[serde(default)]
    pub decomposition_enabled: bool,
    // Legacy request field accepted so older callers can still enable decomposition.
    // New clients should use `decomposition_enabled` for large-task decomposition.
    #[serde(default = "default_broad_rewrite_strategy")]
    pub broad_rewrite_strategy: String,
    #[serde(default = "default_true")]
    pub supports_json_response_format: bool,
}

/// Implements the default broad rewrite strategy operation for Ai harness model connection
/// profiles.
fn default_broad_rewrite_strategy() -> String {
    "full_document_markdown".to_string()
}

/// Implements the default true operation for Ai harness model connection profiles.
fn default_true() -> bool {
    true
}

/// Carries Save Model Profile Request data across the Ai harness model connection profiles
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SaveModelProfileRequest {
    pub profile: ModelProfileDraft,
    #[serde(default)]
    pub make_active: bool,
}

/// Carries Set Active Model Profile Request data across the Ai harness model connection
/// profiles backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SetActiveModelProfileRequest {
    pub profile_id: String,
}

/// Carries Delete Model Profile Request data across the Ai harness model connection profiles
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DeleteModelProfileRequest {
    pub profile_id: String,
}

/// Carries Test Model Profile Request data across the Ai harness model connection profiles
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TestModelProfileRequest {
    #[serde(default)]
    pub profile_id: Option<String>,
    #[serde(default)]
    pub profile: Option<ModelProfileDraft>,
    #[serde(default)]
    pub mock_response: Option<String>,
}

/// Carries Model Profile Test Result data across the Ai harness model connection profiles
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModelProfileTestResult {
    pub profile_id: String,
    pub status: String,
    pub message: String,
    pub tested_at: String,
    pub model_count: usize,
    pub warnings: Vec<String>,
}

/// Carries Model Profiles Result data across the Ai harness model connection profiles backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ModelProfilesResult {
    pub profiles: Vec<PublicModelProfile>,
    #[serde(default)]
    pub active_profile_id: Option<String>,
    #[serde(default)]
    pub active_profile: Option<PublicModelProfile>,
    #[serde(default)]
    pub test_result: Option<ModelProfileTestResult>,
}
