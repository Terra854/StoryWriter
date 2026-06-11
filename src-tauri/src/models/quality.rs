// Defines serialized Rust models for Quality. These serde types are part of the JSON boundary
// between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Quality Evaluation data across the Quality backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct QualityEvaluation {
    pub id: String,
    pub run_id: String,
    pub rubric_version: String,
    pub findings: Vec<String>,
}

/// Carries Regression Record data across the Quality backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RegressionRecord {
    pub id: String,
    pub baseline_run_id: String,
    pub candidate_run_id: String,
    pub summary: String,
}
