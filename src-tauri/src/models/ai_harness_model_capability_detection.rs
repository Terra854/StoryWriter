// Defines serialized Rust models for Ai harness model capability detection. These serde types
// are part of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use super::model_profile::ModelProfile;

/// Carries Detect Model Capabilities Request data across the Ai harness model capability
/// detection backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DetectModelCapabilitiesRequest {
    pub profile_id: String,
    #[serde(default)]
    pub mock_models_response: Option<String>,
    #[serde(default)]
    pub mock_chat_response: Option<String>,
}

/// Carries Structured Output Probe Result data across the Ai harness model capability
/// detection backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StructuredOutputProbeResult {
    pub valid_trials: usize,
    pub total_trials: usize,
    pub recovery_required: usize,
}

/// Carries Model Capability Report data across the Ai harness model capability detection
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModelCapabilityReport {
    pub model_profile_id: String,
    pub status: String,
    pub context_limit_observed: usize,
    pub structured_output: StructuredOutputProbeResult,
    pub structured_output_reliability: String,
    pub long_form_suitability: String,
    pub capability_notes: Vec<String>,
    pub warnings: Vec<String>,
    pub tested_at: String,
}

/// Carries Model Capability Detection Result data across the Ai harness model capability
/// detection backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ModelCapabilityDetectionResult {
    pub profiles: Vec<ModelProfile>,
    #[serde(default)]
    pub active_profile_id: Option<String>,
    #[serde(default)]
    pub active_profile: Option<ModelProfile>,
    pub capability_result: ModelCapabilityReport,
}
