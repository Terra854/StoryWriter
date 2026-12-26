//! Derive runner counts from logical tasks, separating recorded replies from actual sends.
use crate::models::{
    harness_execution::{AttemptOutcome, ExecutionMode, TaskRecord},
    stress_runner_long_form_generation::{LongFormGenerationResult, RunTotals, StructuredRates},
};
use serde_json::json;
use std::{fs, io::Write, path::Path};

/// Only nonempty denominators produce percentages. Recovered success never counts as strict.
fn rates(attempted: usize, strict: usize, recovered: usize) -> StructuredRates {
    let fraction = |n: usize| (attempted > 0).then(|| n as f32 / attempted as f32);
    StructuredRates {
        attempted_tasks: attempted,
        strict,
        recovered,
        failed: attempted - strict - recovered,
        first_pass_rate: fraction(strict),
        recovered_rate: fraction(recovered),
        final_rate: fraction(strict + recovered),
    }
}

/// A synthetic task can complete without any service attempts or structured evidence.
pub fn account(mode: ExecutionMode, requested: usize, tasks: &[TaskRecord]) -> RunTotals {
    let mut result = RunTotals { requested_tasks: requested, ..Default::default() };
    let (mut attempted, mut strict, mut recovered) = (0, 0, 0);
    let mut usage_in = Some(0u64);
    let mut usage_out = Some(0u64);
    for task in tasks {
        if task.validated {
            result.completed_tasks += 1;
        } else if task.attempts.last().is_some_and(|a| a.outcome == AttemptOutcome::Cancelled) {
            result.cancelled_tasks += 1;
        } else {
            result.failed_tasks += 1;
        }
        if task.attempts.iter().all(|a| a.trigger == "uncertain") {
            continue;
        }
        attempted += 1;
        if task.validated {
            if task.attempts.len() == 1 && task.attempts[0].trigger == "initial" {
                strict += 1;
            } else {
                recovered += 1;
            }
        }
        for attempt in &task.attempts {
            // A durable intent consumes admission budget, but proves neither a send nor usage.
            if attempt.trigger == "uncertain" {
                usage_in = None;
                usage_out = None;
                continue;
            }
            match mode {
                ExecutionMode::Replay => result.recorded_replies += 1,
                ExecutionMode::Live => result.live_calls += 1,
                _ => {}
            }
            result.retries += usize::from(attempt.ordinal > 1);
            result.repair_requests += usize::from(attempt.trigger == "repair");
            result.elapsed_ms = result.elapsed_ms.saturating_add(attempt.elapsed_ms);
            usage_in = usage_in.zip(attempt.usage.input_tokens).map(|(a, b)| a.saturating_add(b));
            usage_out =
                usage_out.zip(attempt.usage.output_tokens).map(|(a, b)| a.saturating_add(b));
        }
    }
    if attempted > 0 {
        result.usage.input_tokens = usage_in;
        result.usage.output_tokens = usage_out;
    }
    result.skipped_tasks = requested.saturating_sub(tasks.len());
    set_rates(&mut result, mode, rates(attempted, strict, recovered));
    result
}

/// A recorded response rate must never populate the live model success field.
fn set_rates(totals: &mut RunTotals, mode: ExecutionMode, rates: StructuredRates) {
    match mode {
        ExecutionMode::Live => {
            totals.model_success_rate = rates.final_rate;
            totals.live_structured = Some(rates);
        }
        ExecutionMode::Replay => totals.replay_structured = Some(rates),
        ExecutionMode::Synthetic => {}
    }
}

/// Batch membership is mode-bound by the coordinator. Sum eligible counts before division.
pub fn aggregate(mode: ExecutionMode, runs: &[RunTotals]) -> RunTotals {
    let mut result = RunTotals::default();
    let (mut attempted, mut strict, mut recovered) = (0, 0, 0);
    for run in runs {
        result.requested_tasks += run.requested_tasks;
        result.completed_tasks += run.completed_tasks;
        result.failed_tasks += run.failed_tasks;
        result.cancelled_tasks += run.cancelled_tasks;
        result.skipped_tasks += run.skipped_tasks;
        result.live_calls += run.live_calls;
        result.recorded_replies += run.recorded_replies;
        result.retries += run.retries;
        result.repair_requests += run.repair_requests;
        result.elapsed_ms = result.elapsed_ms.saturating_add(run.elapsed_ms);
        result.preflight_contacts += run.preflight_contacts;
        result.counting_contacts += run.counting_contacts;
        if let Some(evidence) = match mode {
            ExecutionMode::Live => &run.live_structured,
            ExecutionMode::Replay => &run.replay_structured,
            ExecutionMode::Synthetic => &None,
        } {
            attempted += evidence.attempted_tasks;
            strict += evidence.strict;
            recovered += evidence.recovered;
        }
    }
    if !runs.is_empty() {
        result.usage.input_tokens = runs.iter().map(|r| r.usage.input_tokens).sum();
        result.usage.output_tokens = runs.iter().map(|r| r.usage.output_tokens).sum();
    }
    set_rates(&mut result, mode, rates(attempted, strict, recovered));
    result
}

/// Publish a sequenced, content-free trace. Preserve legacy workflow steps for existing readers.
pub fn record_attempts(path: &Path, result: &LongFormGenerationResult) -> Result<(), String> {
    let mut rows = fs::read_to_string(path)
        .map_err(|_| "trace_read_failed")?
        .lines()
        .map(serde_json::from_str::<serde_json::Value>)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| "trace_invalid")?;
    // Rebuild derived attempt events from the full journal on continuation.
    rows.retain(|row| row.get("event_type").is_none() || row["event_type"] == "workflow");
    for task in &result.tasks {
        let event = |kind: &str, ordinal: Option<u32>| {
            json!({"event_type":kind,"task_id":task.task_id,"phase":task.phase,
            "section_id":task.section_id,"attempt_id":ordinal.map(|n|format!("{}-{n}",task.task_id))})
        };
        rows.push(event("plan", None));
        for attempt in &task.attempts {
            if attempt.trigger == "uncertain" {
                rows.push(event("dispatch_intent", Some(attempt.ordinal)));
                rows.push(event("uncertain", Some(attempt.ordinal)));
                continue;
            }
            for kind in [
                "dispatch_intent",
                if result.mode == Some(ExecutionMode::Live) { "send" } else { "replay" },
                "receipt",
                "validation",
            ] {
                // A disconnect or cancellation offers no evidence of a complete provider response.
                if kind == "receipt"
                    && matches!(
                        attempt.outcome,
                        AttemptOutcome::Interrupted
                            | AttemptOutcome::Unknown
                            | AttemptOutcome::Cancelled
                    )
                {
                    continue;
                }
                let mut row = event(kind, Some(attempt.ordinal));
                if kind == "validation" {
                    row["outcome"] = json!(attempt.outcome);
                    row["elapsed_ms"] = json!(attempt.elapsed_ms);
                    row["trigger"] = json!(attempt.trigger);
                    row["usage"] = json!(attempt.usage);
                }
                rows.push(row);
            }
        }
        if task.validated {
            rows.push(event("commit", None));
        }
    }
    rows.push(json!({"event_type":"terminal","status":result.status,"reason":result.reason}));
    let mut stream = fs::File::create(path).map_err(|_| "trace_write_failed")?;
    for (index, row) in rows.iter_mut().enumerate() {
        row["schema_version"] = json!(1);
        row["run_id"] = json!(result.run_id);
        row["mode"] = json!(result.mode);
        row["sequence"] = json!(index + 1);
        if row.get("event_type").is_none() {
            row["event_type"] = json!("workflow");
        }
        writeln!(stream, "{row}").map_err(|_| "trace_write_failed")?;
    }
    Ok(())
}
