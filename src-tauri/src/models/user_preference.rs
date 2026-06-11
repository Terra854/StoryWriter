// Defines serialized Rust models for User preference. These serde types are part of the JSON
// boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries User Preference data across the User preference backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UserPreference {
    pub theme: String,
    pub density: String,
    pub prose_font: String,
    pub panel_visibility: Vec<String>,
    pub ai_profile_id: Option<String>,
}
