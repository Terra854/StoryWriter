//! Validate fact annotations at review time and again when assessing project evidence.
//! Restrict reads to the referenced records. A missing or invalid link grants no authority.
use super::fact_policy::{classify_facts, read_world_facts};
use crate::models::{
    world_entry::WorldEntry,
    world_fact::{FactCause, StoryContext, WorldFact},
};
use crate::services::{
    project_store::manifest_repository::read_manifest, search::retrieval::read_source_text,
};
use std::{
    collections::{HashMap, HashSet},
    path::Path,
};

#[cfg(test)]
#[path = "fact_context_tests.rs"]
mod tests;

/// Treat an unknown within-year deadline as unconstrained within that year. This
/// representation is for rejecting impossible cause chains, never disclosure eligibility.
type Deadline = (i32, i32);

/// Pass the earliest downstream constraint through undated intermediate links.
fn deadline_for(fact: &WorldFact) -> Deadline {
    if let Some(from) = fact.valid_from {
        (from, fact.valid_from_order.unwrap_or(i32::MAX))
    } else {
        (fact.valid_to.unwrap_or(i32::MAX), fact.valid_to_order.unwrap_or(i32::MAX))
    }
}

/// Per-list limit for author controls and malformed hand-edited records.
const MAX_LINKS: usize = 64;
/// Limit filesystem work and iterative traversal even when hand-edited files contain cycles.
const MAX_OWNERS: usize = 256;
const MAX_CHAIN: usize = 4096;
const MISSING: &str = "A referenced world entry is missing or belongs to another project.";
const BAD_CAUSE: &str = "Choose a unique, accepted, undisputed cause that still exists.";
const LIMIT: &str = "This linked context is too large to verify. Shorten the chain of causes.";

/// Always reject path-like IDs before opening a project file. Labels are not identifiers.
fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.trim() == id
        && !matches!(id, "." | "..")
        && !id.contains(['/', '\\', ':'])
        && !id.chars().any(char::is_control)
}

/// Interpret annotations without rewriting legacy fields. Corrupt restrictions must never
/// fall back to unbounded knowledge, even if the UI cannot interpret a newer record.
pub fn story_context(fact: &WorldFact) -> Result<StoryContext, String> {
    let Some(value) = fact.extra.get("story_context") else {
        return Ok(StoryContext::default());
    };
    let context: StoryContext =
        serde_json::from_value(value.clone()).map_err(|_| "Invalid story context.")?;
    if [context.known_by.len(), context.relationships.len(), context.caused_by.len()]
        .into_iter()
        .any(|n| n > MAX_LINKS)
    {
        return Err("Choose at most 64 items in each story context list.".into());
    }
    let mut known = HashSet::new();
    for record in &context.known_by {
        if !valid_id(&record.entry_id) || !known.insert(&record.entry_id) {
            return Err("Choose a distinct viewpoint for each knowledge record.".into());
        }
        if record.learned_order.is_some_and(|n| n < 0) {
            return Err("Knowledge order must be a nonnegative integer.".into());
        }
        if fact.valid_from.is_some_and(|from| {
            record.learned_year < from
                || (record.learned_year == from
                    && record
                        .learned_order
                        .zip(fact.valid_from_order)
                        .is_some_and(|(known, start)| known < start))
        }) {
            return Err("A viewpoint cannot learn this fact before its start year or order.".into());
        }
    }
    let mut related = HashSet::new();
    for record in &context.relationships {
        if !valid_id(&record.entry_id)
            || record.entry_id == fact.entry_id
            || !related.insert(&record.entry_id)
        {
            return Err("Choose a distinct other entry for each relationship.".into());
        }
        if record.label.trim().is_empty()
            || record.label.trim() != record.label
            || record.label.chars().count() > 120
            || record.label.chars().any(char::is_control)
        {
            return Err("Use a single-line relationship label of 1 to 120 characters.".into());
        }
    }
    let mut causes = HashSet::new();
    for cause in &context.caused_by {
        if !valid_id(&cause.entry_id)
            || !valid_id(&cause.fact_id)
            || (cause.entry_id == fact.entry_id && cause.fact_id == fact.id)
            || !causes.insert(cause)
        {
            return Err("Choose distinct causes other than the fact itself.".into());
        }
    }
    Ok(context)
}

/// Keep only verified facts for graph traversal. Duplicate or disputed IDs cannot resolve.
/// Cache entry checks only for this operation, never between author decisions.
pub(super) struct FactGraph<'a> {
    root: Option<&'a Path>,
    project: Option<String>,
    entries: HashSet<String>,
    sources: HashMap<String, HashMap<String, WorldFact>>,
}

impl<'a> FactGraph<'a> {
    /// Ordinary projects with no annotations never need a manifest or linked-source read.
    pub(super) fn new(root: &'a Path) -> Self {
        Self { root: Some(root), project: None, entries: HashSet::new(), sources: HashMap::new() }
    }

    /// A bounded projection must never fall back to reading missing or over-budget owners.
    /// Include every sibling before deciding which facts can prove a cause.
    pub(super) fn from_snapshot(entries: HashSet<String>, facts: Vec<WorldFact>) -> Self {
        let mut sources = HashMap::<String, HashMap<String, WorldFact>>::new();
        let states = classify_facts(&facts, None);
        for (fact, state) in facts.into_iter().zip(states) {
            if state.eligible {
                sources.entry(fact.entry_id.clone()).or_default().insert(fact.id.clone(), fact);
            }
        }
        Self { root: None, project: None, entries, sources }
    }

    /// Verify identity and canonical file ownership. A deleted viewpoint or redirect cannot
    /// validate knowledge even if a caller still holds the old entry ID.
    fn entry(&mut self, id: &str) -> Result<(), String> {
        if !valid_id(id) {
            return Err(MISSING.into());
        }
        if self.entries.contains(id) {
            return Ok(());
        }
        let root = self.root.ok_or(MISSING)?;
        if self.entries.len() >= MAX_OWNERS {
            return Err(LIMIT.into());
        }
        if self.project.is_none() {
            self.project = Some(read_manifest(root)?.id);
        }
        let metadata =
            read_source_text(root, &format!("world/entries/{id}.json")).map_err(|_| MISSING)?;
        let entry: WorldEntry = serde_json::from_str(&metadata).map_err(|_| MISSING)?;
        let notes = format!("world/entries/{id}.md");
        let expected = root.canonicalize().map_err(|_| MISSING)?.join(&notes);
        if entry.id != id
            || Some(&entry.project_id) != self.project.as_ref()
            || Path::new(&entry.notes_path) != Path::new(&notes)
            || !expected.is_file()
            || expected.canonicalize().map_err(|_| MISSING)? != expected
        {
            return Err(MISSING.into());
        }
        self.entries.insert(id.to_string());
        Ok(())
    }

    /// Requiring an unambiguous accepted source prevents a proposal from proving causality.
    fn cause(&mut self, key: &FactCause) -> Result<&WorldFact, String> {
        self.entry(&key.entry_id)?;
        if !self.sources.contains_key(&key.entry_id) {
            let facts = read_world_facts(self.root.ok_or(BAD_CAUSE)?, &key.entry_id)
                .map_err(|_| BAD_CAUSE)?;
            if facts.len() > MAX_CHAIN {
                return Err(LIMIT.into());
            }
            let states = classify_facts(&facts, None);
            let source = facts
                .into_iter()
                .zip(states)
                .filter(|(_, s)| s.eligible)
                .map(|(fact, _)| (fact.id.clone(), fact))
                .collect();
            self.sources.insert(key.entry_id.clone(), source);
        }
        self.sources[&key.entry_id].get(&key.fact_id).ok_or_else(|| BAD_CAUSE.into())
    }

    /// Walk the proposed record first, so a new edge closing a cycle is detected even before
    /// publication. Carry the earliest downstream deadline through any undated intermediates.
    pub(super) fn verify(&mut self, fact: &WorldFact) -> Result<(), String> {
        self.entry(&fact.entry_id)?;
        let context = story_context(fact)?;
        let origin = FactCause { entry_id: fact.entry_id.clone(), fact_id: fact.id.clone() };
        let mut path = HashSet::from([origin]);
        let mut visited = HashMap::<FactCause, Deadline>::new();
        let mut stack = Vec::new();
        let mut remaining = MAX_CHAIN;
        self.enqueue(context, deadline_for(fact), &mut stack, &mut remaining)?;
        while let Some((key, deadline, returning)) = stack.pop() {
            if returning {
                path.remove(&key);
                visited.insert(key, deadline);
                continue;
            }
            if path.contains(&key) {
                return Err("These causes form a cycle.".into());
            }
            // A previously checked path with a tighter deadline covers this shared branch.
            if visited.get(&key).is_some_and(|known| *known <= deadline) {
                continue;
            }
            let source = self.cause(&key)?;
            if source
                .valid_from
                .is_some_and(|from| (from, source.valid_from_order.unwrap_or(0)) > deadline)
            {
                return Err("A cause cannot start after its effect.".into());
            }
            let next = deadline.min(deadline_for(source));
            let context = story_context(source)?;
            path.insert(key.clone());
            stack.push((key, deadline, true));
            self.enqueue(context, next, &mut stack, &mut remaining)?;
        }
        Ok(())
    }

    /// Validate noncausal targets once and budget actual edges before allocating stack entries.
    fn enqueue(
        &mut self,
        context: StoryContext,
        deadline: Deadline,
        stack: &mut Vec<(FactCause, Deadline, bool)>,
        remaining: &mut usize,
    ) -> Result<(), String> {
        for known in context.known_by {
            self.entry(&known.entry_id)?;
        }
        for relationship in context.relationships {
            self.entry(&relationship.entry_id)?;
        }
        *remaining = remaining.checked_sub(context.caused_by.len()).ok_or(LIMIT)?;
        stack.extend(context.caused_by.into_iter().map(|cause| (cause, deadline, false)));
        Ok(())
    }
}
