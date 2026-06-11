// Defines serialized Rust models for Stress runner harness observability. These serde types
// are part of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Carries Harness Observability Report Request data across the Stress runner harness
/// observability backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HarnessObservabilityReportRequest {
    pub output_dir: String,
    #[serde(default)]
    pub trace_path: Option<String>,
    pub include_samples: bool,
}

/// Carries Harness Observability Trace Event data across the Stress runner harness
/// observability backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HarnessObservabilityTraceEvent {
    pub id: String,
    pub run_id: String,
    pub sequence: usize,
    pub workflow: String,
    pub phase: String,
    pub status: String,
    pub summary: String,
    #[serde(default)]
    pub elapsed_ms: Option<u64>,
    #[serde(default)]
    pub artifact_path: Option<String>,
    #[serde(default)]
    pub diagnostic_tags: Vec<String>,
    pub metadata: Value,
}

/// Carries Harness Observability Phase Count data across the Stress runner harness
/// observability backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HarnessObservabilityPhaseCount {
    pub phase: String,
    pub count: usize,
}

/// Carries Harness Observability Diagnostic data across the Stress runner harness
/// observability backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HarnessObservabilityDiagnostic {
    pub severity: String,
    pub category: String,
    pub message: String,
    #[serde(default)]
    pub event_id: Option<String>,
}

/// Carries Harness Observability Report data across the Stress runner harness observability
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HarnessObservabilityReport {
    pub status: String,
    pub run_id: String,
    pub event_count: usize,
    pub workflows: Vec<String>,
    pub phase_counts: Vec<HarnessObservabilityPhaseCount>,
    pub events: Vec<HarnessObservabilityTraceEvent>,
    pub diagnostics: Vec<HarnessObservabilityDiagnostic>,
    #[serde(default)]
    pub trace_path: Option<String>,
    #[serde(default)]
    pub report_path: Option<String>,
    pub warnings: Vec<String>,
}
