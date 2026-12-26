// Implements stress-harness behavior for Step store. Runs write explicit artifacts and keep
// generated projects separate from normal author workflows.
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// Carries Durable Step data across the Step store backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DurableStep {
    pub id: String,
    pub status: String,
    pub completed_at: Option<String>,
    #[serde(default)]
    pub route_mode: Option<String>,
    #[serde(default)]
    pub artifact_path: Option<String>,
    #[serde(default)]
    pub safe_resume_point: Option<String>,
    #[serde(default)]
    pub summary: Option<String>,
}

/// Implements the write durable step operation for Step store.
pub fn write_durable_step(root: impl AsRef<Path>, step: &DurableStep) -> Result<String, String> {
    let path = durable_step_path(root, &step.id);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let contents = serde_json::to_string_pretty(step).map_err(|error| error.to_string())?;
    fs::write(&path, format!("{contents}\n")).map_err(|error| error.to_string())?;
    Ok(path.to_string_lossy().to_string())
}

/// Implements the read durable step operation for Step store.
pub fn read_durable_step(path: impl AsRef<Path>) -> Result<DurableStep, String> {
    let contents = fs::read_to_string(path).map_err(|error| error.to_string())?;
    serde_json::from_str(&contents).map_err(|error| error.to_string())
}

/// Implements the durable step path operation for Step store.
pub fn durable_step_path(root: impl AsRef<Path>, step_id: &str) -> PathBuf {
    root.as_ref().join("durable_steps").join(format!("{}.json", sanitize_step_id(step_id)))
}

/// Implements the sanitize step id operation for Step store.
fn sanitize_step_id(step_id: &str) -> String {
    let mut output = String::new();
    for character in step_id.chars() {
        if character.is_ascii_alphanumeric() || character == '-' || character == '_' {
            output.push(character);
        } else if !output.ends_with('-') {
            output.push('-');
        }
    }
    let trimmed = output.trim_matches('-');
    if trimmed.is_empty() {
        "step".to_string()
    } else {
        trimmed.to_string()
    }
}

use crate::models::{
    harness_execution::{ExecutionMode, TaskRecord},
    stress_runner_batch::{CommittedTarget, RunCheckpoint},
    stress_runner_long_form_generation::{
        LongFormGenerationRequest, LongFormGenerationScenario, RunnerExecution,
    },
};
use crate::services::ai_harness::request_identity::fingerprint;
use uuid::Uuid;

/// Keep the OS lock alive for the entire run. Exiting a crashed process releases its lock.
pub struct RunStore {
    _lock: fs::File,
    root: PathBuf,
    pub state: RunCheckpoint,
}

/// Publish either the previous complete file or the next complete file, even across crashes.
pub fn publish(path: &Path, value: &impl Serialize) -> Result<(), String> {
    let temp = path.with_extension(format!("{}.tmp", Uuid::new_v4()));
    let mut file = fs::File::create_new(&temp).map_err(|_| "checkpoint_write_failed")?;
    serde_json::to_writer_pretty(&mut file, value).map_err(|_| "checkpoint_write_failed")?;
    file.sync_all().map_err(|_| "checkpoint_sync_failed")?;
    drop(file);
    fs::rename(&temp, path).map_err(|_| "checkpoint_publication_failed")?;
    #[cfg(unix)]
    fs::File::open(path.parent().ok_or("invalid_directory")?)
        .and_then(|f| f.sync_all())
        .map_err(|_| "checkpoint_sync_failed")?;
    Ok(())
}

/// Journal records are create-only. A repeated send must never erase its original intent.
fn immutable(path: &Path, value: &impl Serialize) -> Result<(), String> {
    let mut file = fs::File::create_new(path).map_err(|_| "journal_conflict")?;
    serde_json::to_writer(&mut file, value).map_err(|_| "journal_write_failed")?;
    file.sync_all().map_err(|_| "journal_sync_failed".to_string())
}

/// Co-locate the lock with the checkpoint. Never accept a lock file selected from report input.
fn lock(root: &Path, new: bool) -> Result<fs::File, String> {
    let path = root.join("run.lock");
    let file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(new)
        .open(path)
        .map_err(|_| "missing_lock")?;
    file.try_lock().map_err(|_| "run_locked")?;
    Ok(file)
}

/// Treat absent fixture and empty text differently, and include simulated timing in the digest.
fn fixture_digest(execution: &RunnerExecution) -> Result<Option<String>, String> {
    execution
        .fixture
        .as_ref()
        .map(|path| fingerprint(&fs::read_to_string(path).map_err(|_| "fixture_changed")?))
        .transpose()
}

/// Operational timestamps are excluded from request fingerprints but must be checked for disk integrity.
fn integrity(state: &RunCheckpoint) -> Result<String, String> {
    let mut copy = state.clone();
    copy.integrity.clear();
    fingerprint(&serde_json::to_string(&copy).map_err(|_| "invalid_checkpoint")?)
}

/// Check every persisted path before opening it, including links to locations beyond the root.
pub fn confined(root: &Path, relative: &str) -> Result<PathBuf, String> {
    let relative =
        crate::services::project_store::path_safety::normalize_project_relative(relative)?;
    let full = root.join(&relative);
    let expected = fs::canonicalize(root).map_err(|_| "missing_root")?.join(relative);
    if fs::canonicalize(&full).map_err(|_| "missing_artifact")? != expected {
        return Err("artifact_path_escape".into());
    }
    Ok(full)
}

impl RunStore {
    /// Freeze the selected source, mode and settings before any dispatch. Never store the legacy address.
    pub fn start(
        root: &Path,
        run_id: &str,
        project: &str,
        request: &LongFormGenerationRequest,
        scenario: &LongFormGenerationScenario,
        execution: &RunnerExecution,
        total_targets: usize,
    ) -> Result<Self, String> {
        let mut execution = execution.clone();
        execution.interrupt_fixture = None;
        let mut request = request.clone();
        request.model_service_address.clear();
        let state = RunCheckpoint {
            schema_version: 1,
            run_id: run_id.into(),
            project_path: project.into(),
            request,
            fixture_digest: fixture_digest(&execution)?,
            runtime_digest: None,
            input_digest: fingerprint(&(
                scenario,
                super::prompt_library::chapter_revision()?,
                "evidence-1",
            ))?,
            execution,
            total_targets,
            completed: vec![],
            replay_cursor: 0,
            elapsed_ms: 0,
            integrity: String::new(),
        };
        let mut store = Self { _lock: lock(root, true)?, root: root.into(), state };
        store.save()?;
        Ok(store)
    }

    /// Reject corrupted state and incompatible provenance before attempting reconciliation.
    pub fn open(root: &Path, run_id: &str) -> Result<Self, String> {
        let guard = lock(root, false)?;
        let state: RunCheckpoint = serde_json::from_slice(
            &fs::read(confined(root, "checkpoint.json")?).map_err(|_| "missing_checkpoint")?,
        )
        .map_err(|_| "invalid_checkpoint")?;
        if state.schema_version != 1
            || state.run_id != run_id
            || integrity(&state)? != state.integrity
            || state.execution.mode == ExecutionMode::Synthetic
            || state.completed.len() > state.total_targets
            || state.fixture_digest != fixture_digest(&state.execution)?
        {
            return Err("incompatible_checkpoint".into());
        }
        Ok(Self { _lock: guard, root: root.into(), state })
    }

    /// Bind only stable settings and required identity, excluding usage and per-run timing counters.
    fn runtime_digest(&self, runtime: &serde_json::Value) -> Result<String, String> {
        let manifest =
            self.state.execution.runtime_manifest.as_deref().ok_or("missing_runtime_manifest")?;
        let contents = fs::read_to_string(manifest).map_err(|_| "runtime_manifest_unavailable")?;
        fingerprint(&(
            contents,
            &runtime["build_info"],
            &runtime["model_alias"],
            &runtime["revision"],
            &runtime["quantization"],
            &runtime["total_slots"],
            &runtime["effective_window"],
            &runtime["context_per_slot"],
            &runtime["profile_revision"],
            &runtime["settings"],
        ))
    }

    /// Record the verified reference before the first live dispatch.
    pub fn pin_runtime(&mut self, runtime: &serde_json::Value) -> Result<(), String> {
        if self.state.execution.mode == ExecutionMode::Live {
            self.state.runtime_digest = Some(self.runtime_digest(runtime)?);
            self.save()?;
        }
        Ok(())
    }

    /// A changed service, selected manifest or profile must start a separate run.
    pub fn verify_runtime(&self, runtime: &serde_json::Value) -> Result<(), String> {
        if self.state.execution.mode == ExecutionMode::Live
            && self.state.runtime_digest.as_ref() != Some(&self.runtime_digest(runtime)?)
        {
            return Err("runtime_mismatch".into());
        }
        Ok(())
    }

    /// Verify the original input rather than trusting labels in a report or a changed profile.
    pub fn check_inputs(
        &self,
        scenario: &LongFormGenerationScenario,
        count: usize,
    ) -> Result<(), String> {
        if self.state.total_targets != count
            || self.state.input_digest
                != fingerprint(&(
                    scenario,
                    super::prompt_library::chapter_revision()?,
                    "evidence-1",
                ))?
        {
            return Err("incompatible_input".into());
        }
        Ok(())
    }

    /// A durable send intent without a committed live result requires an explicit named decision.
    pub fn intend(&self, id: &str, digest: &str) -> Result<(), String> {
        let path = self.root.join(format!("intent-{id}.json"));
        if self.state.execution.mode == ExecutionMode::Replay && path.exists() {
            let prior: String =
                serde_json::from_slice(&fs::read(path).map_err(|_| "missing_intent")?)
                    .map_err(|_| "invalid_intent")?;
            if prior != digest {
                return Err("incompatible_intent".into());
            }
            return Ok(());
        }
        immutable(&path, &digest)
    }

    /// List only the unresolved attempt in the next planned logical task.
    pub fn uncertain(&self) -> Option<String> {
        if self.state.execution.mode != ExecutionMode::Live {
            return None;
        }
        let next = self.state.completed.len() + 1;
        (1..=128)
            .rev()
            .map(|i| format!("draft_chapter_{next:02}-{i}"))
            .find(|id| self.root.join(format!("intent-{id}.json")).exists())
    }

    /// Reject both missing approval and a stale decision naming an unrelated attempt.
    pub fn check_retry(&self, retry: Option<&str>) -> Result<u32, String> {
        if let Some(attempt) = self.uncertain() {
            if retry != Some(attempt.as_str()) {
                return Err(format!("uncertain_send:{attempt}"));
            }
            return attempt
                .rsplit_once('-')
                .and_then(|(_, n)| n.parse().ok())
                .ok_or_else(|| "invalid_attempt".to_string());
        }
        if retry.is_some() {
            return Err("unexpected_retry".into());
        }
        Ok(0)
    }

    /// Include every prior attempt in the receipt. An edited or missing intent invalidates recovery.
    fn intent_digest(&self, task: &TaskRecord) -> Result<String, String> {
        let mut entries = Vec::new();
        for (index, attempt) in task.attempts.iter().enumerate() {
            if attempt.ordinal as usize != index + 1 {
                return Err("invalid_attempt_order".into());
            }
            let file = format!("intent-{}-{}.json", task.task_id, attempt.ordinal);
            let intent = fs::read(confined(&self.root, &file)?).map_err(|_| "missing_intent")?;
            let digest: String = serde_json::from_slice(&intent).map_err(|_| "invalid_intent")?;
            if digest.is_empty() {
                return Err("invalid_intent".into());
            }
            entries.push(digest);
        }
        fingerprint(&entries)
    }

    /// Immutable receipt is durable before advancing the cursor. The body already lives in the fixture.
    pub fn commit(
        &mut self,
        task: &TaskRecord,
        document_id: &str,
        relative_path: &str,
        word_count: usize,
    ) -> Result<(), String> {
        let path = confined(Path::new(&self.state.project_path), relative_path)?;
        let file = fs::OpenOptions::new().write(true).open(&path).map_err(|_| "missing_output")?;
        file.sync_all().map_err(|_| "output_not_durable")?;
        let digest = fingerprint(&fs::read_to_string(path).map_err(|_| "missing_output")?)?;
        let target = CommittedTarget {
            task: task.clone(),
            intent_digest: self.intent_digest(task)?,
            document_id: document_id.into(),
            relative_path: relative_path.into(),
            digest,
            word_count,
        };
        immutable(
            &self.root.join(format!("target-{}.json", self.state.completed.len() + 1)),
            &target,
        )?;
        self.advance(target);
        self.save()
    }

    /// Check every published receipt and recover any durable result left just before cursor publication.
    pub fn reconcile(&mut self) -> Result<(), String> {
        let mut offset = 0;
        let mut elapsed = 0u64;
        for index in 1..=self.state.total_targets {
            let name = format!("target-{index}.json");
            if index > self.state.completed.len() && !self.root.join(&name).exists() {
                break;
            }
            let target: CommittedTarget = serde_json::from_slice(
                &fs::read(confined(&self.root, &name)?).map_err(|_| "missing_receipt")?,
            )
            .map_err(|_| "invalid_receipt")?;
            if target.task.task_id != format!("draft_chapter_{index:02}")
                || !target.task.validated
                || self.intent_digest(&target.task)? != target.intent_digest
                || target.relative_path
                    != format!("stories/story-main/manuscript/{}.md", target.document_id)
            {
                return Err("invalid_receipt".into());
            }
            let path = confined(Path::new(&self.state.project_path), &target.relative_path)?;
            if fingerprint(&fs::read_to_string(path).map_err(|_| "missing_output")?)?
                != target.digest
            {
                return Err("modified_output".into());
            }
            if let Some(expected) = self.state.completed.get(index - 1) {
                if expected != &target {
                    return Err("changed_receipt".into());
                }
            } else {
                self.advance(target.clone());
            }
            offset += target.task.attempts.len();
            for a in &target.task.attempts {
                elapsed = elapsed.saturating_add(a.elapsed_ms);
            }
        }
        if elapsed != self.state.elapsed_ms || offset != self.state.replay_cursor {
            return Err("invalid_replay_cursor".into());
        }
        Ok(())
    }

    /// Reconstruct only scheduling state. No provider call occurs for a committed result.
    fn advance(&mut self, target: CommittedTarget) {
        self.state.replay_cursor += target.task.attempts.len();
        for a in &target.task.attempts {
            self.state.elapsed_ms = self.state.elapsed_ms.saturating_add(a.elapsed_ms);
        }
        self.state.completed.push(target);
    }

    /// Publish a checkpoint with an integrity check covering the request and all committed task identities.
    fn save(&mut self) -> Result<(), String> {
        self.state.integrity = integrity(&self.state)?;
        publish(&self.root.join("checkpoint.json"), &self.state)
    }
}
