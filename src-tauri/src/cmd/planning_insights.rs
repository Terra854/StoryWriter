//! Author-only relationship research. Read stored fact annotations, never infer an inverse
//! or promote a plan to canon. This command is independent of reader and provider projections.
use crate::{
    models::{
        story_memory::{make_anchor, ScenePolicy, SourceKey},
        world_entry::WorldEntry,
        world_fact::{StoryContext, WorldFact},
    },
    services::{
        project_store::atomic_write::read_consistent_bound,
        world_store::fact_policy::{
            classify_facts, classify_project_facts, fact_text, story_context,
        },
    },
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    collections::{HashMap, HashSet},
    fs,
    io::{ErrorKind, Read},
    path::Path,
};

const MIB: usize = 1024 * 1024;
const MAX_ENTRIES: usize = 256;
const MAX_FACTS: usize = 4096;
const MAX_ROWS: usize = 1024;

/// A date is optional for broad author research. An order or viewpoint always needs a date.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    project_path: String,
    project_id: String,
    resolved_root: String,
    cutoff: Option<i32>,
    cutoff_order: Option<i32>,
    viewpoint_id: Option<String>,
}

/// The global byte budget includes malformed input, even when an entry cannot be inspected.
fn bounded(path: &Path, left: &mut usize, cap: usize) -> Result<String, ()> {
    let meta = fs::symlink_metadata(path).map_err(|_| ())?;
    let limit = (*left).min(cap);
    if !meta.is_file() || meta.len() > limit as u64 {
        return Err(());
    }
    let mut bytes = Vec::new();
    fs::File::open(path)
        .and_then(|f| f.take(limit as u64 + 1).read_to_end(&mut bytes))
        .map_err(|_| ())?;
    *left = left.saturating_sub(bytes.len());
    if bytes.len() > limit {
        return Err(());
    }
    String::from_utf8(bytes).map_err(|_| ())
}

/// Only real world entries with the expected notes path can own a relationship.
pub(super) fn owner(dir: &Path, project: &str, id: &str, left: &mut usize) -> Result<String, ()> {
    if id.trim().is_empty()
        || id.len() > 256
        || id.contains(['/', '\\', ':'])
        || matches!(id, "." | "..")
    {
        return Err(());
    }
    let meta = bounded(&dir.join(format!("{id}.json")), left, MIB / 4)?;
    let entry: WorldEntry = serde_json::from_str(&meta).map_err(|_| ())?;
    if entry.id != id
        || entry.project_id != project
        || entry.name.len() > 1024
        || Path::new(&entry.notes_path) != Path::new(&format!("world/entries/{id}.md"))
        || !fs::symlink_metadata(dir.join(format!("{id}.md"))).is_ok_and(|m| m.is_file())
    {
        return Err(());
    }
    Ok(entry.name)
}

/// Refuse a partial owner. A late, unread conflicting claim could change the first row's authority.
pub(super) fn read_facts(
    dir: &Path,
    id: &str,
    left: &mut usize,
    remaining: usize,
) -> Result<Vec<WorldFact>, ()> {
    let file = dir.join(format!("{id}.facts.jsonl"));
    if matches!(fs::symlink_metadata(&file),Err(e) if e.kind()==ErrorKind::NotFound) {
        return Ok(vec![]);
    }
    let raw = bounded(&file, left, MIB)?;
    let mut facts = vec![];
    for line in raw.lines().filter(|line| !line.trim().is_empty()) {
        if facts.len() >= remaining.min(256) {
            return Err(());
        }
        let fact: WorldFact = serde_json::from_str(line).map_err(|_| ())?;
        if fact.entry_id != id || fact.id.len() > 256 {
            return Err(());
        }
        facts.push(fact);
    }
    Ok(facts)
}

/// Prevent the shared graph validator from opening an unbounded dependency. Check every
/// transitively referenced owner against this scan's complete, size-checked inventory first.
fn bounded_context(
    root: &StoryContext,
    entries: &HashMap<String, String>,
    contexts: &HashMap<(&str, &str), StoryContext>,
) -> bool {
    let mut pending = vec![root];
    let mut visited = HashSet::new();
    let mut links = 0;
    while let Some(context) = pending.pop() {
        links += context.known_by.len() + context.relationships.len() + context.caused_by.len();
        if links > 4096
            || context.known_by.iter().any(|r| !entries.contains_key(&r.entry_id))
            || context.relationships.iter().any(|r| !entries.contains_key(&r.entry_id))
        {
            return false;
        }
        for cause in &context.caused_by {
            let key = (cause.entry_id.as_str(), cause.fact_id.as_str());
            if visited.insert(key) {
                let Some(source) = contexts.get(&key) else { return false };
                pending.push(source);
            }
        }
    }
    true
}

/// Inspect a stable, sorted prefix only. Inventory, file sizes, parsed facts, outputs and
/// graph traversal each have separate bounds. No entry notes or chapter prose are read.
fn snapshot(root: &Path, request: &Request) -> Result<Value, String> {
    let dir = root.join("world/entries");
    if root.join("world").is_symlink() || dir.is_symlink() {
        return Err("Unsafe world folder.".into());
    }
    let missing = "Cannot inspect this world's entries.";
    let mut ids = vec![];
    for (i, file) in fs::read_dir(&dir).map_err(|_| missing)?.enumerate() {
        if i >= 8192 {
            return Err("World folder exceeds the inventory limit.".into());
        }
        let name = file.map_err(|_| missing)?.file_name();
        if let Some(id) = name.to_str().ok_or(missing)?.strip_suffix(".json") {
            ids.push(id.to_owned());
        }
    }
    ids.sort();
    let total = ids.len();
    let mut names = HashMap::new();
    let mut facts = Vec::new();
    let mut left = 12 * MIB;
    for id in ids.iter().take(MAX_ENTRIES) {
        let Ok(name) = owner(&dir, &request.project_id, id, &mut left) else { continue };
        let Ok(mut group) = read_facts(&dir, id, &mut left, MAX_FACTS - facts.len()) else {
            continue;
        };
        names.insert(id.clone(), name);
        facts.append(&mut group);
    }
    if request.viewpoint_id.as_ref().is_some_and(|v| !names.contains_key(v)) {
        return Err("The selected viewpoint is missing or outside this scan.".into());
    }
    let policy = request.cutoff.map(|year| ScenePolicy {
        mode: "scene".into(),
        cutoff: Some(year),
        cutoff_order: request.cutoff_order,
        viewpoint_id: request.viewpoint_id.clone(),
    });
    // Assess all sibling claims before dropping unlinked, hidden or disputed facts.
    let states = classify_facts(&facts, policy.as_ref());
    let mut contexts = HashMap::new();
    let mut duplicates = HashSet::new();
    let mut seen = HashSet::new();
    let mut malformed = false;
    for fact in &facts {
        let key = (fact.entry_id.as_str(), fact.id.as_str());
        if !seen.insert(key) {
            duplicates.insert(key);
            malformed = true;
        }
        match story_context(fact) {
            Ok(context) => {
                contexts.insert(key, context);
            }
            Err(_) => {
                malformed = true;
            }
        }
    }
    for key in &duplicates {
        contexts.remove(key);
    }
    let mut rows = vec![];
    let mut truncated = false;
    let mut output_bytes = 0usize;
    // Batch cause verification to share the existing graph's per-operation cache.
    let mut candidates = vec![];
    let mut verify = vec![];
    for (fact, state) in facts.iter().zip(states) {
        let Some(context) = contexts.get(&(fact.entry_id.as_str(), fact.id.as_str())) else {
            continue;
        };
        if context.relationships.is_empty() || (policy.is_some() && !state.eligible) {
            continue;
        }
        let safe = bounded_context(context, &names, &contexts);
        if !safe {
            malformed = true
        }
        let verification = if safe && state.eligible && !context.caused_by.is_empty() {
            verify.push(fact.clone());
            Some(verify.len() - 1)
        } else {
            None
        };
        candidates.push((fact, state, context, safe, verification));
    }
    let verified = classify_project_facts(root, &verify, policy.as_ref());
    'facts: for (fact, state, context, safe, verification) in candidates {
        let intact = safe && verification.is_none_or(|i| verified[i].eligible);
        if !intact {
            malformed = true;
        }
        if policy.is_some() && !intact {
            continue;
        }
        let text = fact_text(fact);
        let units = text.chars().take(160).map(char::len_utf16).sum();
        let anchor = make_anchor(
            SourceKey {
                project_id: request.project_id.clone(),
                kind: "world_fact".into(),
                story_id: None,
                document_id: fact.entry_id.clone(),
            },
            &fact.id,
            &names[&fact.entry_id],
            None,
            &text,
            0,
            units,
        );
        let Some(anchor) = anchor else {
            malformed = true;
            continue;
        };
        for relation in &context.relationships {
            if rows.len() >= MAX_ROWS {
                truncated = true;
                break 'facts;
            }
            // A future end is itself a spoiler in the dated perspective.
            let show_end = policy.as_ref().is_none_or(|p| {
                fact.valid_to.is_some_and(|year| {
                    p.compare_time(year, fact.valid_to_order).is_some_and(|cmp| !cmp.is_gt())
                })
            });
            let row = json!({
                "anchor":anchor,"target_id":relation.entry_id,"target":names.get(&relation.entry_id),
                "label":relation.label,"status":fact.status,
                "classification":if intact{state.classification.as_str()}else{"invalid"},
                "reason":if intact{state.reason.as_str()}else{"Missing or unverified linked record."},
                "from":fact.valid_from,"from_order":fact.valid_from_order,
                "to":show_end.then_some(fact.valid_to).flatten(),
                "to_order":show_end.then_some(fact.valid_to_order).flatten(),
            });
            output_bytes += row.to_string().len();
            if output_bytes > 2 * MIB {
                truncated = true;
                break 'facts;
            }
            rows.push(row);
        }
    }
    Ok(
        json!({"rows":rows,"checked":names.len(),"total":total,"truncated":truncated,"invalid":malformed}),
    )
}

/// Only the private planning panel calls this command. Broad history and dated research
/// must be requested separately. Nothing here is forwarded to model or reader views.
#[tauri::command]
pub async fn planning_insights(request: Request) -> Result<Value, String> {
    super::project::project_io(move || read(&request)).await
}

/// Bind the current project before scanning, including any pending recovery.
fn read(request: &Request) -> Result<Value, String> {
    if request.cutoff.is_none()
        && (request.cutoff_order.is_some() || request.viewpoint_id.is_some())
        || request.cutoff_order.is_some_and(|v| v < 0)
    {
        return Err("Choose a year before a viewpoint or within-year order.".into());
    }
    let root = Path::new(&request.project_path);
    if root.join("revisions").is_symlink()
        || !fs::symlink_metadata(root.join("storywriter.project.json"))
            .is_ok_and(|m| m.is_file() && m.len() <= MIB as u64)
    {
        return Err("Project details unavailable.".into());
    }
    read_consistent_bound(root, &request.project_id, Path::new(&request.resolved_root), || {
        snapshot(root, request)
    })
}

#[cfg(test)]
#[path = "planning_insights_tests.rs"]
mod tests;
