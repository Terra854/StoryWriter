//! Author-only, bounded world-state snapshots. Only eligible fact excerpts cross the bridge.
use super::planning_insights::{owner, read_facts};
use crate::{
    models::{
        story_memory::{make_anchor, ScenePolicy, SourceKey},
        world_fact::WorldFact,
    },
    services::{
        project_store::atomic_write::read_consistent_bound,
        world_store::fact_policy::{classify_snapshot_facts, fact_text, story_context},
    },
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    path::Path,
};

const MAX_LANES: usize = 4;
const MAX_ROWS: usize = 24;
const MAX_ENTRIES: usize = 128;
const MAX_FACTS: usize = 2048;
const MIB: usize = 1024 * 1024;

/// The subject of each lane and the character who can know it are independent identities.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    project_path: String,
    project_id: String,
    resolved_root: String,
    entry_ids: Vec<String>,
    year: i32,
    cutoff_order: Option<i32>,
    viewpoint_id: Option<String>,
}

/// Run file reads on the shared project worker. This is never a model or reader projection.
#[tauri::command]
pub async fn world_state_lanes(request: Request) -> Result<Value, String> {
    super::project::project_io(move || read(&request)).await
}

/// Validate the selection before opening any referenced entry.
fn read(request: &Request) -> Result<Value, String> {
    let root = Path::new(&request.project_path);
    if request.entry_ids.is_empty()
        || request.entry_ids.len() > MAX_LANES
        || request.entry_ids.iter().collect::<HashSet<_>>().len() != request.entry_ids.len()
        || request.cutoff_order.is_some_and(|n| n < 0)
        || request
            .entry_ids
            .iter()
            .chain(request.viewpoint_id.iter())
            .any(|id| id.is_empty() || id.len() > 256)
    {
        return Err("Choose one to four distinct entries and a valid cutoff.".into());
    }
    if root.join("revisions").is_symlink()
        || !std::fs::symlink_metadata(root.join("storywriter.project.json"))
            .is_ok_and(|m| m.is_file() && m.len() <= MIB as u64)
    {
        return Err("Project details unavailable.".into());
    }
    read_consistent_bound(root, &request.project_id, Path::new(&request.resolved_root), || {
        snapshot(root, request)
    })
}

/// Capture requested subjects first, then follow only explicitly recorded links. Loading an
/// entry's metadata can validate a viewpoint or target, but only causes require its facts.
fn snapshot(root: &Path, request: &Request) -> Result<Value, String> {
    let dir = root.join("world/entries");
    if root.join("world").is_symlink() || dir.is_symlink() {
        return Err("Unsafe world folder.".into());
    }
    let mut left = 8 * MIB;
    let mut names = HashMap::new();
    let mut visited = HashSet::new();
    let mut partial = false;
    let mut pending = request.entry_ids.clone();
    let mut queued = pending.iter().cloned().collect::<HashSet<_>>();
    let mut facts = Vec::new();
    let mut inventory = Vec::new();
    let mut ranges = Vec::new();
    let mut skipped = Vec::new();
    for id in request.viewpoint_id.iter().chain(request.entry_ids.iter()) {
        if visited.insert(id.clone()) {
            if let Ok(name) = owner(&dir, &request.project_id, id, &mut left) {
                names.insert(id.clone(), name);
            }
        }
    }
    if request.viewpoint_id.as_ref().is_some_and(|v| !names.contains_key(v)) {
        return Err("The selected viewpoint could not be verified. Refresh the project.".into());
    }
    let mut i = 0;
    while i < pending.len() {
        let id = pending[i].clone();
        let selected = i < request.entry_ids.len();
        i += 1;
        let Some(name) = names.get(&id) else {
            if selected {
                skipped.push(id);
            }
            continue;
        };
        // Never classify a prefix of a fact file. A skipped claim might dispute a visible one.
        let Ok(group) = read_facts(&dir, &id, &mut left, MAX_FACTS - inventory.len()) else {
            if selected {
                skipped.push(id);
            } else {
                partial = true;
            }
            continue;
        };
        if selected {
            let start = facts.len();
            facts.extend(group.iter().cloned());
            ranges.push((id.clone(), name.clone(), start..facts.len()));
        }
        for fact in &group {
            let Ok(context) = story_context(fact) else { continue };
            for target in context
                .known_by
                .iter()
                .map(|r| &r.entry_id)
                .chain(context.relationships.iter().map(|r| &r.entry_id))
                .chain(context.caused_by.iter().map(|r| &r.entry_id))
            {
                if visited.contains(target) {
                    continue;
                }
                if visited.len() >= MAX_ENTRIES || target.len() > 256 {
                    partial = true;
                    continue;
                }
                visited.insert(target.clone());
                if let Ok(name) = owner(&dir, &request.project_id, target, &mut left) {
                    names.insert(target.clone(), name);
                } else {
                    partial = true;
                }
            }
            for cause in context.caused_by {
                if names.contains_key(&cause.entry_id) && queued.insert(cause.entry_id.clone()) {
                    pending.push(cause.entry_id);
                }
            }
        }
        inventory.extend(group);
    }
    let policy = ScenePolicy {
        mode: "scene".into(),
        cutoff: Some(request.year),
        cutoff_order: request.cutoff_order,
        viewpoint_id: request.viewpoint_id.clone(),
    };
    let states = classify_snapshot_facts(&facts, &policy, names.into_keys().collect(), inventory);
    let mut lanes = Vec::new();
    for (id, name, range) in ranges {
        let mut withheld = BTreeMap::<&str, usize>::new();
        let mut rows = Vec::new();
        let mut omitted = 0;
        for index in range {
            let state = &states[index];
            if !state.eligible {
                *withheld.entry(state.classification.as_str()).or_default() += 1;
                continue;
            }
            if rows.len() >= MAX_ROWS {
                omitted += 1;
                continue;
            }
            let fact = &facts[index];
            let Some(anchor) = anchor(request, fact, &name) else {
                omitted += 1;
                continue;
            };
            // No future boundaries, hidden relationships, other viewpoints or source notes.
            rows.push(json!({"known":state.viewpoint_known,"anchor":anchor,"reason":state.reason}));
        }
        lanes.push(json!({"id":id,"name":name,"rows":rows,"withheld":withheld,"omitted":omitted}));
    }
    Ok(json!({"lanes":lanes,"skipped":skipped,"partial":partial}))
}

/// Use the same normalized fact spelling and UTF-16 source coordinates as evidence navigation.
fn anchor(
    request: &Request,
    fact: &WorldFact,
    name: &str,
) -> Option<crate::models::story_memory::EvidenceAnchor> {
    let text = fact_text(fact);
    let end = text.chars().take(160).map(char::len_utf16).sum();
    make_anchor(
        SourceKey {
            project_id: request.project_id.clone(),
            kind: "world_fact".into(),
            story_id: None,
            document_id: fact.entry_id.clone(),
        },
        &fact.id,
        name,
        None,
        &text,
        0,
        end,
    )
}

#[cfg(test)]
#[path = "world_state_lanes_tests.rs"]
mod tests;
