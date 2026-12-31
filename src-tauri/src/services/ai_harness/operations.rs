//! Own the admission, cancellation and event lifetime of one author-approved operation.
//! No network future or file access runs under an operation or registry lock.
use super::{
    disclosure,
    execution::{Admission, Clock},
};
use crate::models::ai_harness_assistant_chat::AssistantChatProgressEvent;
use serde::Serialize;
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    future::Future,
    sync::{Arc, LazyLock, Mutex},
    time::Duration,
};
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

mod server_slot;
pub(crate) use server_slot::reserve_server;

/// Use the preview clock's epoch so first-disclosure expiry survives slow preflight.
struct PreviewClock;
impl Clock for PreviewClock {
    fn now_ms(&self) -> u64 {
        disclosure::now_ms()
    }
}

/// One process-wide owner table, partitioned by the originating Tauri window.
pub static REGISTRY: LazyLock<Registry> = LazyLock::new(|| Registry::new(Arc::new(PreviewClock)));

/// Expired preview tickets cannot start new work after this tombstone has elapsed.
const RETAIN_MS: u64 = 300_000;

/// Never accept an owner label claimed by the renderer.
#[derive(Clone)]
pub struct OperationOwner {
    pub operation_id: Uuid,
    pub window: String,
    pub session_id: String,
    pub target_id: String,
}

/// Sequence numbers are assigned before the window-specific event is dispatched.
#[derive(Clone, Serialize)]
pub struct OperationEvent {
    pub operation_id: Uuid,
    pub session_id: String,
    pub target_id: String,
    pub sequence: u64,
    pub phase: String,
    pub kind: String,
    pub payload: Value,
}

/// The registry retains only a short reference to terminal operations to reject late starts.
#[derive(Default)]
struct Entries {
    runs: HashMap<Uuid, Arc<Operation>>,
    cancelled: HashMap<(String, Uuid), u64>,
    preparing: HashMap<(String, Uuid), CancellationToken>,
}

/// Keep a window-visible reservation across blocking revalidation and the handoff to register.
pub(crate) struct Preflight<'a> {
    registry: &'a Registry,
    key: (String, Uuid),
    token: CancellationToken,
}

impl Preflight<'_> {
    /// Blocking workers have no inherited task locals. Install the cancellation checkpoint here.
    pub(crate) fn inspect<T>(&self, work: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
        PREFLIGHT.sync_scope(self.token.clone(), || {
            checkpoint()?;
            let result = work();
            checkpoint()?;
            result
        })
    }
}

impl Drop for Preflight<'_> {
    fn drop(&mut self) {
        if let Ok(mut entries) = self.registry.entries.lock() {
            entries.preparing.remove(&self.key);
        }
    }
}

/// A fresh registry with an injected clock isolates concurrent tests from desktop sessions.
pub struct Registry {
    clock: Arc<dyn Clock>,
    entries: Mutex<Entries>,
}
impl Registry {
    /// Reserve before consuming a ticket, even if the blocking pool has not started work.
    pub(crate) fn preflight(&self, window: &str, operation: &str) -> Result<Preflight<'_>, String> {
        let id = Uuid::parse_str(operation).map_err(|_| "invalid_operation")?;
        let key = (window.to_owned(), id);
        let mut entries = self.entries.lock().map_err(|_| "cancelled")?;
        self.sweep(&mut entries);
        if entries.cancelled.contains_key(&key) {
            return Err("cancelled".into());
        }
        if entries.preparing.contains_key(&key) || entries.runs.contains_key(&id) {
            return Err("preview_invalid".into());
        }
        let token = CancellationToken::new();
        entries.preparing.insert(key.clone(), token.clone());
        Ok(Preflight { registry: self, key, token })
    }

    /// Initialize an isolated registry on a single monotonic timeline.
    pub fn new(clock: Arc<dyn Clock>) -> Self {
        Self { clock, entries: Mutex::default() }
    }

    /// Evict old decisions without releasing admission for any unexpired preview.
    fn sweep(&self, entries: &mut Entries) {
        let now = self.clock.now_ms();
        entries.cancelled.retain(|_, until| now < *until);
        entries.runs.retain(|_, run| {
            run.state.lock().is_ok_and(|state| state.keep_until.is_none_or(|until| now < until))
        });
    }

    /// Reserve an identity before any asynchronous operation, including a counting call.
    pub fn register(
        &self,
        owner: OperationOwner,
        expires_ms: u64,
        section_targets: usize,
        emit: impl Fn(OperationEvent) + Send + Sync + 'static,
    ) -> Result<Arc<Operation>, String> {
        let now = self.clock.now_ms();
        if now >= expires_ms {
            return Err("preview_expired".into());
        }
        if section_targets > 128 {
            return Err("attempt_limit".into());
        }
        let deadline_ms =
            now.saturating_add(if section_targets == 0 { 600_000 } else { 1_800_000 });
        let max_sends = (12 + 4 * section_targets as u32).min(128);
        let mut entries = self.entries.lock().map_err(|_| "cancelled")?;
        self.sweep(&mut entries);
        let key = (owner.window.clone(), owner.operation_id);
        if entries.cancelled.contains_key(&key)
            || entries.preparing.get(&key).is_some_and(CancellationToken::is_cancelled)
        {
            return Err("cancelled".to_owned());
        }
        if entries.runs.contains_key(&owner.operation_id) {
            return Err("preview_invalid".into());
        }
        let run = Arc::new(Operation {
            owner,
            clock: self.clock.clone(),
            expires_ms,
            deadline_ms,
            admission: Admission::new(deadline_ms, max_sends),
            cancelled: CancellationToken::new(),
            state: Mutex::new(State { sink: Some(Box::new(emit)), ..State::default() }),
        });
        entries.runs.insert(run.owner.operation_id, run.clone());
        drop(entries);
        run.publish("started", "prepare", json!({"max_sends":max_sends,"max_bytes":8_388_608}));
        Ok(run)
    }

    /// Acknowledge only after revoking admission and signalling the active transport.
    pub fn cancel(&self, window: &str, id: Uuid) -> &'static str {
        let Ok(mut entries) = self.entries.lock() else {
            return "not_owned";
        };
        self.sweep(&mut entries);
        if let Some(run) = entries.runs.get(&id).cloned() {
            if run.owner.window != window {
                return "not_owned";
            }
            drop(entries);
            if run.terminal("cancelled") {
                "cancelled"
            } else {
                "already_terminal"
            }
        } else {
            // Stop may arrive while command deserialization or preview validation is in flight.
            if let Some(token) = entries.preparing.get(&(window.to_owned(), id)) {
                token.cancel();
            }
            entries
                .cancelled
                .insert((window.to_owned(), id), self.clock.now_ms().saturating_add(RETAIN_MS));
            "cancelled"
        }
    }

    /// Revoke previews under the admission lock so no new preflight can consume a
    /// still-live ticket between window cancellation and removal from the preview book.
    pub fn cancel_window(&self, window: &str) {
        self.close(window, || disclosure::PREVIEWS.revoke(window, None));
    }

    /// Preview-book methods never hold their own lock while entering the registry.
    fn close(&self, window: &str, revoke: impl FnOnce()) {
        if let Ok(entries) = self.entries.lock() {
            revoke();
            for ((owner, _), token) in &entries.preparing {
                if owner == window {
                    token.cancel();
                }
            }
            for run in entries.runs.values().filter(|run| run.owner.window == window) {
                run.terminal("cancelled");
            }
        }
    }
}

/// Mutable event and admission decisions, protected across concurrent cancellation.
#[derive(Default)]
struct State {
    sequence: u64,
    disclosed: bool,
    /// One ordinal covers all deltas from a single admitted provider exchange.
    attempt_ordinal: u32,
    running: bool,
    keep_until: Option<u64>,
    sink: Option<Box<dyn Fn(OperationEvent) + Send + Sync>>,
}

/// A shared lifetime for all retries, repairs, fallbacks and sections.
pub struct Operation {
    owner: OperationOwner,
    clock: Arc<dyn Clock>,
    expires_ms: u64,
    deadline_ms: u64,
    admission: Admission,
    cancelled: CancellationToken,
    state: Mutex<State>,
}

tokio::task_local! {
    /// The scope is attached to the future, never to a runtime worker thread.
    static ACTIVE: Arc<Operation>;
    static PREFLIGHT: CancellationToken;
}

impl Operation {
    /// Charge an actual dispatch and revalidate freshness until first disclosure.
    pub fn admit(&self) -> Result<u32, String> {
        let mut state = self.state.lock().map_err(|_| "cancelled")?;
        if state.keep_until.is_some() {
            return Err("cancelled".into());
        }
        let now = self.clock.now_ms();
        if !state.disclosed && now >= self.expires_ms {
            return Err("preview_expired".into());
        }
        let ordinal = self.admission.admit(now)?;
        state.disclosed = true;
        state.attempt_ordinal = ordinal;
        Ok(ordinal)
    }

    /// Select Stop and the shared deadline even if the provider never produces another chunk.
    pub async fn run<T>(
        self: &Arc<Self>,
        work: impl Future<Output = Result<T, String>>,
    ) -> Result<T, String> {
        {
            let mut state = self.state.lock().map_err(|_| "cancelled")?;
            if state.keep_until.is_some() {
                return Err("cancelled".into());
            }
            if state.running {
                return Err("preview_invalid".into());
            }
            state.running = true;
        }
        let remaining = Duration::from_millis(self.deadline_ms.saturating_sub(self.clock.now_ms()));
        let result = tokio::select! {
            biased;
            _ = self.cancelled.cancelled() => Err("cancelled".to_owned()),
            _ = tokio::time::sleep(remaining) => Err("deadline_exceeded".to_owned()),
            outcome = ACTIVE.scope(self.clone(), work) => outcome,
        };
        let result = if self.clock.now_ms() >= self.deadline_ms {
            Err("deadline_exceeded".into())
        } else {
            result
        };
        if !self.terminal(if result.is_ok() { "complete" } else { "failed" }) {
            return Err("cancelled".into());
        }
        result
    }

    /// Serialize local event delivery with terminal publication to fence late deltas.
    fn send(&self, state: &mut State, kind: &str, phase: &str, mut payload: Value) {
        if let Some(sink) = &state.sink {
            // Do not trust model-provided labels to delimit retries or sections.
            if let Some(fields) = payload.as_object_mut() {
                fields.insert("attempt_ordinal".into(), json!(state.attempt_ordinal));
            }
            state.sequence += 1;
            sink(OperationEvent {
                operation_id: self.owner.operation_id,
                session_id: self.owner.session_id.clone(),
                target_id: self.owner.target_id.clone(),
                sequence: state.sequence,
                phase: phase.to_owned(),
                kind: kind.to_owned(),
                payload,
            });
        }
    }

    /// Deliver progress only while the owner can still consume it.
    pub fn publish(&self, kind: &str, phase: &str, payload: Value) {
        if let Ok(mut state) = self.state.lock() {
            if state.keep_until.is_none() {
                self.send(&mut state, kind, phase, payload);
            }
        }
    }

    /// Only decoded visible prose reaches this method. Structured envelopes stay private.
    pub fn delta(&self, text: &str) {
        self.publish("delta", "receive", json!({"text":text}));
    }

    /// The first terminal transition owns the result. Drop the window callback immediately.
    fn terminal(&self, status: &str) -> bool {
        let Ok(mut state) = self.state.lock() else {
            return false;
        };
        if state.keep_until.is_some() {
            return false;
        }
        state.keep_until = Some(self.clock.now_ms().saturating_add(RETAIN_MS));
        self.admission.revoke();
        if status == "cancelled" {
            self.cancelled.cancel();
        }
        self.send(
            &mut state,
            "terminal",
            "finish",
            json!({"status":status,"remote_shutdown":"unknown"}),
        );
        state.sink = None;
        true
    }
}

/// Retrieve the scoped operation without leaking it into unrelated concurrent requests.
pub fn current() -> Option<Arc<Operation>> {
    ACTIVE.try_with(Arc::clone).ok()
}

/// Check cancellation after synchronous work, before repair planning or proposal publication.
pub fn checkpoint() -> Result<(), String> {
    if PREFLIGHT.try_with(CancellationToken::is_cancelled).unwrap_or(false) {
        return Err("cancelled".into());
    }
    if let Some(run) = current() {
        if run.cancelled.is_cancelled() {
            return Err("cancelled".into());
        }
        if run.clock.now_ms() >= run.deadline_ms {
            return Err("deadline_exceeded".into());
        }
    }
    Ok(())
}

/// Forward legacy phase metadata into the current operation without duplicating events.
pub fn progress(event: &AssistantChatProgressEvent) -> bool {
    if let Some(run) = current() {
        let mut event = event.clone();
        event.request_id = run.owner.operation_id.to_string();
        run.publish("progress", &event.task, json!({"progress":event}));
        true
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::ai_harness::{
        disclosure::{PreviewBook, Scope},
        execution::MonotonicClock,
    };
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        Barrier,
    };

    /// Distinguish a repaired response from the rejected provisional text of its predecessor.
    #[test]
    fn each_admitted_attempt_has_its_own_non_spoofable_delta_ordinal() {
        let registry = Registry::new(Arc::new(MonotonicClock::default()));
        let owner = OperationOwner {
            operation_id: Uuid::new_v4(),
            window: "main".into(),
            session_id: "session".into(),
            target_id: "chapter".into(),
        };
        let events = Arc::new(Mutex::new(Vec::new()));
        let received = events.clone();
        let run = registry
            .register(owner, 300_000, 1, move |event| {
                received.lock().unwrap().push(event.payload["attempt_ordinal"].clone());
            })
            .unwrap();
        run.admit().unwrap();
        run.delta("first");
        run.publish("progress", "prepare", json!({"attempt_ordinal":88}));
        run.admit().unwrap();
        run.delta("second");
        assert_eq!(*events.lock().unwrap(), vec![json!(0), json!(1), json!(1), json!(2)]);
    }

    /// Stop after the preview is consumed, including the final handoff after all local
    /// checks pass. The same registry lock must fence both points against window teardown.
    #[test]
    fn closing_window_during_authorization_blocks_provider_admission() {
        for after_inspection in [false, true] {
            let book = PreviewBook::new(MonotonicClock::default());
            let registry = Registry::new(Arc::new(MonotonicClock::default()));
            let id = Uuid::new_v4();
            let token = book
                .issue(
                    "main",
                    "session",
                    &id.to_string(),
                    "chat",
                    "model",
                    "digest",
                    Scope::default(),
                    "direct",
                )
                .unwrap();
            let barrier = Barrier::new(2);
            let sends = AtomicUsize::new(0);
            std::thread::scope(|scope| {
                let blocked = scope.spawn(|| {
                    let guard = registry.preflight("main", &token.operation_id)?;
                    guard.inspect(|| {
                        let _ticket = book.consume("main", "chat", &token)?;
                        if !after_inspection {
                            barrier.wait();
                            barrier.wait();
                            checkpoint()?;
                        }
                        Ok(())
                    })?;
                    if after_inspection {
                        barrier.wait();
                        barrier.wait();
                    }
                    let run = registry.register(
                        OperationOwner {
                            operation_id: id,
                            window: "main".into(),
                            session_id: "session".into(),
                            target_id: "chapter".into(),
                        },
                        300_000,
                        0,
                        |_| {},
                    )?;
                    run.admit()?;
                    sends.fetch_add(1, Ordering::SeqCst);
                    Ok::<_, String>(())
                });
                barrier.wait();
                registry.close("main", || book.revoke("main", None));
                barrier.wait();
                assert_eq!(blocked.join().unwrap().unwrap_err(), "cancelled");
            });
            assert_eq!(sends.load(Ordering::SeqCst), 0);
            assert!(registry.entries.lock().unwrap().preparing.is_empty());
        }
    }

    /// Cancelling a preview interrupts synchronous search only in its owning window.
    #[test]
    fn explicit_stop_interrupts_only_owned_preflight() {
        let registry = Registry::new(Arc::new(MonotonicClock::default()));
        let id = Uuid::new_v4();
        let guard = registry.preflight("one", &id.to_string()).unwrap();
        guard
            .inspect(|| {
                registry.cancel_window("two");
                checkpoint()?;
                registry.cancel("one", id);
                assert_eq!(checkpoint().unwrap_err(), "cancelled");
                Ok(())
            })
            .unwrap_err();
        checkpoint().unwrap();
    }
}
