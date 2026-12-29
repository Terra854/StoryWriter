//! One authority and chronology policy for research, scene evidence, peek cards and review.
pub use super::fact_context::story_context;
use crate::models::{story_memory::ScenePolicy, timeline::TimelineEvent, world_fact::WorldFact};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, path::Path};

/// Whether a source can be used as evidence is separate from whether it is visible for review.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FactAssessment {
    pub classification: String,
    pub eligible: bool,
    pub viewpoint_known: bool,
    pub reason: String,
}

/// Only an explicit, verified knowledge record can change this default.
fn result(classification: &str, eligible: bool, reason: &str) -> FactAssessment {
    FactAssessment {
        classification: classification.into(),
        eligible,
        viewpoint_known: false,
        reason: format!("{reason} Viewpoint knowledge is unknown."),
    }
}

/// Lightweight reads avoid assembling a workspace for each search hit.
pub fn read_world_facts(root: &Path, entry_id: &str) -> Result<Vec<WorldFact>, String> {
    super::edit_world_entries::read_world_facts(root, entry_id)
}

/// Anchor positions refer to this exact spelling, including the delimiter.
pub fn fact_text(fact: &WorldFact) -> String {
    format!("{}: {}", fact.predicate, fact.value)
}

/// Malformed legacy facts remain readable and never acquire an authority implicitly.
pub fn validate_fact(f: &WorldFact) -> Result<(), String> {
    if f.id.trim().is_empty()
        || f.id.trim() != f.id
        || f.entry_id.trim().is_empty()
        || f.predicate.trim().is_empty()
        || f.value.trim().is_empty()
    {
        return Err("Missing or invalid fact identity, predicate or value.".into());
    }
    if !matches!(f.status.as_str(), "accepted" | "canon" | "proposed" | "rejected" | "deprecated") {
        return Err("Unknown fact authority.".into());
    }
    if f.valid_from.zip(f.valid_to).is_some_and(|(a, b)| a > b) {
        return Err("Fact date range is reversed.".into());
    }
    if !(0.0..=1.0).contains(&f.confidence) {
        return Err("Invalid fact confidence.".into());
    }
    if f.extra.contains_key("story_context") {
        story_context(f)?;
    }
    Ok(())
}

/// Evaluate the explicit date independently of narrative position or inferred viewpoint.
fn assess(f: &WorldFact, policy: Option<&ScenePolicy>) -> FactAssessment {
    if let Err(reason) = validate_fact(f) {
        return result("invalid", false, &reason);
    }
    match f.status.as_str() {
        "proposed" => return result("proposed", false, "Awaiting author review."),
        "rejected" | "deprecated" => return result(&f.status, false, "Not an active authority."),
        _ => {}
    }
    if let Some(scene) = policy.filter(|p| p.mode != "research") {
        let Some(year) = scene.cutoff.filter(|_| scene.mode == "scene") else {
            return result("unknown_time", false, "Scene cutoff is unknown.");
        };
        if f.valid_from.is_none() && f.valid_to.is_none() {
            return result("unknown_time", false, "No date has been established.");
        }
        if f.valid_from.is_some_and(|from| year < from) {
            return result("future", false, "Begins after the scene.");
        }
        if f.valid_to.is_some_and(|to| year > to) {
            return result("expired", false, "Ended before the scene.");
        }
    }
    // The end of a reign, relationship or lifetime can itself be a future spoiler.
    if policy.is_some_and(|p| p.mode == "scene") {
        return result("accepted", true, "Author-approved and valid at the scene cutoff.");
    }
    let from = f.valid_from.map_or("unknown".into(), |year| year.to_string());
    let to = f.valid_to.map_or("unknown".into(), |year| year.to_string());
    result("accepted", true, &format!("Author-approved. Valid from {from} to {to}."))
}

/// Keep a parallel vector so duplicate legacy IDs can be diagnosed rather than silently merged.
pub fn classify_facts(facts: &[WorldFact], policy: Option<&ScenePolicy>) -> Vec<FactAssessment> {
    let mut counts = HashMap::new();
    for f in facts {
        *counts.entry((&f.entry_id, &f.id)).or_insert(0usize) += 1;
    }
    let mut states: Vec<_> = facts
        .iter()
        .map(|f| {
            if counts[&(&f.entry_id, &f.id)] > 1 {
                result("invalid", false, "Duplicate fact identity.")
            } else {
                assess(f, policy)
            }
        })
        .collect();
    let mut groups: HashMap<(&str, String), Vec<usize>> = HashMap::new();
    for (i, f) in facts.iter().enumerate() {
        if states[i].eligible {
            groups.entry((&f.entry_id, f.predicate.trim().to_lowercase())).or_default().push(i)
        }
    }
    for group in groups.values() {
        for (offset, &i) in group.iter().enumerate() {
            let a = &facts[i];
            for &j in &group[offset + 1..] {
                let b = &facts[j];
                if a.value != b.value
                    && a.valid_from.unwrap_or(i32::MIN) <= b.valid_to.unwrap_or(i32::MAX)
                    && b.valid_from.unwrap_or(i32::MIN) <= a.valid_to.unwrap_or(i32::MAX)
                {
                    states[i] =
                        result("disputed", false, "Conflicting authorities overlap. Review both.");
                    states[j] = states[i].clone();
                }
            }
        }
    }
    // Resolve contradictions before hiding facts by viewpoint. An unseen competing
    // claim must never turn another disputed assertion into an established fact.
    if let Some(scene) = policy.filter(|p| p.mode == "scene") {
        for (fact, state) in facts.iter().zip(&mut states) {
            if !state.eligible || !fact.extra.contains_key("story_context") {
                continue;
            }
            let Ok(context) = story_context(fact) else {
                *state = result("invalid", false, "Invalid story context.");
                continue;
            };
            if context.known_by.is_empty() {
                continue;
            }
            let learned = context.known_by.iter().find(|record| {
                scene.viewpoint_id.as_deref() == Some(record.entry_id.as_str())
                    && scene.cutoff.is_some_and(|year| record.learned_year <= year)
            });
            if let Some(record) = learned {
                state.viewpoint_known = true;
                state.reason = format!(
                    "Author-approved. This viewpoint learned the fact in {}.",
                    record.learned_year
                );
            } else {
                *state = FactAssessment {
                    classification: "not_known".into(),
                    eligible: false,
                    viewpoint_known: false,
                    reason: "No knowledge is recorded for this viewpoint by the scene year.".into(),
                };
            }
        }
    }
    states
}

/// Apply the same chronology and authority rules, then check every linked identity on disk.
/// Legacy facts without annotations need no extra filesystem reads.
pub fn classify_project_facts(
    root: &Path,
    facts: &[WorldFact],
    policy: Option<&ScenePolicy>,
) -> Vec<FactAssessment> {
    let mut states = classify_facts(facts, policy);
    let mut graph = super::fact_context::FactGraph::new(root);
    for (fact, state) in facts.iter().zip(&mut states) {
        if fact.extra.contains_key("story_context")
            && (state.eligible || state.classification == "not_known")
            && graph.verify(fact).is_err()
        {
            *state = result("invalid", false, "A story context link is missing or invalid.");
        }
    }
    states
}

/// Validate only this chain so a separate incomplete chronology cannot disable unrelated sources.
/// Reasons deliberately omit parent identities and titles outside the approved evidence scope.
pub fn classify_chronology_event(
    event: &TimelineEvent,
    events: &[TimelineEvent],
    policy: Option<&ScenePolicy>,
) -> FactAssessment {
    let mut owners = HashMap::with_capacity(events.len());
    for candidate in events {
        owners
            .entry(candidate.id.as_str())
            .and_modify(|owner| *owner = None)
            .or_insert(Some(candidate));
    }
    let mut visited = std::collections::HashSet::new();
    let mut id = event.id.as_str();
    loop {
        let Some(Some(current)) = owners.get(id) else {
            return result("invalid", false, "Missing or ambiguous timeline dependency.");
        };
        if !visited.insert(id) {
            return result("invalid", false, "Timeline cycle.");
        }
        if current.project_id != event.project_id
            || classify_event(current, None).classification == "invalid"
        {
            return result("invalid", false, "Invalid timeline dependency.");
        }
        let parent = current.relative_to_event_id.as_deref().filter(|s| !s.is_empty());
        if current.date_mode != "relative" {
            if parent.is_some() {
                return result("invalid", false, "Unexpected timeline dependency.");
            }
            break;
        }
        let Some(parent) = parent else {
            return result("invalid", false, "Missing timeline dependency.");
        };
        id = parent;
    }
    classify_event(event, policy)
}

/// Relative dates identify a dependency, not the year at which the dependent event occurred.
pub fn classify_event(event: &TimelineEvent, policy: Option<&ScenePolicy>) -> FactAssessment {
    if event.id.trim().is_empty()
        || !matches!(event.date_mode.as_str(), "exact" | "approximate" | "relative" | "unknown")
        || (event.date_mode == "exact" && event.year.is_none())
        || (event.date_mode == "relative"
            && event
                .relative_to_event_id
                .as_deref()
                .is_none_or(|s| s.trim().is_empty() || s == event.id))
    {
        return result("invalid", false, "Invalid chronology.");
    }
    let scene = policy.filter(|p| p.mode != "research");
    if event.date_mode != "exact" {
        return result("uncertain_event", scene.is_none(), "Event date is uncertain.");
    }
    if let Some(scene) = scene {
        let Some(cutoff) = scene.cutoff.filter(|_| scene.mode == "scene") else {
            return result("unknown_time", false, "Scene cutoff is unknown.");
        };
        if event.year.is_some_and(|year| year > cutoff) {
            return result("future", false, "Event occurs after the scene.");
        }
    }
    result("event", true, "Dated timeline event.")
}
