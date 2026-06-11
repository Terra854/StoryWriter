// Exercises the Harness Observability CLI entrypoint and its durable report output.
use std::path::Path;

use storytelling_ai_canvas_lib::harness_cli::harness_observability::build_harness_observability_report_cli;
use storytelling_ai_canvas_lib::models::stress_runner_harness_observability::HarnessObservabilityReportRequest;

/// Checks that cli entrypoint writes harness observability report.
#[test]
fn cli_entrypoint_writes_harness_observability_report() {
    let output = tempfile::tempdir().expect("output dir");
    let report = build_harness_observability_report_cli(HarnessObservabilityReportRequest {
        output_dir: output.path().to_string_lossy().to_string(),
        trace_path: None,
        include_samples: true,
    })
    .expect("cli report");

    assert_eq!(report.status, "ready");
    assert!(report.report_path.as_ref().is_some_and(|path| Path::new(path).exists()));
    assert!(report.trace_path.as_ref().is_some_and(|path| Path::new(path).exists()));
}
