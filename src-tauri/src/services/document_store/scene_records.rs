//! Optional scene metadata lives in the existing chapter JSON. Read-only projection can
//! return unresolved choices without migrating a project or blocking ordinary prose edits.
use super::{scene_boundaries::ranges, scenes::Chapter};
use crate::models::{project_workspace::ProjectWorkspace, story_memory::source_version};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashSet};

/// A record binds a plan to a verified scene. The index is usable only for the bound source.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Record {
    pub id: String,
    pub index: Option<usize>,
    digest: String,
    prefix: String,
    suffix: String,
    pub plan: Value,
    #[serde(flatten)]
    extra: BTreeMap<String, Value>,
}

/// A supported extension can be rewritten while retaining fields from other tools.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Collection {
    schema: u32,
    source: String,
    pub records: Vec<Record>,
    #[serde(flatten)]
    extra: BTreeMap<String, Value>,
}

const INVALID: &str =
    "Scene data needs repair or a newer version. The manuscript is still available.";

/// Reject malformed known fields before projecting them into controls. Preserve extensions.
fn readable_plan(plan: &Value) -> bool {
    plan.as_object().is_some_and(|fields| {
        fields.iter().all(|(key, value)| match key.as_str() {
            "title" | "notes" | "status" => value.is_string(),
            "pov" | "location" | "event" => value.is_null() || value.is_string(),
            "year" | "offset" => {
                value.is_null() || value.as_i64().is_some_and(|n| i32::try_from(n).is_ok())
            }
            "participants" => value.as_array().is_some_and(|ids| ids.iter().all(Value::is_string)),
            _ => true,
        })
    })
}

impl Record {
    /// IDs are derived from the reviewed change and role so preview and apply agree.
    pub fn new(seed: &str, index: usize, plan: Value) -> Self {
        Self {
            id: source_version(seed),
            index: Some(index),
            digest: String::new(),
            prefix: String::new(),
            suffix: String::new(),
            plan,
            extra: BTreeMap::new(),
        }
    }

    /// Save short quotation evidence for external changes without duplicating the chapter.
    fn bind(&mut self, text: &str) {
        self.digest = source_version(text);
        self.prefix = text.chars().take(48).collect();
        self.suffix = text.chars().rev().take(48).collect::<Vec<_>>().into_iter().rev().collect();
    }
}

impl Collection {
    /// A changed source can relocate a unique match. Repeated prose always requires review.
    pub fn read(raw: &Value, body: &str) -> Result<Self, String> {
        let Some(data) = raw.get("scene_structure") else {
            return Ok(Self {
                schema: 1,
                source: source_version(body),
                records: Vec::new(),
                extra: BTreeMap::new(),
            });
        };
        let mut collection: Self = serde_json::from_value(data.clone()).map_err(|_| INVALID)?;
        let mut ids = HashSet::new();
        if collection.schema != 1
            || collection.records.iter().any(|r| {
                r.id.is_empty()
                    || !ids.insert(r.id.clone())
                    || !readable_plan(&r.plan)
                    || r.digest.is_empty()
            })
        {
            return Err(INVALID.into());
        }
        let spans = ranges(body);
        let unchanged = collection.source == source_version(body);
        // A short quote inside another passage is insufficient to establish ownership.
        let mut hashes = BTreeMap::<String, Vec<usize>>::new();
        if !unchanged {
            for (i, span) in spans.iter().enumerate() {
                hashes.entry(source_version(&body[span.clone()])).or_default().push(i);
            }
        }
        let mut seen = HashSet::new();
        let mut disputed = HashSet::new();
        for r in &mut collection.records {
            if unchanged {
                if r.index.is_some_and(|i| {
                    spans.get(i).is_none_or(|s| source_version(&body[s.clone()]) != r.digest)
                }) {
                    r.index = None;
                }
            } else if r.index.is_none() {
                // Never silently assign a planned or disputed scene on a subsequent save.
                continue;
            } else if let Some(matches) = hashes.get(&r.digest) {
                r.index = (matches.len() == 1).then_some(matches[0]);
            } else {
                let mut candidates = spans.iter().enumerate().filter(|(_, s)| {
                    let text = &body[(*s).clone()];
                    r.prefix.chars().count() >= 12
                        && r.suffix.chars().count() >= 12
                        && text
                            .find(&r.prefix)
                            .zip(text.rfind(&r.suffix))
                            .is_some_and(|(a, b)| a <= b)
                });
                r.index = candidates.next().map(|(i, _)| i).filter(|_| candidates.next().is_none());
            }
            if let Some(i) = r.index {
                if !seen.insert(i) {
                    disputed.insert(i);
                }
            }
        }
        for record in &mut collection.records {
            if record.index.is_some_and(|i| disputed.contains(&i)) {
                record.index = None;
            }
        }
        Ok(collection)
    }

    /// Only explicit structure edits may assign a new owner or change scene order.
    pub fn store(&mut self, raw: &mut Value, body: &str) -> Result<(), String> {
        let spans = ranges(body);
        self.source = source_version(body);
        let mut seen = HashSet::new();
        for r in &mut self.records {
            if let Some(i) = r.index {
                if !seen.insert(i) {
                    return Err("Two plans would occupy one scene.".into());
                }
                r.bind(&body[spans.get(i).ok_or(INVALID)?.clone()]);
            }
        }
        raw["scene_structure"] = serde_json::to_value(self).map_err(|_| INVALID)?;
        Ok(())
    }
}

/// Reconcile ordinary prose edits only when there is evidence for a unique owner.
/// A plain replacement with no overlap remains unresolved rather than adopting unrelated text.
pub(crate) fn reconcile(raw: &mut Value, previous: &str, body: &str) {
    if raw.get("scene_structure").is_none() || previous == body {
        return;
    }
    let Ok(mut next) = Collection::read(raw, body) else { return };
    let old = ranges(previous);
    let new = ranges(body);
    if old.len() == new.len() {
        if let Ok(before) = Collection::read(raw, previous) {
            // A single edited passage surrounded by unchanged siblings can retain identity
            // when its words still overlap. Never infer ownership across a split or reorder.
            let changes: Vec<_> = old
                .iter()
                .zip(&new)
                .enumerate()
                .filter(|(_, (a, b))| previous[(*a).clone()] != body[(*b).clone()])
                .map(|(i, _)| i)
                .collect();
            if let [i] = changes.as_slice() {
                let a = &previous[old[*i].clone()];
                let b = &body[new[*i].clone()];
                let distinct = new.iter().filter(|r| &body[(*r).clone()] == b).count() == 1;
                if distinct
                    && a.chars().count().min(b.chars().count()) >= 4
                    && old.iter().filter(|r| &previous[(*r).clone()] == a).count() == 1
                    && (a.starts_with(b)
                        || b.starts_with(a)
                        || a.ends_with(b)
                        || b.ends_with(a)
                        || a.chars().zip(b.chars()).take_while(|(x, y)| x == y).count() >= 8)
                {
                    for (r, prior) in next.records.iter_mut().zip(before.records) {
                        if r.index.is_none() && prior.index == Some(*i) {
                            r.index = Some(*i);
                        }
                    }
                }
            }
        }
    }
    let _ = next.store(raw, body);
}

/// Decode a chapter without discarding compatible extensions.
pub(super) fn metadata(c: &Chapter) -> Result<Value, String> {
    serde_json::from_str(&c.raw).map_err(|_| INVALID.into())
}

/// Validate typed planning fields against the current project. Existing missing references
/// can be kept deliberately while an author repairs a different field.
fn checked_plan(
    plan: &Value,
    previous: &Value,
    workspace: &ProjectWorkspace,
) -> Result<Value, String> {
    let fields = plan.as_object().ok_or("Missing scene details.")?;
    let mut merged = previous.clone();
    for (key, v) in fields {
        let valid = match key.as_str() {
            "title" | "notes" | "status" => v.is_string(),
            "year" | "offset" => {
                v.is_null() || v.as_i64().is_some_and(|n| i32::try_from(n).is_ok())
            }
            "pov" | "location" => {
                v.is_null()
                    || v.as_str()
                        .is_some_and(|id| workspace.world_entries.iter().any(|e| e.id == id))
                    || previous[key] == *v
            }
            "event" => {
                v.is_null()
                    || v.as_str()
                        .is_some_and(|id| workspace.timeline_events.iter().any(|e| e.id == id))
                    || previous[key] == *v
            }
            "participants" => v.as_array().is_some_and(|ids| {
                ids.iter().all(|val| {
                    val.as_str().is_some_and(|id| {
                        workspace.world_entries.iter().any(|e| e.id == id)
                            || previous[key].as_array().is_some_and(|a| a.contains(val))
                    })
                })
            }),
            _ => false,
        };
        if !valid {
            return Err(format!("Check the scene {key} and refresh its references."));
        }
        merged[key] = v.clone();
    }
    if !merged["year"].is_null() && !merged["event"].is_null() {
        return Err("Choose a year or an event.".into());
    }
    Ok(merged)
}

/// Create or edit a plan, or deliberately reassign a previously unresolved record.
pub(super) fn edit_plan(
    chapter: &mut Chapter,
    action: &Value,
    seed: &str,
    workspace: &ProjectWorkspace,
) -> Result<(), String> {
    let mut raw = metadata(chapter)?;
    let mut collection = Collection::read(&raw, &chapter.body)?;
    if action["unwritten"] == true {
        let title = action["title"]
            .as_str()
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .ok_or("Give the planned scene a working title.")?;
        let mut record = Record::new(seed, 0, json!({"title":title,"status":"Planned"}));
        record.index = None;
        record.bind("");
        collection.records.push(record);
        collection.store(&mut raw, &chapter.body)?;
        chapter.raw = super::structural::pretty(&raw)?;
        return Ok(());
    }
    let index = action["index"].as_u64().map(|n| n as usize).ok_or("Select a scene.")?;
    if index >= ranges(&chapter.body).len() {
        return Err("This scene is no longer available.".into());
    }
    if let Some(id) = action["reassign"].as_str() {
        if let Some(pos) = collection.records.iter().position(|r| r.index == Some(index)) {
            let target = &collection.records[pos];
            if target.plan != json!({}) || !target.extra.is_empty() {
                return Err("This scene already has a plan.".into());
            }
            // The empty generated identity remains recoverable through the reviewed group.
            collection.records.remove(pos);
        }
        let r = collection
            .records
            .iter_mut()
            .find(|r| r.index.is_none() && r.id == id)
            .ok_or(INVALID)?;
        r.index = Some(index);
    } else if let Some(r) = collection.records.iter_mut().find(|r| r.index == Some(index)) {
        r.plan = checked_plan(&action["plan"], &r.plan, workspace)?;
    } else {
        let plan = checked_plan(&action["plan"], &json!({}), workspace)?;
        collection.records.push(Record::new(seed, index, plan));
    }
    collection.store(&mut raw, &chapter.body)?;
    chapter.raw = super::structural::pretty(&raw)?;
    Ok(())
}
