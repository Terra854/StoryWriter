// Defines serialized Rust models for Harness. These serde types are part of the JSON boundary
// between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Harness Scenario data across the Harness backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HarnessScenario {
    pub id: String,
    pub title: String,
    pub genre: String,
    pub target_word_count: usize,
    pub model_profile_id: String,
}

/// Carries Harness Run data across the Harness backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HarnessRun {
    pub id: String,
    pub scenario_id: String,
    pub status: String,
    pub completed_steps: usize,
    pub total_steps: usize,
}
