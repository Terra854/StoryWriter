//! Check the complete internal graph on both read and write. External evidence can
//! become detached independently and must remain readable for explicit repair.
use super::*;
use std::collections::{HashMap, HashSet};

const LIMIT: &str = "This plan has too many records or links. Reduce its size before saving.";
const SOURCE: &str = "Check the plan's story membership and source identifiers.";
const LINKS: &str =
    "Choose distinct existing links and remove circular parent or prerequisite links.";

type Graph<'a> = HashMap<&'a str, &'a [String]>;

/// Single-line labels and multiline author notes keep their exact Unicode content.
fn text(value: &str, multiline: bool) -> bool {
    value.chars().count() <= if multiline { 16_000 } else { 200 }
        && !value
            .chars()
            .any(|c| c.is_control() && (!multiline || !matches!(c, '\n' | '\r' | '\t')))
}

/// Reject path-like identities even where a reference is currently retained only for repair.
fn key(value: &str) -> bool {
    !matches!(value, "" | "." | "..")
        && value.trim() == value
        && value.len() <= 512
        && !value.contains(['/', '\\', ':'])
        && !value.chars().any(char::is_control)
}

/// Scoped arrays are sets except for their display order.
fn unique(values: &[String]) -> bool {
    let mut seen = HashSet::new();
    values.iter().all(|id| key(id) && seen.insert(id))
}

/// No planning type may shadow another type's navigation target.
fn record<'a>(ids: &mut HashSet<&'a str>, id: &'a str, title: &str) -> Result<(), String> {
    if !key(id) || !ids.insert(id) || title.trim().is_empty() || !text(title, false) {
        return Err("Use a unique planning ID and a title of 1 to 200 characters.".into());
    }
    Ok(())
}

/// Iterative topological traversal avoids stack exhaustion on long user-authored chains.
fn acyclic(graph: &Graph<'_>) -> Result<(), String> {
    let mut incoming: HashMap<_, usize> = graph.keys().map(|id| (*id, 0)).collect();
    for edges in graph.values() {
        for edge in *edges {
            *incoming.get_mut(edge.as_str()).ok_or(LINKS)? += 1;
        }
    }
    let mut ready: Vec<_> =
        incoming.iter().filter_map(|(&id, &n)| (n == 0).then_some(id)).collect();
    let mut visited = 0;
    while let Some(id) = ready.pop() {
        visited += 1;
        for edge in graph[id] {
            let count = incoming.get_mut(edge.as_str()).ok_or(LINKS)?;
            *count -= 1;
            if *count == 0 {
                ready.push(edge.as_str());
            }
        }
    }
    if visited != graph.len() {
        return Err(LINKS.into());
    }
    Ok(())
}

impl SceneLink {
    /// A chapter slug alone cannot identify a scene, especially across a series.
    fn in_books(&self, books: &HashSet<&str>) -> bool {
        books.contains(self.story_id.as_str())
            && key(&self.chapter_id)
            && key(&self.scene_id)
            && text(&self.label, false)
    }
}

impl PlanData {
    /// Bound aggregate counts as well as per-field length and serialized file size.
    pub(super) fn validate(&self) -> Result<(), String> {
        let beats = || self.tracks.iter().flat_map(|t| &t.beats);
        if self.overviews.len() > 500
            || self.tracks.len() > 5000
            || self.series.len() > 100
            || beats().count() > 10_000
            || beats().map(|b| b.scenes.len()).sum::<usize>() > 20_000
            || beats().map(|b| b.requires.len() + b.related.len()).sum::<usize>() > 50_000
            || self.series.iter().map(|s| s.disclosures.len()).sum::<usize>() > 10_000
        {
            return Err(LIMIT.into());
        }

        let mut overviews = HashSet::new();
        for o in &self.overviews {
            if !key(&o.story_id)
                || !overviews.insert(&o.story_id)
                || [&o.themes, &o.conflict, &o.stakes, &o.ending, &o.alternatives]
                    .iter()
                    .any(|s| !text(s, true))
            {
                return Err(
                    "Use one overview per story and up to 16,000 characters per field.".into()
                );
            }
        }
        let mut ids = HashSet::new();
        let mut parents = Graph::new();
        let mut prerequisites = Graph::new();
        for t in &self.tracks {
            record(&mut ids, &t.id, &t.title)?;
            if !matches!(t.kind.as_str(), "plot" | "arc" | "thread" | "framework")
                || !matches!(
                    t.state.as_str(),
                    "open" | "partial" | "resolved" | "deliberately_open" | "abandoned"
                )
                || !text(&t.intent, true)
                || t.character_id.as_ref().is_some_and(|id| !key(id))
            {
                return Err("Check the track type, state, character and intent.".into());
            }
            if !key(&t.story_id)
                || t.story_ids.len() > 500
                || !unique(&t.story_ids)
                || t.story_ids.contains(&t.story_id)
            {
                return Err(SOURCE.into());
            }
            let books =
                std::iter::once(&t.story_id).chain(&t.story_ids).map(String::as_str).collect();
            parents.insert(&t.id, t.parent_id.as_slice());
            for b in &t.beats {
                record(&mut ids, &b.id, &b.title)?;
                if !matches!(b.state.as_str(), "planned" | "observed")
                    || !text(&b.notes, true)
                    || !text(&b.role, false)
                {
                    return Err("Check the beat state, role and notes.".into());
                }
                if !unique(&b.requires) || !unique(&b.related) {
                    return Err(LINKS.into());
                }
                prerequisites.insert(&b.id, &b.requires);
                let mut seen = HashSet::new();
                for scene in &b.scenes {
                    if !scene.in_books(&books) || !seen.insert((&scene.story_id, &scene.scene_id)) {
                        return Err(SOURCE.into());
                    }
                }
            }
        }
        acyclic(&parents)?;
        acyclic(&prerequisites)?;
        // Thematic links are intentionally excluded from cycle detection.
        if beats().any(|b| {
            b.related.iter().any(|id| id == &b.id || !prerequisites.contains_key(id.as_str()))
        }) {
            return Err(LINKS.into());
        }
        for s in &self.series {
            record(&mut ids, &s.id, &s.title)?;
            if !(1..=500).contains(&s.story_ids.len()) || !unique(&s.story_ids) {
                return Err(SOURCE.into());
            }
            let books = s.story_ids.iter().map(String::as_str).collect();
            for d in &s.disclosures {
                if !key(&d.id)
                    || !ids.insert(&d.id)
                    || d.text.trim().is_empty()
                    || !text(&d.text, true)
                    || !d.at.in_books(&books)
                    || !matches!((&d.entry_id, &d.fact_id), (None, None))
                        && !matches!((&d.entry_id,&d.fact_id), (Some(entry), Some(fact)) if key(entry) && key(fact))
                {
                    return Err("Each disclosure needs its own ID, text, member scene and optional qualified fact.".into());
                }
            }
        }
        Ok(())
    }
}
