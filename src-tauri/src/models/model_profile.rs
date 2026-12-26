// Defines serialized Rust models for Model profile. These serde types are part of the JSON
// boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Temperature Defaults data across the Model profile backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TemperatureDefaults {
    pub drafting: f32,
    pub editing: f32,
    pub analysis: f32,
}

/// Supplies safe default sampling temperatures for model profiles.
impl Default for TemperatureDefaults {
    /// Returns conservative defaults for model profile initialization.
    fn default() -> Self {
        Self { drafting: 0.8, editing: 0.45, analysis: 0.2 }
    }
}

/// Private runtime settings. A resolved key is used only to authorize the transport.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ModelProfile {
    pub id: String,
    pub name: String,
    pub model_service_address: String,
    pub model_name: String,
    pub request_mode: String,
    pub context_limit: usize,
    #[serde(default, skip_serializing)]
    pub api_key: Option<String>,
    #[serde(default)]
    pub temperature_defaults: TemperatureDefaults,
    #[serde(default)]
    pub decomposition_enabled: bool,
    // Legacy persisted setting retained so older app settings can be read.
    // New writes use `decomposition_enabled` for large-task decomposition.
    #[serde(default = "default_broad_rewrite_strategy")]
    pub broad_rewrite_strategy: String,
    #[serde(default = "default_true")]
    pub supports_json_response_format: bool,
    #[serde(default = "unknown")]
    pub structured_output_reliability: String,
    #[serde(default = "unknown")]
    pub long_form_suitability: String,
    #[serde(default)]
    pub capability_notes: Vec<String>,
    #[serde(default)]
    pub capability_warnings: Vec<String>,
    #[serde(default = "untested")]
    pub compatibility_status: String,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub updated_at: String,
    #[serde(default)]
    pub last_tested_at: Option<String>,
}

/// Implements the unknown operation for Model profile.
fn unknown() -> String {
    "unknown".to_string()
}

/// Implements the untested operation for Model profile.
fn untested() -> String {
    "untested".to_string()
}

/// Implements the default broad rewrite strategy operation for Model profile.
fn default_broad_rewrite_strategy() -> String {
    "full_document_markdown".to_string()
}

/// Implements the default true operation for Model profile.
fn default_true() -> bool {
    true
}

/// Settings and advisory evidence safe to return to a renderer. No credential reference crosses IPC.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PublicModelProfile {
    pub id: String,
    pub name: String,
    pub model_service_address: String,
    pub model_name: String,
    pub request_mode: String,
    pub context_limit: usize,
    pub temperature_defaults: TemperatureDefaults,
    pub decomposition_enabled: bool,
    pub broad_rewrite_strategy: String,
    pub supports_json_response_format: bool,
    pub structured_output_reliability: String,
    pub long_form_suitability: String,
    pub capability_notes: Vec<String>,
    pub capability_warnings: Vec<String>,
    pub compatibility_status: String,
    pub created_at: String,
    pub updated_at: String,
    pub last_tested_at: Option<String>,
    pub has_credential: bool,
    pub credential_storage: String,
}

impl PublicModelProfile {
    /// Deliberately project the allowlisted settings rather than cloning private fields into IPC.
    pub(crate) fn from_profile(profile: ModelProfile, storage: &str) -> Self {
        Self {
            id: profile.id,
            name: profile.name,
            model_service_address: profile.model_service_address,
            model_name: profile.model_name,
            request_mode: profile.request_mode,
            context_limit: profile.context_limit,
            temperature_defaults: profile.temperature_defaults,
            decomposition_enabled: profile.decomposition_enabled,
            broad_rewrite_strategy: profile.broad_rewrite_strategy,
            supports_json_response_format: profile.supports_json_response_format,
            structured_output_reliability: profile.structured_output_reliability,
            long_form_suitability: profile.long_form_suitability,
            capability_notes: profile.capability_notes,
            capability_warnings: profile.capability_warnings,
            compatibility_status: profile.compatibility_status,
            created_at: profile.created_at,
            updated_at: profile.updated_at,
            last_tested_at: profile.last_tested_at,
            has_credential: matches!(storage, "session" | "native"),
            credential_storage: storage.into(),
        }
    }
}
