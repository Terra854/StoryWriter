//! Deterministic author-mention resolution. A hidden or pinned candidate cannot break an alias tie.
use crate::models::{
    context_automatic_suggestions::AutomaticContextSuggestion,
    context_pin_context_entries::ContextEntryCandidate, entity_link::EntityLink,
    world_entry::WorldEntry,
};
use crate::services::{
    ai_harness::text_edit::slice_by_utf16_range, search::retrieval::matches_original,
};
use std::collections::{BTreeMap, HashSet};

/// Compatibility path for a free-standing text with no saved owner.
pub fn project_automatic_context_entries(
    entries: &[WorldEntry],
    active_text: &str,
    selection_text: &str,
    question: &str,
    pinned_ids: &HashSet<String>,
    ignored_ids: &HashSet<String>,
) -> Vec<AutomaticContextSuggestion> {
    project_linked_context_entries(
        entries,
        active_text,
        selection_text,
        question,
        pinned_ids,
        ignored_ids,
        &[],
    )
}

/// Resolve labels against the complete allowed set before suppressing pins and local dismissals.
pub fn project_linked_context_entries(
    entries: &[WorldEntry],
    active_text: &str,
    selection_text: &str,
    question: &str,
    pinned_ids: &HashSet<String>,
    ignored_ids: &HashSet<String>,
    links: &[EntityLink],
) -> Vec<AutomaticContextSuggestion> {
    let mut by_id = BTreeMap::<String, AutomaticContextSuggestion>::new();
    for (text, priority, reason) in [
        (selection_text, 5, "Mentioned in current selection"),
        (question, 7, "Mentioned in assistant question"),
        (active_text, 10, "Mentioned in active document"),
    ] {
        if text.is_empty() {
            continue;
        }
        let choices = if priority == 10 { links } else { &[] };
        for (id, label, explicit) in resolve_mentions(entries, text, choices) {
            if pinned_ids.contains(id) || ignored_ids.contains(id) {
                continue;
            }
            let Some(entry) = entries.iter().find(|e| e.id == id) else {
                continue;
            };
            let suggestion = by_id.entry(id.into()).or_insert_with(|| AutomaticContextSuggestion {
                candidate: ContextEntryCandidate {
                    item_type: "world_entry".into(),
                    id: id.into(),
                    title: entry.name.clone(),
                    content: entry.summary.clone(),
                    reason: reason.into(),
                    priority,
                    source: "automatic".into(),
                    inclusion: "selected".into(),
                },
                matched_labels: Vec::new(),
                mention_count: 0,
            });
            if explicit {
                suggestion.candidate.reason = "Linked by author in active document".into();
                suggestion.candidate.priority = 4;
            }
            if !suggestion.matched_labels.iter().any(|old| old == label) {
                suggestion.matched_labels.push(label.into());
            }
            suggestion.mention_count += 1;
        }
    }
    let mut suggestions = by_id.into_values().collect::<Vec<_>>();
    suggestions.sort_by(|a, b| {
        b.mention_count
            .cmp(&a.mention_count)
            .then_with(|| a.candidate.priority.cmp(&b.candidate.priority))
            .then_with(|| a.candidate.title.to_lowercase().cmp(&b.candidate.title.to_lowercase()))
            .then_with(|| a.candidate.id.cmp(&b.candidate.id))
    });
    suggestions
}

/// Preserve complete Unicode words, including combining marks following a base character.
fn word(c: char) -> bool {
    c.is_alphanumeric()
        || c == '_'
        || matches!(c,'\u{0300}'..='\u{036f}'|'\u{1ab0}'..='\u{1aff}'|'\u{1dc0}'..='\u{1dff}'|'\u{20d0}'..='\u{20ff}'|'\u{fe20}'..='\u{fe2f}')
}

/// Prefer an exact author choice. Otherwise reserve the longest full label; a tied span
/// stays unbound even if a shorter label inside it happens to have a unique owner.
fn resolve_mentions<'a>(
    entries: &'a [WorldEntry],
    text: &str,
    links: &'a [EntityLink],
) -> Vec<(&'a str, &'a str, bool)> {
    let mut occupied = BTreeMap::<usize, usize>::new();
    let mut result = Vec::new();
    for link in links {
        if link.status == "verified" || link.status == "missing" {
            let Some(selected) = slice_by_utf16_range(text, link.range_start, link.range_end)
                .filter(|quote| *quote == link.text)
            else {
                continue;
            };
            let start = selected.as_ptr() as usize - text.as_ptr() as usize;
            occupied.insert(start, start + selected.len());
            if link.status == "verified" && entries.iter().any(|e| e.id == link.entry_id) {
                result.push((link.entry_id.as_str(), link.text.as_str(), true));
            }
        } else if !link.text.is_empty() {
            // A deleted or ambiguous saved binding must not silently acquire a new owner.
            for (start, end) in matches_original(text, &link.text) {
                occupied.insert(start, end);
            }
        }
    }
    let mut spans = BTreeMap::<(usize, usize), BTreeMap<&str, &str>>::new();
    for entry in entries {
        for label in std::iter::once(&entry.name).chain(&entry.aliases) {
            let label = label.trim();
            if label.is_empty() {
                continue;
            }
            for (start, end) in matches_original(text, label) {
                if text[..start].chars().next_back().is_some_and(word)
                    || text[end..].chars().next().is_some_and(word)
                {
                    continue;
                }
                spans.entry((start, end)).or_default().entry(entry.id.as_str()).or_insert(label);
            }
        }
    }
    let mut spans = spans.into_iter().collect::<Vec<_>>();
    spans.sort_by_key(|((start, end), _)| {
        (std::cmp::Reverse(text[*start..*end].encode_utf16().count()), *start)
    });
    for ((start, end), owners) in spans {
        if occupied.range(..end).next_back().is_some_and(|(_, prior_end)| *prior_end > start) {
            continue;
        }
        occupied.insert(start, end);
        if owners.len() == 1 {
            let (&id, &label) = owners.first_key_value().expect("nonempty owners");
            result.push((id, label, false));
        }
    }
    result
}

/// Only unambiguous observations participate in later budget packing.
pub fn suggestion_candidates(
    suggestions: &[AutomaticContextSuggestion],
) -> Vec<ContextEntryCandidate> {
    suggestions.iter().map(|s| s.candidate.clone()).collect()
}
