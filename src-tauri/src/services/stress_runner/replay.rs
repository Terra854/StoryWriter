//! Consumes synthetic service events only after the workflow selects an attempt.
use crate::services::ai_harness::execution::{AttemptProvider, AttemptRequest, ProviderEvent};
use serde::Deserialize;
use std::collections::VecDeque;

/// Keep the artificial runtime attached to the fixture, never to a user's real profile.
#[derive(Deserialize)]
struct Entry {
    #[serde(flatten)]
    request: AttemptRequest,
    runtime: serde_json::Value,
    events: Vec<ProviderEvent>,
}

/// An opaque cursor prevents workflows from selecting phases by peeking at replies.
pub struct ReplayCursor {
    entries: VecDeque<Entry>,
}
impl ReplayCursor {
    /// Refuse empty streams, invalid fake evidence and nonmonotonic event times.
    pub fn parse(text: &str) -> Result<Self, String> {
        let entries = text
            .lines()
            .map(|line| {
                let row: Entry = serde_json::from_str(line).map_err(|_| "replay_invalid_entry")?;
                if row.events.is_empty()
                    || row.events.windows(2).any(|w| w[0].elapsed_ms > w[1].elapsed_ms)
                    || row.runtime["model_alias"] != "artificial-replay"
                    || row.runtime["total_slots"] != 1
                    || row.runtime["context_per_slot"] != 32768
                {
                    return Err("replay_invalid_entry");
                }
                Ok(row)
            })
            .collect::<Result<VecDeque<_>, _>>()?;
        if entries.is_empty() {
            return Err("replay_empty".into());
        }
        Ok(Self { entries })
    }

    /// Advance past only the attempts validated against immutable committed sections.
    pub fn restore(&mut self, count: usize) -> Result<(), String> {
        if count > self.entries.len() {
            return Err("invalid_replay_cursor".into());
        }
        self.entries.drain(..count);
        Ok(())
    }

    /// A successful scenario may not silently ignore a recorded follow-up.
    pub fn finish(&self) -> Result<(), String> {
        if self.entries.is_empty() {
            Ok(())
        } else {
            Err("replay_unused_replies".into())
        }
    }
}

impl AttemptProvider for ReplayCursor {
    fn provide(&mut self, request: &AttemptRequest) -> Result<Vec<ProviderEvent>, String> {
        let expected = &self.entries.front().ok_or("replay_exhausted")?.request;
        if expected.task_id != request.task_id
            || expected.phase != request.phase
            || expected.section_id != request.section_id
            || expected.attempt_index != request.attempt_index
        {
            return Err("replay_order_mismatch".into());
        }
        if expected.expected_request_digest != request.expected_request_digest {
            return Err("replay_fingerprint_mismatch".into());
        }
        Ok(self.entries.pop_front().ok_or("replay_exhausted")?.events)
    }
}
