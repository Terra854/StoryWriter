//! Optional scene metadata lives in the existing chapter JSON. Read-only projection can
//! return unresolved choices without migrating a project or blocking ordinary prose edits.
use super::{scene_boundaries::ranges, scenes::Chapter};
use crate::models::{project_workspace::ProjectWorkspace, story_memory::source_version};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashSet};

/// A record binds a plan to a verified scene. The index is usable only for the bound source.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Record {
    pub id: String,
    pub index: Option<usize>,
    digest: String,
    prefix: String,
    suffix: String,
    /// An old record without multiplicity can be trusted only on its original source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    occurrences: Option<usize>,
    /// Two nonoverlapping, distinct quotations were unique together on the original source.
    #[serde(default)]
    unique_edges: bool,
    pub plan: Value,
    #[serde(flatten)]
    extra: BTreeMap<String, Value>,
}

/// A supported extension can be rewritten while retaining fields from other tools.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Collection {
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
            "time_order" => value.is_null() || value.as_u64().is_some_and(|n| n <= i32::MAX as u64),
            "year" | "offset" => {
                value.is_null() || value.as_i64().is_some_and(|n| i32::try_from(n).is_ok())
            }
            "participants" => value.as_array().is_some_and(|ids| ids.iter().all(Value::is_string)),
            _ => true,
        })
    })
}

impl Record {
    /// Only intentionally unwritten records bind the empty passage. A detached former scene
    /// retains the digest of nonempty prose even when the author clears its title or status.
    pub(crate) fn is_unwritten(&self) -> bool {
        self.index.is_none()
            && self.digest == source_version("")
            && self.prefix.is_empty()
            && self.suffix.is_empty()
    }

    /// A repeated original passage cannot identify a detached scene unambiguously.
    pub(crate) fn disputed(&self, current_counts: &BTreeMap<String, usize>) -> bool {
        self.index.is_none()
            && (self.occurrences.is_some_and(|n| n > 1)
                || current_counts.get(&self.digest).is_some_and(|n| *n > 1))
    }

    /// IDs are derived from the reviewed change and role so preview and apply agree.
    pub fn new(seed: &str, index: usize, plan: Value) -> Self {
        Self {
            id: source_version(seed),
            index: Some(index),
            digest: String::new(),
            prefix: String::new(),
            suffix: String::new(),
            occurrences: None,
            unique_edges: false,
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

/// Two disjoint quotations attest to the actual scene boundaries, not an embedded quotation.
/// Matching these keys once per passage avoids looking up every plan in every scene.
fn edges(text: &str) -> Option<(String, String)> {
    let mut chars = text.chars();
    let prefix: String = chars.by_ref().take(48).collect();
    let suffix: String = chars.rev().take(48).collect::<Vec<_>>().into_iter().rev().collect();
    (suffix.chars().count() == 48 && prefix != suffix).then_some((prefix, suffix))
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
        let mut quotations = BTreeMap::<_, Vec<usize>>::new();
        if !unchanged {
            for (i, span) in spans.iter().enumerate() {
                let text = &body[span.clone()];
                hashes.entry(source_version(text)).or_default().push(i);
                if let Some(key) = edges(text) {
                    quotations.entry(key).or_default().push(i);
                }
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
            } else if r.occurrences != Some(1) {
                r.index = None;
            } else if let Some(matches) = hashes.get(&r.digest) {
                r.index = (matches.len() == 1).then_some(matches[0]);
            } else if r.unique_edges {
                r.index = quotations
                    .get(&(r.prefix.clone(), r.suffix.clone()))
                    .filter(|matches| matches.len() == 1)
                    .map(|matches| matches[0]);
            } else {
                r.index = None;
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
        // Include even unplanned twins. A sole planned record does not prove unique prose.
        let mut counts = BTreeMap::<_, usize>::new();
        let mut pairs = BTreeMap::<_, usize>::new();
        for range in &spans {
            let text = &body[range.clone()];
            *counts.entry(source_version(text)).or_default() += 1;
            if let Some(key) = edges(text) {
                *pairs.entry(key).or_default() += 1;
            }
        }
        let mut seen = HashSet::new();
        for r in &mut self.records {
            if let Some(i) = r.index {
                if !seen.insert(i) {
                    return Err("Two plans would occupy one scene.".into());
                }
                r.bind(&body[spans.get(i).ok_or(INVALID)?.clone()]);
                r.occurrences = counts.get(&r.digest).copied();
                r.unique_edges = pairs.get(&(r.prefix.clone(), r.suffix.clone())) == Some(&1);
            }
        }
        raw["scene_structure"] = serde_json::to_value(self).map_err(|_| INVALID)?;
        Ok(())
    }
}

/// Preserve small edits to otherwise unchanged prose. A generic heading or shared
/// opening words are insufficient when the rest of the scene has been replaced.
fn minor_edit(a: &str, b: &str) -> bool {
    let shorter = a.chars().count().min(b.chars().count());
    let longer = a.chars().count().max(b.chars().count());
    let prefix = a.chars().zip(b.chars()).take_while(|(x, y)| x == y).count();
    let suffix = a
        .chars()
        .rev()
        .zip(b.chars().rev())
        .take(shorter - prefix)
        .take_while(|(x, y)| x == y)
        .count();
    shorter >= 4
        && (prefix + suffix) * 4 >= longer * 3
        && (prefix == shorter || suffix == shorter || (prefix > 0 && suffix > 0))
}

/// Reconcile ordinary prose edits only when there is evidence for a unique owner.
/// A plain replacement with no overlap remains unresolved rather than adopting unrelated text.
pub(crate) fn reconcile(raw: &mut Value, previous: &str, body: &str) {
    if raw.get("scene_structure").is_none() || previous == body {
        return;
    }
    // A legacy record lacks a count of unplanned twins. Reconstruct it only from a
    // verified original source. An already rewritten file cannot supply that evidence.
    if raw["scene_structure"]["records"].as_array().is_some_and(|records| {
        records.iter().any(|r| r["index"].is_number() && r["occurrences"].is_null())
    }) && raw["scene_structure"]["source"] == source_version(previous)
    {
        let Ok(mut verified) = Collection::read(raw, previous) else { return };
        if verified.store(raw, previous).is_err() {
            return;
        }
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
                    && old.iter().filter(|r| &previous[(*r).clone()] == a).count() == 1
                    && minor_edit(a, b)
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
    let unique_world = |id: &str| {
        let mut found = workspace.world_entries.iter().filter(|entry| entry.id == id);
        found.next().is_some_and(|entry| entry.project_id == workspace.project_id)
            && found.next().is_none()
    };
    let unique_event = |id: &str| {
        let mut found = workspace.timeline_events.iter().filter(|event| event.id == id);
        found.next().is_some_and(|event| event.project_id == workspace.project_id)
            && found.next().is_none()
    };
    for (key, v) in fields {
        let valid = match key.as_str() {
            "title" | "notes" | "status" => v.is_string(),
            "time_order" => v.is_null() || v.as_u64().is_some_and(|n| n <= i32::MAX as u64),
            "year" | "offset" => {
                v.is_null() || v.as_i64().is_some_and(|n| i32::try_from(n).is_ok())
            }
            "pov" | "location" => {
                v.is_null() || v.as_str().is_some_and(unique_world) || previous[key] == *v
            }
            "event" => v.is_null() || v.as_str().is_some_and(unique_event) || previous[key] == *v,
            "participants" => v.as_array().is_some_and(|ids| {
                let mut seen = HashSet::new();
                ids.iter().all(|val| {
                    val.as_str().is_some_and(|id| {
                        seen.insert(id)
                            && (unique_world(id)
                                || previous[key].as_array().is_some_and(|a| a.contains(val)))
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
    if !merged["time_order"].is_null() && merged["year"].is_null() && merged["event"].is_null() {
        return Err("Set a scene year or timeline event before its within-year order.".into());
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
    if let Some(id) = action["repair"].as_str() {
        // Unlike a deliberate reassignment from Outline, undo repair is evidence-only. A
        // matching caption, a partial quotation or an occupied slot cannot establish identity.
        let invalid =
            "No unique, unassigned original passage. Check the story outline before reassigning.";
        let record = collection.records.iter().find(|r| r.id == id).ok_or(invalid)?;
        if record.index.is_some()
            || record.is_unwritten()
            || record.occurrences != Some(1)
            || collection.records.iter().filter(|r| r.digest == record.digest).count() != 1
        {
            return Err(invalid.into());
        }
        let mut candidates = ranges(&chapter.body)
            .into_iter()
            .enumerate()
            .filter(|(_, span)| source_version(&chapter.body[span.clone()]) == record.digest);
        let (index, _) = candidates.next().ok_or(invalid)?;
        if candidates.next().is_some() || collection.records.iter().any(|r| r.index == Some(index))
        {
            return Err(invalid.into());
        }
        collection.records.iter_mut().find(|r| r.id == id).ok_or(invalid)?.index = Some(index);
        collection.store(&mut raw, &chapter.body)?;
        chapter.raw = super::structural::pretty(&raw)?;
        return Ok(());
    }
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

/// Keep unknown and zero distinct, including when editing only one property of a plan.
#[cfg(test)]
#[test]
fn authored_order_requires_a_date_and_survives_unrelated_plan_edits() -> Result<(), String> {
    use crate::services::project_store::project_lifecycle::{create_project, read_workspace};
    let temp = tempfile::tempdir().unwrap();
    let project = create_project(temp.path(), "Ordered scenes")?;
    let ws = read_workspace(&project.path)?;
    let empty = json!({});
    let plan = checked_plan(&json!({"year":-1, "time_order":0}), &empty, &ws)?;
    let updated = checked_plan(&json!({"title":"First"}), &plan, &ws)?;
    assert_eq!(updated["time_order"], 0);
    let cleared = checked_plan(&json!({"time_order":null}), &updated, &ws)?;
    assert!(cleared["time_order"].is_null());
    assert!(checked_plan(&json!({"time_order":0}), &empty, &ws).is_err());
    assert!(checked_plan(&json!({"year":null}), &plan, &ws).is_err());
    for invalid in [json!(-1), json!(1.2), json!(2147483648_u64), json!("2")] {
        assert!(checked_plan(&json!({"time_order":invalid}), &plan, &ws).is_err());
    }
    Ok(())
}
