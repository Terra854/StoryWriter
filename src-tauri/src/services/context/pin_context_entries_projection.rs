// Implements context-selection behavior for Pin context entries projection. These services
// decide which project documents are included while keeping selection traceable.
use std::collections::HashSet;

use crate::models::context_pin_context_entries::ContextEntryCandidate;
use crate::models::world_entry::WorldEntry;

/// Implements the project pinned context entries operation for Pin context entries projection.
pub fn project_pinned_context_entries(entries: &[WorldEntry]) -> Vec<ContextEntryCandidate> {
    let mut candidates: Vec<_> = entries
        .iter()
        .filter(|entry| entry.pinned)
        .map(|entry| ContextEntryCandidate {
            item_type: "world_entry".to_string(),
            id: entry.id.clone(),
            title: entry.name.clone(),
            content: entry.summary.clone(),
            reason: "Pinned by user".to_string(),
            priority: 0,
            source: "pinned".to_string(),
            inclusion: "guaranteed".to_string(),
        })
        .collect();
    candidates.sort_by(|left, right| left.title.to_lowercase().cmp(&right.title.to_lowercase()));
    candidates
}

/// Implements the merge context entry candidates operation for Pin context entries projection.
pub fn merge_context_entry_candidates(
    pinned: Vec<ContextEntryCandidate>,
    automatic: Vec<ContextEntryCandidate>,
) -> Vec<ContextEntryCandidate> {
    let mut seen_ids: HashSet<String> =
        pinned.iter().map(|candidate| candidate.id.clone()).collect();
    let mut merged = pinned;

    for candidate in automatic {
        if seen_ids.insert(candidate.id.clone()) {
            merged.push(candidate);
        }
    }

    merged
}
