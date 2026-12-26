//! Shared attempt boundary. Only the workflow decides which request comes next.
use serde::{Deserialize, Serialize};
use std::{sync::Mutex, time::Instant};

/// Elapsed milliseconds on a monotonic timeline shared by previews and attempts.
pub trait Clock: Send + Sync {
    /// Returns elapsed time independently of changes to the wall clock.
    fn now_ms(&self) -> u64;
}

/// Production clock relative to the owning registry's creation.
pub struct MonotonicClock(Instant);
impl Default for MonotonicClock {
    fn default() -> Self {
        Self(Instant::now())
    }
}
/// Final admission uses the rendered messages even for a retry, repair, replay or fallback.
/// This deliberately has no access to credentials or a remote token-count endpoint.
pub fn attempt_budget(
    window: usize,
    messages: &[crate::models::ai_harness_assistant_chat::AssistantModelMessage],
    options: super::model_connection_profiles::ChatCompletionOptions,
) -> Result<crate::models::context::TokenBudget, String> {
    let budget =
        super::budget::rendered_budget(window, messages, options.output_class, options.max_tokens)?;
    budget.require_fit()?;
    Ok(budget)
}
impl Clock for MonotonicClock {
    fn now_ms(&self) -> u64 {
        self.0.elapsed().as_millis().try_into().unwrap_or(u64::MAX)
    }
}

/// The workflow supplies the complete identity before the provider can see it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttemptRequest {
    pub task_id: String,
    pub phase: String,
    pub section_id: Option<String>,
    pub attempt_index: u32,
    pub expected_request_digest: String,
}

/// Artificial frames may contain byte arrays to exercise fragmented UTF-8.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProviderEvent {
    pub elapsed_ms: u64,
    pub event: serde_json::Value,
}

/// The replay cursor only exposes consumption, never a look-ahead operation.
pub trait AttemptProvider {
    /// Let injected test providers inspect the final wire body in memory, outside telemetry.
    fn observe_request(&mut self, _body: &serde_json::Value) {}

    /// Return the matching attempt or an explicit fixture/transport failure.
    fn provide(&mut self, request: &AttemptRequest) -> Result<Vec<ProviderEvent>, String>;
}

/// Cancellation and admission serialize on the same lock, never held over I/O.
pub struct Admission {
    deadline_ms: u64,
    max_sends: u32,
    admitted: Mutex<Option<u32>>,
}
impl Admission {
    /// The absolute deadline is shared across child phases and any fallback.
    pub fn new(deadline_ms: u64, max_sends: u32) -> Self {
        Self { deadline_ms, max_sends, admitted: Mutex::new(Some(0)) }
    }
    /// Reserve one send immediately before dispatch. A failed send is still charged.
    pub fn admit(&self, now_ms: u64) -> Result<u32, String> {
        let mut guard = self.admitted.lock().map_err(|_| "cancelled")?;
        let count = guard.as_mut().ok_or("cancelled")?;
        if now_ms >= self.deadline_ms {
            return Err("deadline_exceeded".into());
        }
        if *count >= self.max_sends {
            return Err("attempt_limit".into());
        }
        *count += 1;
        Ok(*count)
    }
    /// A revoked operation can never admit another send.
    pub fn revoke(&self) {
        if let Ok(mut count) = self.admitted.lock() {
            *count = None;
        }
    }
}
