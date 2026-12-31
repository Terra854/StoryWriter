//! Reviewed identity edits. Only the five author-facing metadata fields can change here.
use super::{
    check_version, publish_entry, read_world_categories, snapshot, SaveTransaction, WorldEntry,
    WorldEntryDetailsResponse,
};
use crate::models::{story_memory::source_version, world_category::WorldCategory};
use crate::services::world_store::create_world_entries::verified_entries;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, HashSet},
    path::Path,
};

#[cfg(test)]
#[path = "metadata_tests.rs"]
mod tests;

/// The chosen category is a reviewed record. Never infer a new owner from a reused ID.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub project_path: String,
    pub project_id: String,
    pub resolved_root: String,
    pub entry_id: String,
    pub expected_disk_version: String,
    pub category: WorldCategory,
    pub name: String,
    pub aliases: Vec<String>,
    pub status: String,
    pub summary: String,
    pub collision_review: Option<String>,
}

/// Show each conflicting owner even when several entries have the same display name.
#[derive(Debug, Serialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct Collision {
    pub label: String,
    pub entry_id: String,
    pub name: String,
}

/// Sharing a label is allowed only after acknowledging this exact set of competing owners.
#[derive(Debug, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Outcome {
    Review { collisions: Vec<Collision>, token: String },
    Saved { record: Box<WorldEntryDetailsResponse> },
}

/// Match search's per-scalar Unicode lowercasing. Ordinary commas, newlines and accents
/// belong to the aliases themselves and must survive a round trip.
fn key(label: &str) -> String {
    label.trim().chars().flat_map(char::to_lowercase).collect()
}

/// Validate only changed fields, leaving unusual legacy labels and statuses intact when
/// an author edits an unrelated summary. This operation cannot grant authority to a fact.
fn proposed(entry: &WorldEntry, request: &Request) -> Result<WorldEntry, String> {
    let mut next = entry.clone();
    next.category_id = request.category.id.clone();
    if request.name != entry.name {
        next.name = request.name.trim().to_owned();
    }
    if next.name.trim().is_empty() {
        return Err("Enter an entry name.".into());
    }
    if request.status != entry.status {
        if !matches!(request.status.as_str(), "draft" | "proposed" | "canon") {
            return Err("Choose Draft, Proposed or Canon.".into());
        }
        next.status = request.status.clone();
    }
    if request.aliases != entry.aliases {
        next.aliases = request.aliases.iter().map(|label| label.trim().to_owned()).collect();
    }
    if next.aliases != entry.aliases || next.name != entry.name {
        let mut names = HashSet::from([key(&next.name)]);
        for alias in &next.aliases {
            if alias.trim().is_empty() || !names.insert(key(alias)) {
                return Err("Use distinct nonblank aliases, different from the entry name.".into());
            }
        }
    }
    next.summary = request.summary.clone();
    Ok(next)
}

/// A concurrent change to a competing alias must invalidate confirmation. A duplicate
/// identity is never a legitimate shared label, even if its two spellings match.
fn conflicts(root: &Path, next: &WorldEntry) -> Result<Vec<Collision>, String> {
    let labels: BTreeMap<_, _> =
        std::iter::once(&next.name).chain(&next.aliases).map(|name| (key(name), name)).collect();
    let mut matches = Vec::new();
    let mut owners = HashSet::new();
    // The normal display projection can skip unreadable rows. It cannot prove a name
    // is unique or that a reviewed collision set still contains every competing entry.
    for peer in verified_entries(root, &next.project_id)? {
        if peer.project_id != next.project_id
            || peer.id.trim().is_empty()
            || !owners.insert(peer.id.clone())
        {
            return Err(
                "Repair ambiguous or foreign world entry identities before editing details.".into(),
            );
        }
        if peer.id == next.id {
            continue;
        }
        for label in std::iter::once(&peer.name).chain(&peer.aliases) {
            if let Some(shared) = labels.get(&key(label)) {
                matches.push(Collision {
                    label: (*shared).clone(),
                    entry_id: peer.id.clone(),
                    name: peer.name.clone(),
                });
            }
        }
    }
    if !owners.contains(&next.id) {
        return Err("Refresh the missing world entry.".into());
    }
    matches.sort();
    matches.dedup();
    Ok(matches)
}

/// Recheck the complete entry version and its reviewed category under the project lock.
/// A collision review returns before publication. The next attempt evaluates all guards again.
pub fn save(request: Request) -> Result<Outcome, String> {
    let root = Path::new(&request.project_path);
    let tx = SaveTransaction::begin_review(
        root,
        &request.project_id,
        Path::new(&request.resolved_root),
    )?;
    let current = snapshot(root, &request.entry_id)?;
    if current.entry.project_id != request.project_id
        || request.category.project_id != request.project_id
    {
        return Err("The entry or category belongs to a different project.".into());
    }
    check_version(Some(&request.expected_disk_version), &current.version)?;
    let categories = read_world_categories(root)?;
    let mut selected = categories.iter().filter(|category| category.id == request.category.id);
    if request.category.id.trim().is_empty()
        || selected.next() != Some(&request.category)
        || selected.next().is_some()
    {
        return Err(
            "save_conflict: The category changed. Refresh the project and review it again.".into(),
        );
    }
    let entry = proposed(&current.entry, &request)?;
    let collisions = conflicts(root, &entry)?;
    if !collisions.is_empty() || request.collision_review.is_some() {
        let token = source_version(
            &json!([request.resolved_root, current.version, request.category, entry, collisions])
                .to_string(),
        );
        if let Some(review) = request.collision_review {
            if review != token {
                return Err(
                    "save_conflict: The shared labels changed. Review the entry again.".into()
                );
            }
        } else {
            return Ok(Outcome::Review { collisions, token });
        }
    }
    let mut raw: Value =
        serde_json::from_str(&current.metadata).map_err(|_| "Invalid world entry metadata.")?;
    let fields = raw.as_object_mut().ok_or("Invalid world entry metadata.")?;
    let old = json!(current.entry);
    let next = json!(entry);
    for field in ["name", "aliases", "category_id", "status", "summary"] {
        if old[field] != next[field] {
            fields.insert(field.to_string(), next[field].clone());
        }
    }
    let metadata = if entry == current.entry {
        current.metadata.clone()
    } else {
        serde_json::to_string_pretty(&raw).map_err(|e| e.to_string())?
    };
    let notes = current.notes.clone();
    let facts = current.raw_facts.clone();
    // publish_entry records the exact before-image and guards absent companions without
    // synthesizing empty facts, rewriting notes, or accepting an AI proposal.
    let (record, _) = publish_entry(
        tx,
        root,
        current,
        metadata,
        notes,
        facts,
        "manual",
        "Edited world entry details",
    )?;
    Ok(Outcome::Saved { record: Box::new(record) })
}
