// Implements context-selection behavior for Automatic suggestions projection. These services
// decide which project documents are included while keeping selection traceable.
use std::collections::HashSet;

use crate::models::context_automatic_suggestions::AutomaticContextSuggestion;
use crate::models::context_pin_context_entries::ContextEntryCandidate;
use crate::models::world_entry::WorldEntry;

/// Implements the project automatic context entries operation for Automatic suggestions
/// projection.
pub fn project_automatic_context_entries(
    entries: &[WorldEntry],
    active_text: &str,
    selection_text: &str,
    question: &str,
    pinned_ids: &HashSet<String>,
    ignored_ids: &HashSet<String>,
) -> Vec<AutomaticContextSuggestion> {
    let haystacks = ContextHaystacks {
        active_text: normalized_text(active_text),
        selection_text: normalized_text(selection_text),
        question: normalized_text(question),
    };
    let mut suggestions: Vec<_> = entries
        .iter()
        .filter(|entry| !pinned_ids.contains(&entry.id))
        .filter(|entry| !ignored_ids.contains(&entry.id))
        .filter_map(|entry| suggestion_for_entry(entry, &haystacks))
        .collect();

    suggestions.sort_by(|left, right| {
        right
            .mention_count
            .cmp(&left.mention_count)
            .then_with(|| left.candidate.priority.cmp(&right.candidate.priority))
            .then_with(|| {
                left.candidate.title.to_lowercase().cmp(&right.candidate.title.to_lowercase())
            })
    });

    suggestions
}

/// Implements the suggestion candidates operation for Automatic suggestions projection.
pub fn suggestion_candidates(
    suggestions: &[AutomaticContextSuggestion],
) -> Vec<ContextEntryCandidate> {
    suggestions.iter().map(|suggestion| suggestion.candidate.clone()).collect()
}

/// Carries Context Haystacks data across the Automatic suggestions projection backend
/// boundary.
struct ContextHaystacks {
    active_text: String,
    selection_text: String,
    question: String,
}

/// Implements the suggestion for entry operation for Automatic suggestions projection.
fn suggestion_for_entry(
    entry: &WorldEntry,
    haystacks: &ContextHaystacks,
) -> Option<AutomaticContextSuggestion> {
    let mut matched_labels = Vec::new();
    let mut mention_count = 0usize;
    let mut priority = 30i32;
    let labels: Vec<_> = std::iter::once(&entry.name).chain(entry.aliases.iter()).collect();

    for label in labels {
        let normalized = normalized_text(label);
        if normalized.len() < 2 {
            continue;
        }

        let selection_count = count_label_mentions(&haystacks.selection_text, &normalized);
        let question_count = count_label_mentions(&haystacks.question, &normalized);
        let active_count = count_label_mentions(&haystacks.active_text, &normalized);
        let total = selection_count + question_count + active_count;
        if total == 0 {
            continue;
        }

        if !matched_labels.iter().any(|existing| existing == label) {
            matched_labels.push(label.to_string());
        }
        mention_count += total;
        if selection_count > 0 {
            priority = priority.min(5);
        } else if question_count > 0 {
            priority = priority.min(7);
        } else {
            priority = priority.min(10);
        }
    }

    if mention_count == 0 {
        return None;
    }

    let reason = if priority <= 5 {
        "Mentioned in current selection"
    } else if priority <= 7 {
        "Mentioned in assistant question"
    } else {
        "Mentioned in active document"
    };

    Some(AutomaticContextSuggestion {
        candidate: ContextEntryCandidate {
            item_type: "world_entry".to_string(),
            id: entry.id.clone(),
            title: entry.name.clone(),
            content: entry.summary.clone(),
            reason: reason.to_string(),
            priority,
            source: "automatic".to_string(),
            inclusion: "selected".to_string(),
        },
        matched_labels,
        mention_count,
    })
}

/// Implements the count label mentions operation for Automatic suggestions projection.
fn count_label_mentions(haystack: &str, label: &str) -> usize {
    if haystack.is_empty() || label.is_empty() {
        return 0;
    }

    haystack
        .match_indices(label)
        .filter(|(start, _)| {
            let end = start + label.len();
            is_boundary(haystack, *start, true) && is_boundary(haystack, end, false)
        })
        .count()
}

/// Implements the normalized text operation for Automatic suggestions projection.
fn normalized_text(value: &str) -> String {
    value.to_lowercase()
}

/// Implements the is boundary operation for Automatic suggestions projection.
fn is_boundary(haystack: &str, byte_index: usize, before: bool) -> bool {
    if before {
        if byte_index == 0 {
            return true;
        }
        return haystack[..byte_index]
            .chars()
            .next_back()
            .is_none_or(|character| !character.is_alphanumeric() && character != '_');
    }

    if byte_index >= haystack.len() {
        return true;
    }
    haystack[byte_index..]
        .chars()
        .next()
        .is_none_or(|character| !character.is_alphanumeric() && character != '_')
}
