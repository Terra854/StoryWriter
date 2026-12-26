//! Validates runner consent and schedules bounded attempts without consulting future replies.
use super::{replay::ReplayCursor, step_store::RunStore};
use crate::models::{
    harness_execution::{AttemptOutcome, AttemptRecord, ExecutionMode, TaskRecord},
    stress_runner_long_form_generation::{
        LongFormGenerationRequest, LongFormGenerationScenario, RunnerExecution,
    },
};
use crate::services::ai_harness::{
    execution::{Admission, AttemptProvider, AttemptRequest, ProviderEvent},
    request_identity::fingerprint,
};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// Accept legacy requests as synthetic only. No supplied address implies consent.
pub fn validate(execution: Option<&RunnerExecution>) -> Result<ExecutionMode, String> {
    let Some(options) = execution else { return Ok(ExecutionMode::Synthetic) };
    if options.schema_version != 1 {
        return Err("unsupported_execution_schema".into());
    }
    if options.mode != ExecutionMode::Live
        && [
            &options.profile,
            &options.confirm_endpoint,
            &options.runtime_manifest,
            &options.model_file,
        ]
        .iter()
        .any(|field| field.is_some())
    {
        return Err("unexpected_live_options".into());
    }
    if options.interrupt_fixture.is_some() && options.mode != ExecutionMode::Replay {
        return Err("replay_interrupt_only".into());
    }
    if options.mode == ExecutionMode::Live {
        if [
            &options.profile,
            &options.confirm_endpoint,
            &options.runtime_manifest,
            &options.model_file,
        ]
        .iter()
        .any(|field| field.as_deref().is_none_or(|v| v.trim().is_empty()))
        {
            return Err("reference_identity_required".into());
        }
        if options.fixture.is_some() {
            return Err("invalid_live_fixture".into());
        }
        return Ok(options.mode);
    }
    if (options.mode == ExecutionMode::Replay)
        != options.fixture.as_deref().is_some_and(|s| !s.trim().is_empty())
    {
        return Err("replay_fixture_required_only_for_replay".into());
    }
    Ok(options.mode)
}

/// Resolve the chosen root once and reject link escapes before creating test artifacts.
pub fn output_root(path: &str) -> Result<PathBuf, String> {
    if path.trim().is_empty() {
        return Err("output_directory_required".into());
    }
    let root = Path::new(path.trim());
    fs::create_dir_all(root).map_err(|_| "output_directory_unavailable")?;
    let expected = fs::canonicalize(root).map_err(|_| "output_directory_unavailable")?;
    for name in ["runs", "fixtures", "reports", "evaluations"] {
        let dir = root.join(name);
        fs::create_dir_all(&dir).map_err(|_| "output_directory_unavailable")?;
        if !fs::canonicalize(&dir).is_ok_and(|p| p == expected.join(name)) {
            return Err("output_path_escape".into());
        }
    }
    Ok(std::path::absolute(root).map_err(|_| "output_directory_unavailable")?)
}

/// Execution state belongs to one run. It cannot leak into a different batch child.
pub struct Coordinator {
    pub mode: ExecutionMode,
    live: Option<super::live::LiveProvider>,
    pub tasks: Vec<TaskRecord>,
    pub reason: Option<String>,
    replay: Option<ReplayCursor>,
    pub options: Option<RunnerExecution>,
    pub store: Option<RunStore>,
    pause_after: Option<usize>,
    prior_attempts: u32,
    admission: Admission,
    elapsed_ms: u64,
}
impl Coordinator {
    /// Resolve a provider only after validating its mode and configuration.
    pub fn new(options: Option<&RunnerExecution>, targets: usize) -> Result<Self, String> {
        let mode = validate(options)?;
        let limit = (12 + 4 * targets.min(128)).min(128) as u32;
        if mode != ExecutionMode::Synthetic && targets > limit as usize {
            return Err("attempt_limit".into());
        }
        let live = if mode == ExecutionMode::Live {
            Some(super::live::LiveProvider::new(options.ok_or("missing_execution")?)?)
        } else {
            None
        };
        let replay = if mode == ExecutionMode::Replay {
            let path =
                options.and_then(|o| o.fixture.as_deref()).ok_or("replay_fixture_required")?;
            let data = fs::read_to_string(path).map_err(|_| "replay_fixture_unreadable")?;
            Some(ReplayCursor::parse(&data)?)
        } else {
            None
        };
        let pause_after = if let Some(path) = options.and_then(|o| o.interrupt_fixture.as_deref()) {
            let control: crate::models::stress_runner_batch::ReplayInterruption =
                serde_json::from_slice(
                    &fs::read(path).map_err(|_| "interrupt_fixture_unreadable")?,
                )
                .map_err(|_| "invalid_interrupt_fixture")?;
            if control.schema_version != 1
                || !(1..targets).contains(&control.after_committed_targets)
            {
                return Err("invalid_interrupt_boundary".into());
            }
            Some(control.after_committed_targets)
        } else {
            None
        };
        Ok(Self {
            mode,
            live,
            replay,
            options: options.cloned(),
            store: None,
            pause_after,
            prior_attempts: 0,
            tasks: vec![],
            reason: None,
            admission: Admission::new(1_800_000, limit),
            elapsed_ms: 0,
        })
    }

    /// Restore the durable cursor and accumulated limits before admitting any pending work.
    pub fn restore(&mut self, store: RunStore, retry: Option<&str>) -> Result<(), String> {
        self.elapsed_ms = store.state.elapsed_ms;
        for _ in 0..store.state.replay_cursor {
            self.admission.admit(self.elapsed_ms)?;
        }
        if let Some(replay) = self.replay.as_mut() {
            replay.restore(store.state.replay_cursor)?;
        }
        self.prior_attempts = store.check_retry(retry)?;
        for _ in 0..self.prior_attempts {
            self.admission.admit(self.elapsed_ms)?;
        }
        self.tasks = store.state.completed.iter().map(|t| t.task.clone()).collect();
        self.store = Some(store);
        Ok(())
    }

    /// Make the one-shot replay interruption observable only once the target is durable.
    pub fn commit(&mut self, id: &str, path: &str, words: usize) -> Result<bool, String> {
        if let Some(store) = &mut self.store {
            store.commit(self.tasks.last().ok_or("missing_task")?, id, path, words)?;
            if self.pause_after == Some(self.tasks.len()) {
                self.reason = Some("replay_interrupted".into());
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Capture only the provider’s public, sanitized identity and infrastructure counters.
    pub fn runtime(&self) -> serde_json::Value {
        self.live.as_ref().map_or(serde_json::Value::Null, |live| live.runtime())
    }

    /// Only synthetic runs execute the local prose generator. A failure has no fallback text.
    pub fn draft(
        &mut self,
        request: &LongFormGenerationRequest,
        scenario: &LongFormGenerationScenario,
        route: &str,
        chapter: usize,
        prompt: &str,
        synthetic: impl FnOnce() -> String,
    ) -> Result<Option<String>, String> {
        let task_id = format!("draft_chapter_{chapter:02}");
        let mut task = TaskRecord {
            task_id: task_id.clone(),
            section_id: Some(format!("chapter-{chapter}")),
            phase: "draft_chapters".into(),
            attempts: vec![],
            validated: false,
        };
        let mut content = None;
        if self.mode == ExecutionMode::Synthetic {
            content = Some(synthetic());
        } else {
            let digest = fingerprint(&(
                scenario,
                &request.model_profile,
                route,
                request.max_chapters,
                request.max_words,
                &task_id,
                prompt,
            ))?;
            // Only malformed structure permits a second attempt. EOF, cancellation and refusals stop.
            let prior = std::mem::take(&mut self.prior_attempts);
            for ordinal in 1..=prior {
                task.attempts.push(AttemptRecord {
                    ordinal,
                    elapsed_ms: 0,
                    trigger: "uncertain".into(),
                    outcome: AttemptOutcome::Unknown,
                    usage: Default::default(),
                });
            }
            for ordinal in prior + 1..=prior + 2 {
                let attempt = AttemptRequest {
                    task_id: task_id.clone(),
                    phase: task.phase.clone(),
                    section_id: task.section_id.clone(),
                    attempt_index: ordinal,
                    expected_request_digest: if ordinal == prior + 1 {
                        digest.clone()
                    } else {
                        fingerprint(&(&digest, "repair-structure-v1"))?
                    },
                };
                // Reserve a send and journal it only after local validation and identity checks.
                let intend = || -> Result<(), String> {
                    self.admission.admit(self.elapsed_ms)?;
                    if let Some(store) = &self.store {
                        store.intend(
                            &format!("{task_id}-{ordinal}"),
                            &attempt.expected_request_digest,
                        )?;
                    }
                    Ok(())
                };
                let result = if let Some(live) = &mut self.live {
                    // A preflight error has no inference attempt. Any failure after dispatch is an event.
                    let repair = format!(
                        "{prompt}
Correct the structure. Return only the requested JSON object."
                    );
                    live.provide_with_intent(
                        if ordinal == prior + 1 { prompt } else { &repair },
                        intend,
                    )
                } else {
                    intend()?;
                    self.replay.as_mut().ok_or("missing_provider")?.provide(&attempt)
                };
                let events = match result {
                    Ok(events) => events,
                    Err(reason) => {
                        self.reason = Some(if self.mode == ExecutionMode::Live {
                            match reason.as_str() {
                                "budget_exceeded" | "unsupported_format" | "attempt_limit"
                                | "deadline_exceeded" | "cancelled" => reason,
                                _ => "runtime_mismatch".into(),
                            }
                        } else {
                            reason
                        });
                        break;
                    }
                };
                let usage = events
                    .last()
                    .and_then(|e| e.event.get("usage"))
                    .and_then(|u| serde_json::from_value(u.clone()).ok())
                    .unwrap_or_default();
                let elapsed = events.last().map_or(0, |event| event.elapsed_ms);
                self.elapsed_ms = self.elapsed_ms.saturating_add(elapsed);
                let result = if self.elapsed_ms >= 1_800_000 {
                    Err((AttemptOutcome::Interrupted, "deadline_exceeded"))
                } else {
                    decode(&events)
                };
                let outcome = match result {
                    Ok(text) => {
                        content = Some(text);
                        self.reason = None;
                        AttemptOutcome::Complete
                    }
                    Err((outcome, reason)) => {
                        self.reason = Some(reason.into());
                        outcome
                    }
                };
                task.attempts.push(AttemptRecord {
                    ordinal,
                    elapsed_ms: elapsed,
                    trigger: if ordinal == 1 {
                        "initial"
                    } else if ordinal == prior + 1 {
                        "retry_uncertain"
                    } else {
                        "repair"
                    }
                    .into(),
                    outcome,
                    usage,
                });
                if self.reason.as_deref() != Some("invalid_structure") {
                    break;
                }
            }
        }
        task.validated = content.is_some();
        self.tasks.push(task);
        Ok(content)
    }

    /// Exhaustion and surplus are distinct from a model refusal or a user cancellation.
    pub fn finish(&mut self) {
        if self.reason.is_none() {
            if let Some(replay) = &self.replay {
                self.reason = replay.finish().err();
            }
        }
    }
}

/// Accumulate bytes before UTF-8 decoding. A syntactically complete fragment still needs an end.
fn decode(events: &[ProviderEvent]) -> Result<String, (AttemptOutcome, &'static str)> {
    use AttemptOutcome::*;
    let mut body = Vec::new();
    for (i, frame) in events.iter().enumerate() {
        let event = &frame.event;
        match event["kind"].as_str() {
            Some("frame") => {
                if let Some(text) = event["text"].as_str() {
                    body.extend_from_slice(text.as_bytes());
                } else if let Some(bytes) = event["bytes"].as_array() {
                    for byte in bytes {
                        body.push(
                            byte.as_u64()
                                .and_then(|n| u8::try_from(n).ok())
                                .ok_or((Failed, "invalid_frame"))?,
                        );
                    }
                } else {
                    return Err((Failed, "invalid_frame"));
                }
                if body.len() > 8 * 1024 * 1024 {
                    return Err((Failed, "response_too_large"));
                }
            }
            Some("end") if i + 1 == events.len() => {
                let value = serde_json::from_slice::<serde_json::Value>(&body)
                    .map_err(|_| (Failed, "invalid_structure"))?;
                return value["text"]
                    .as_str()
                    .filter(|s| !s.trim().is_empty())
                    .map(String::from)
                    .ok_or((Failed, "invalid_structure"));
            }
            Some("cancel" | "cancellation") => return Err((Cancelled, "cancelled")),
            Some("refusal" | "rejection") => return Err((Refused, "refused")),
            Some("length") => return Err((Truncated, "truncated")),
            Some("timeout" | "disconnect") => return Err((Interrupted, "interrupted")),
            _ => return Err((Unknown, "invalid_frame")),
        }
    }
    Err((Unknown, "missing_terminal"))
}
