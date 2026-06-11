// Exercises Harness Observability service behavior below the Tauri command layer.
use std::fs;

use storytelling_ai_canvas_lib::models::stress_runner_harness_observability::HarnessObservabilityReportRequest;
use storytelling_ai_canvas_lib::services::stress_runner::harness_observability::build_harness_observability_report;

/// Checks that service builds sample observability report with required phases.
#[test]
fn service_builds_sample_observability_report_with_required_phases() {
    let output = tempfile::tempdir().expect("output dir");
    let report = build_harness_observability_report(HarnessObservabilityReportRequest {
        output_dir: output.path().to_string_lossy().to_string(),
        trace_path: None,
        include_samples: true,
    })
    .expect("sample report");

    assert_eq!(report.status, "ready");
    assert_eq!(report.run_id, "sample-observability-run");
    assert!(report.workflows.iter().any(|workflow| workflow == "assistant_chat"));
    assert!(report.phase_counts.iter().any(|phase| phase.phase == "model_request"));
    assert!(report.phase_counts.iter().any(|phase| phase.phase == "quality_evaluation"));
    assert!(report.diagnostics.iter().any(|diagnostic| diagnostic.category == "response_recovery"));
}

/// Checks that service imports existing jsonl trace into normalized events.
#[test]
fn service_imports_existing_jsonl_trace_into_normalized_events() {
    let input = tempfile::tempdir().expect("input dir");
    let output = tempfile::tempdir().expect("output dir");
    let trace_path = input.path().join("trace.jsonl");
    fs::write(
        &trace_path,
        r#"{"id":"model-1","run_id":"manual-run","workflow":"assistant_chat","step":"model_request","status":"completed","summary":"Sent model request.","elapsed_ms":42}
{"step":"quality_evaluate","status":"completed","quality_score":4,"report_path":"reports/quality.json"}
"#,
    )
    .expect("trace fixture");

    let report = build_harness_observability_report(HarnessObservabilityReportRequest {
        output_dir: output.path().to_string_lossy().to_string(),
        trace_path: Some(trace_path.to_string_lossy().to_string()),
        include_samples: false,
    })
    .expect("imported report");

    assert_eq!(report.event_count, 2);
    assert_eq!(report.events[0].id, "model-1");
    assert_eq!(report.events[0].workflow, "assistant_chat");
    assert_eq!(report.events[0].phase, "model_request");
    assert_eq!(report.events[1].phase, "quality_evaluation");
    assert!(report
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.message.contains("context_selection")));
}

/// Checks that service marks failed trace events as high severity.
#[test]
fn service_marks_failed_trace_events_as_high_severity() {
    let input = tempfile::tempdir().expect("input dir");
    let trace_path = input.path().join("trace.jsonl");
    fs::write(
        &trace_path,
        r#"{"id":"timeout-1","run_id":"failed-run","workflow":"assistant_chat","step":"model_request","status":"failed","summary":"Model request timed out."}
"#,
    )
    .expect("trace fixture");

    let report = build_harness_observability_report(HarnessObservabilityReportRequest {
        output_dir: String::new(),
        trace_path: Some(trace_path.to_string_lossy().to_string()),
        include_samples: false,
    })
    .expect("failed report");

    assert_eq!(report.status, "warning");
    assert!(report.diagnostics.iter().any(|diagnostic| diagnostic.severity == "High"
        && diagnostic.event_id.as_deref() == Some("timeout-1")));
}
