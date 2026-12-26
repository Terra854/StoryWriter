// Implements stress-harness behavior for Harness observability. Runs write explicit artifacts
// and keep generated projects separate from normal author workflows.
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::{json, Value};

use crate::models::stress_runner_harness_observability::{
    HarnessObservabilityDiagnostic, HarnessObservabilityPhaseCount, HarnessObservabilityReport,
    HarnessObservabilityReportRequest, HarnessObservabilityTraceEvent,
};

/// Implements the build harness observability report operation for Harness observability.
pub fn build_harness_observability_report(
    request: HarnessObservabilityReportRequest,
) -> Result<HarnessObservabilityReport, String> {
    let mut warnings = Vec::new();
    let mut events = if let Some(trace_path) =
        request.trace_path.as_deref().map(str::trim).filter(|path| !path.is_empty())
    {
        read_trace_events(trace_path)?
    } else if request.include_samples {
        sample_trace_events()
    } else {
        warnings.push(
            "No trace path supplied and sample events were not requested; report has no events."
                .to_string(),
        );
        Vec::new()
    };

    if events.is_empty() && request.include_samples {
        warnings
            .push("Trace input had no events; sample events were used for coverage.".to_string());
        events = sample_trace_events();
    }

    let diagnostics = diagnostics_for_events(&events);
    let run_id = events
        .first()
        .map(|event| event.run_id.clone())
        .unwrap_or_else(|| "harness-observability".to_string());
    let workflows = events
        .iter()
        .map(|event| event.workflow.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let phase_counts = phase_counts(&events);
    let mut report = HarnessObservabilityReport {
        status: if diagnostics.iter().any(|diagnostic| diagnostic.severity == "High") {
            "warning".to_string()
        } else {
            "ready".to_string()
        },
        run_id,
        event_count: events.len(),
        workflows,
        phase_counts,
        events,
        diagnostics,
        trace_path: None,
        report_path: None,
        warnings,
    };

    if !request.output_dir.trim().is_empty() {
        let trace_path = output_trace_path(&request.output_dir);
        write_trace_jsonl(&trace_path, &report.events)?;
        report.trace_path = Some(path_string(&trace_path));

        let report_path = output_report_path(&request.output_dir);
        write_json_file(&report_path, &report)?;
        report.report_path = Some(path_string(&report_path));
        if let Some(path) = report.report_path.clone() {
            write_json_file(path, &report)?;
        }
    }

    Ok(report)
}

/// Implements the read trace events operation for Harness observability.
fn read_trace_events(trace_path: &str) -> Result<Vec<HarnessObservabilityTraceEvent>, String> {
    let contents = fs::read_to_string(trace_path).map_err(|error| error.to_string())?;
    let mut events = Vec::new();
    for (index, line) in contents.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let value: Value = serde_json::from_str(trimmed)
            .map_err(|error| format!("Trace line {} is not valid JSON: {error}", index + 1))?;
        events.push(event_from_value(index, value));
    }
    Ok(events)
}

/// Implements the event from value operation for Harness observability.
fn event_from_value(sequence: usize, value: Value) -> HarnessObservabilityTraceEvent {
    let step = string_field(&value, &["step", "event_type", "phase", "workflow"]).unwrap_or("workflow_step");
    let status = string_field(&value, &["status","outcome"]).unwrap_or("completed").to_lowercase();
    let phase = phase_for_step(step, &value);
    let artifact_path =
        string_field(&value, &["artifact_path", "report_path", "trace_path", "path"])
            .map(str::to_string);
    let run_id = string_field(&value, &["run_id"])
        .map(str::to_string)
        .or_else(|| {
            string_field(&value, &["scenario_id"]).map(|scenario| format!("trace-{scenario}"))
        })
        .unwrap_or_else(|| "trace-import".to_string());
    let diagnostic_tags = diagnostic_tags_for_value(&value);
    let workflow = string_field(&value, &["workflow"]).unwrap_or(step).to_string();
    HarnessObservabilityTraceEvent {
        id: string_field(&value, &["id", "trace_id"])
            .map(str::to_string)
            .unwrap_or_else(|| format!("trace-event-{:04}", sequence + 1)),
        run_id,
        sequence: sequence + 1,
        workflow,
        phase,
        status,
        summary: summary_for_value(step, &value),
        elapsed_ms: value.get("elapsed_ms").and_then(Value::as_u64),
        artifact_path,
        diagnostic_tags,
        metadata: value,
    }
}

/// Implements the sample trace events operation for Harness observability.
fn sample_trace_events() -> Vec<HarnessObservabilityTraceEvent> {
    vec![
        sample_event(
            1,
            "assistant_chat",
            "request_prepared",
            "completed",
            "Prepared assistant model request with active document and model profile.",
            json!({"model_profile":"local-test","instruction_template_id":"assistant-chat-v1"}),
        ),
        sample_event(
            2,
            "assistant_chat",
            "context_selection",
            "completed",
            "Selected active document, one pinned world entry, and catalog-only project context.",
            json!({"included":["active_document","world-entry:yuzuki"],"excluded":["world-entry:unrelated"]}),
        ),
        sample_event(
            3,
            "assistant_chat",
            "model_request",
            "completed",
            "Sent a structured assistant request to the selected model profile.",
            json!({"model_profile":"local-test","request_mode":"editing","timeout_seconds":120}),
        ),
        sample_event(
            4,
            "assistant_chat",
            "response_parsing",
            "recovered",
            "Recovered markdown-fenced JSON into the assistant response contract.",
            json!({"contract_id":"assistant-chat-response-v1","recovered":true}),
        ),
        sample_event(
            5,
            "assistant_chat",
            "retry",
            "completed",
            "Retried once after invalid staged edit target text.",
            json!({"attempt":2,"reason":"stage target mismatch"}),
        ),
        sample_event(
            6,
            "assistant_chat",
            "action_parsing",
            "completed",
            "Parsed one reviewable stage_manuscript_text action.",
            json!({"valid_actions":1,"unsupported_actions":0}),
        ),
        sample_event(
            7,
            "quality_evaluation",
            "quality_evaluation",
            "completed",
            "Recorded story-quality rubric score and findings.",
            json!({"overall_score":4.2,"finding_count":2}),
        ),
        sample_event(
            8,
            "stress_test",
            "report_output",
            "completed",
            "Wrote run report, compatibility report, and trace artifacts.",
            json!({"report_path":"reports/sample-run.json","trace_path":"runs/sample/trace.jsonl"}),
        ),
    ]
}

/// Implements the sample event operation for Harness observability.
fn sample_event(
    sequence: usize,
    workflow: &str,
    phase: &str,
    status: &str,
    summary: &str,
    metadata: Value,
) -> HarnessObservabilityTraceEvent {
    HarnessObservabilityTraceEvent {
        id: format!("sample-event-{sequence:02}"),
        run_id: "sample-observability-run".to_string(),
        sequence,
        workflow: workflow.to_string(),
        phase: phase.to_string(),
        status: status.to_string(),
        summary: summary.to_string(),
        elapsed_ms: Some(sequence as u64 * 125),
        artifact_path: metadata
            .get("report_path")
            .or_else(|| metadata.get("trace_path"))
            .and_then(Value::as_str)
            .map(ToString::to_string),
        diagnostic_tags: tags_for_phase(phase, status),
        metadata,
    }
}

/// Implements the diagnostics for events operation for Harness observability.
fn diagnostics_for_events(
    events: &[HarnessObservabilityTraceEvent],
) -> Vec<HarnessObservabilityDiagnostic> {
    let mut diagnostics = Vec::new();
    let phases = events.iter().map(|event| event.phase.as_str()).collect::<BTreeSet<_>>();
    for required in [
        "request_prepared",
        "context_selection",
        "model_request",
        "response_parsing",
        "action_parsing",
        "quality_evaluation",
        "report_output",
    ] {
        if !phases.contains(required) {
            diagnostics.push(diagnostic(
                "Warning",
                "coverage",
                &format!("Trace does not include `{required}` events."),
                None,
            ));
        }
    }

    for event in events {
        if matches!(event.status.as_str(), "failed" | "error" | "timeout") {
            diagnostics.push(diagnostic(
                "High",
                "failed_event",
                &format!("{} reported status `{}`.", event.workflow, event.status),
                Some(event.id.clone()),
            ));
        } else if matches!(event.status.as_str(), "recovered" | "retried")
            || matches!(event.phase.as_str(), "retry" | "response_recovery")
        {
            diagnostics.push(diagnostic(
                "Warning",
                "recovery",
                &format!("{} required recovery or retry diagnostics.", event.workflow),
                Some(event.id.clone()),
            ));
        }
        if event.phase == "response_parsing"
            && event.metadata.get("recovered").and_then(Value::as_bool).unwrap_or(false)
        {
            diagnostics.push(diagnostic(
                "Warning",
                "response_recovery",
                "Response parser recovered malformed model output.",
                Some(event.id.clone()),
            ));
        }
    }

    diagnostics
}

/// Implements the phase counts operation for Harness observability.
fn phase_counts(events: &[HarnessObservabilityTraceEvent]) -> Vec<HarnessObservabilityPhaseCount> {
    let mut counts = BTreeMap::<String, usize>::new();
    for event in events {
        *counts.entry(event.phase.clone()).or_insert(0) += 1;
    }
    counts
        .into_iter()
        .map(|(phase, count)| HarnessObservabilityPhaseCount { phase, count })
        .collect()
}

/// Implements the phase for step operation for Harness observability.
fn phase_for_step(step: &str, value: &Value) -> String {
    let normalized = normalize_key(step);
    if value.get("context_choice").is_some()
        || value.get("included").is_some()
        || normalized.contains("context")
    {
        "context_selection".to_string()
    } else if normalized.contains("quality") || value.get("quality_score").is_some() {
        "quality_evaluation".to_string()
    } else if normalized.contains("compatibility")
        || normalized.contains("report")
        || value.get("report_path").is_some()
    {
        "report_output".to_string()
    } else if normalized.contains("request_prepared") || normalized.contains("prepare_request") {
        "request_prepared".to_string()
    } else if normalized.contains("model_request") || normalized.contains("model") {
        "model_request".to_string()
    } else if normalized.contains("retry") {
        "retry".to_string()
    } else if normalized.contains("parse") || normalized.contains("response") {
        "response_parsing".to_string()
    } else if normalized.contains("action") {
        "action_parsing".to_string()
    } else {
        "request_prepared".to_string()
    }
}

/// Implements the summary for value operation for Harness observability.
fn summary_for_value(step: &str, value: &Value) -> String {
    string_field(value, &["summary", "message", "label"])
        .map(str::to_string)
        .unwrap_or_else(|| format!("Recorded `{step}` trace event."))
}

/// Implements the diagnostic tags for value operation for Harness observability.
fn diagnostic_tags_for_value(value: &Value) -> Vec<String> {
    let mut tags = Vec::new();
    if value.get("model_service_address").is_some() || value.get("model_profile").is_some() {
        tags.push("model_request".to_string());
    }
    if value.get("context_choice").is_some() {
        tags.push("context_selection".to_string());
    }
    if value.get("quality_score").is_some() {
        tags.push("quality_evaluation".to_string());
    }
    if value.get("report_path").is_some() {
        tags.push("artifact".to_string());
    }
    tags
}

/// Implements the tags for phase operation for Harness observability.
fn tags_for_phase(phase: &str, status: &str) -> Vec<String> {
    let mut tags = vec![phase.to_string()];
    if matches!(status, "recovered" | "retried") {
        tags.push("diagnostic".to_string());
    }
    tags
}

/// Implements the string field operation for Harness observability.
fn string_field<'a>(value: &'a Value, fields: &[&str]) -> Option<&'a str> {
    fields.iter().find_map(|field| {
        value.get(*field).and_then(Value::as_str).map(str::trim).filter(|text| !text.is_empty())
    })
}

/// Implements the normalize key operation for Harness observability.
fn normalize_key(value: &str) -> String {
    value.trim().to_lowercase().replace(['-', ' '], "_")
}

/// Implements the diagnostic operation for Harness observability.
fn diagnostic(
    severity: &str,
    category: &str,
    message: &str,
    event_id: Option<String>,
) -> HarnessObservabilityDiagnostic {
    HarnessObservabilityDiagnostic {
        severity: severity.to_string(),
        category: category.to_string(),
        message: message.to_string(),
        event_id,
    }
}

/// Implements the output trace path operation for Harness observability.
fn output_trace_path(output_dir: &str) -> PathBuf {
    Path::new(output_dir).join("runs").join("harness-observability").join("trace.jsonl")
}

/// Implements the output report path operation for Harness observability.
fn output_report_path(output_dir: &str) -> PathBuf {
    Path::new(output_dir).join("reports").join("harness-observability.json")
}

/// Implements the write trace jsonl operation for Harness observability.
fn write_trace_jsonl(
    path: impl AsRef<Path>,
    events: &[HarnessObservabilityTraceEvent],
) -> Result<(), String> {
    if let Some(parent) = path.as_ref().parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let mut file = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(path)
        .map_err(|error| error.to_string())?;
    for event in events {
        let line = serde_json::to_string(event).map_err(|error| error.to_string())?;
        writeln!(file, "{line}").map_err(|error| error.to_string())?;
    }
    Ok(())
}

/// Implements the write json file operation for Harness observability.
fn write_json_file(path: impl AsRef<Path>, value: &impl Serialize) -> Result<(), String> {
    if let Some(parent) = path.as_ref().parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let contents = serde_json::to_string_pretty(value).map_err(|error| error.to_string())?;
    fs::write(path, format!("{contents}\n")).map_err(|error| error.to_string())
}

/// Implements the path string operation for Harness observability.
fn path_string(path: impl AsRef<Path>) -> String {
    path.as_ref().to_string_lossy().to_string()
}
