//! Hermetic harness doubles. Never resolve real profiles, credentials or destinations.
use std::{
    collections::BTreeMap,
    sync::atomic::{AtomicU64, Ordering},
};
use storytelling_ai_canvas_lib::services::ai_harness::execution::*;

/// Simulate deadlines without sleeping or touching the system clock.
#[derive(Default)]
pub struct FakeClock(AtomicU64);
impl Clock for FakeClock {
    fn now_ms(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }
}
impl FakeClock {
    /// Advance all users of this test clock together.
    pub fn advance(&self, ms: u64) {
        self.0.fetch_add(ms, Ordering::SeqCst);
    }
}

/// Each test gets an isolated disk root and in-memory credential store.
pub struct OfflineHarness {
    pub root: tempfile::TempDir,
    pub profiles: [String; 2],
    pub credentials: BTreeMap<String, String>,
    pub clock: FakeClock,
    pub captured: Vec<AttemptRequest>,
}
impl OfflineHarness {
    /// The reserved domains are identities only and are never resolved.
    pub fn new() -> Self {
        Self {
            root: tempfile::tempdir().unwrap(),
            profiles: ["https://alpha.invalid".into(), "https://beta.invalid".into()],
            credentials: BTreeMap::new(),
            clock: FakeClock::default(),
            captured: vec![],
        }
    }
}
impl AttemptProvider for OfflineHarness {
    fn provide(&mut self, request: &AttemptRequest) -> Result<Vec<ProviderEvent>, String> {
        self.captured.push(request.clone());
        Err("network_denied".to_owned())
    }
}
