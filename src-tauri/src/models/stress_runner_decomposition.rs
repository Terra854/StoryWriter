// Defines serialized Rust models for Stress runner decomposition. These serde types are part
// of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Stress Harness Phase Artifact data across the Stress runner decomposition backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct StressHarnessPhaseArtifact {
    pub phase_id: String,
    pub artifact_path: String,
    pub summary: String,
}

/// Carries Stress Harness Phase Trace data across the Stress runner decomposition backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct StressHarnessPhaseTrace {
    pub phase_id: String,
    pub phase_label: String,
    pub route_mode: String,
    pub status: String,
    #[serde(default)]
    pub elapsed_task_ms: u64,
    #[serde(default)]
    pub elapsed_overall_ms: u64,
    #[serde(default)]
    pub artifact_path: Option<String>,
    #[serde(default)]
    pub safe_resume_point: Option<String>,
    #[serde(default)]
    pub changed_dimension: Option<String>,
    #[serde(default)]
    pub summary: String,
}

/// Carries Stress Harness Aggregation Summary data across the Stress runner decomposition
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct StressHarnessAggregationSummary {
    #[serde(default)]
    pub finding_count: usize,
    #[serde(default)]
    pub high_count: usize,
    #[serde(default)]
    pub warning_count: usize,
    #[serde(default)]
    pub info_count: usize,
    #[serde(default)]
    pub duplicate_findings_removed: usize,
    #[serde(default)]
    pub summary: String,
}

/// Carries Stress Harness Resume Point data across the Stress runner decomposition backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct StressHarnessResumePoint {
    pub step_id: String,
    pub phase_id: String,
    pub artifact_path: String,
}
