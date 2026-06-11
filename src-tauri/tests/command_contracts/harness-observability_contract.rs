// Locks the Tauri command contract for Harness Observability and protects the payload shape
// consumed by the TypeScript frontend.
use std::path::Path;

use storytelling_ai_canvas_lib::cmd::stress_runner_harness_observability::build_harness_observability_report;
use storytelling_ai_canvas_lib::models::stress_runner_harness_observability::HarnessObservabilityReportRequest;

/// Checks that harness observability command exports trace and report artifacts.
#[test]
fn harness_observability_command_exports_trace_and_report_artifacts() {
    let output = tempfile::tempdir().expect("output dir");
    let report = build_harness_observability_report(HarnessObservabilityReportRequest {
        output_dir: output.path().to_string_lossy().to_string(),
        trace_path: None,
        include_samples: true,
    })
    .expect("observability report");

    assert_eq!(report.status, "ready");
    assert!(report.event_count >= 8);
    assert!(report.phase_counts.iter().any(|phase| phase.phase == "context_selection"));
    assert!(report.phase_counts.iter().any(|phase| phase.phase == "response_parsing"));
    assert!(report.trace_path.as_ref().is_some_and(|path| Path::new(path).exists()));
    assert!(report.report_path.as_ref().is_some_and(|path| Path::new(path).exists()));
}
