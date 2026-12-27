//! Structural changes have one verified history group across all affected chapters.
//! Ordinary manuscript history cannot restore one half of a transfer independently.
use super::{
    scene_records::{edit_plan, metadata, Collection},
    scenes::Chapter,
};
use crate::services::project_store::{
    atomic_write::{check_version, disk_version, SaveTransaction},
    project_lifecycle::{manuscript_metadata_path, now_rfc3339, read_document, read_workspace},
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::HashSet, fs, path::Path};

/// A history row stores exact before-images. An inverse is itself another reviewed operation.
#[derive(Serialize, Deserialize)]
struct Group {
    project: String,
    story: String,
    created: String,
    kind: String,
    before: Vec<BeforeImage>,
    after: Vec<String>,
}

/// Full legacy images remain readable. When only metadata changed, the exact
/// unchanged body is available from the guarded chapter during reversal.
#[derive(Serialize, Deserialize)]
struct BeforeImage {
    id: String,
    raw: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    body: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    body_version: Option<String>,
}

const DAMAGED: &str =
    "Scene history could not be verified. Keep the original files and inspect a backup.";

/// The filename binds the immutable record to its original bytes.
fn load_group(root: &Path, id: &str) -> Result<Group, String> {
    if id.len() != 64 || !id.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err(DAMAGED.into());
    }
    let folder = root.join("revisions/patches");
    let path = folder.join(format!("{id}.scene.json"));
    if root.join("revisions").is_symlink() || folder.is_symlink() || path.is_symlink() {
        return Err(DAMAGED.into());
    }
    let raw = fs::read_to_string(path).map_err(|_| DAMAGED)?;
    if disk_version(&[Some(&raw)]) != id {
        return Err(DAMAGED.into());
    }
    let row: Group = serde_json::from_str(&raw).map_err(|_| DAMAGED)?;
    if row.before.len() != row.after.len() || !(1..=2).contains(&row.before.len()) {
        return Err(DAMAGED.into());
    }
    if row.before.iter().any(|image| image.body.is_some() == image.body_version.is_some()) {
        return Err(DAMAGED.into());
    }
    Ok(row)
}

/// Read at most 20 immutable records per page. File time is only a navigation
/// hint. The digest and the qualified owners still gate every displayed action.
pub fn history_page(
    root: &Path,
    project: &str,
    story: &str,
    offset: usize,
) -> Result<Value, String> {
    super::scenes::verify_story(root, project, story)?;
    let folder = root.join("revisions/patches");
    if folder.is_symlink() || root.join("revisions").is_symlink() {
        return Err(DAMAGED.into());
    }
    let mut files = vec![];
    if folder.exists() {
        for file in fs::read_dir(folder).map_err(|_| DAMAGED)? {
            let file = file.map_err(|_| DAMAGED)?;
            let name = file.file_name();
            if let Some(id) = name.to_str().and_then(|s| s.strip_suffix(".scene.json")) {
                files.push((file.metadata().and_then(|m| m.modified()).ok(), id.to_owned()));
            }
        }
    }
    files.sort_unstable_by(|a, b| b.cmp(a));
    let mut rows = vec![];
    let mut warning = None;
    for (_, id) in files.iter().skip(offset).take(20) {
        match load_group(root, id) {
            Ok(group) if group.project == project && group.story == story => {
                rows.push(summary(id, &group))
            }
            Ok(_) => {}
            Err(_) => warning = Some(DAMAGED),
        }
    }
    let next = offset.saturating_add(20);
    Ok(json!({"history":rows,"warning":warning,"next":(next<files.len()).then_some(next)}))
}

/// Summaries exclude manuscript bodies and private plan fields.
fn summary(id: &str, group: &Group) -> Value {
    json!({"id":id,"kind":group.kind,"created":group.created,"owners":group.before.iter().map(|c|&c.id).collect::<Vec<_>>(),"versions":group.after})
}

/// Only return summaries, keeping historic prose out of unrelated view models.
pub(super) fn history(root: &Path, project: &str, story: &str) -> Result<Vec<Value>, String> {
    let folder = root.join("revisions/patches");
    if !folder.exists() {
        return Ok(vec![]);
    }
    if folder.is_symlink() || root.join("revisions").is_symlink() {
        return Err(DAMAGED.into());
    }
    let mut rows = Vec::new();
    for file in fs::read_dir(folder).map_err(|_| DAMAGED)? {
        let name = file.map_err(|_| DAMAGED)?.file_name();
        let Some(id) = name.to_str().and_then(|s| s.strip_suffix(".scene.json")) else { continue };
        let group = load_group(root, id)?;
        if group.project == project && group.story == story {
            rows.push(summary(id, &group));
        }
    }
    rows.sort_by(|a, b| b["created"].as_str().cmp(&a["created"].as_str()));
    Ok(rows)
}

/// Stage each path once, including the entire verified reversal group in the save journal.
fn publish(
    root: &Path,
    tx: &mut SaveTransaction<'_>,
    project: &str,
    story: &str,
    kind: &str,
    before: &[Chapter],
    after: &[Chapter],
) -> Result<(), String> {
    let group = Group {
        project: project.into(),
        story: story.into(),
        kind: kind.into(),
        created: now_rfc3339(),
        before: before
            .iter()
            .zip(after)
            .map(|(old, new)| BeforeImage {
                id: old.id.clone(),
                raw: old.raw.clone(),
                body: (old.body != new.body).then(|| old.body.clone()),
                body_version: (old.body == new.body).then(|| disk_version(&[Some(&old.body)])),
            })
            .collect(),
        after: after.iter().map(Chapter::version).collect(),
    };
    let raw = serde_json::to_string(&group).map_err(|e| e.to_string())?;
    let id = disk_version(&[Some(&raw)]);
    let path = root.join("revisions/patches").join(format!("{id}.scene.json"));
    // The same reversal may recur within the same second. Reuse only identical bytes.
    let existing = crate::services::project_store::atomic_write::read_optional(&path)?;
    if existing.as_ref().is_some_and(|s| s != &raw) {
        return Err(DAMAGED.into());
    }
    tx.stage(&path, existing, raw)?;
    for (old, new) in before.iter().zip(after) {
        let path = manuscript_metadata_path(root, story, &old.id)?;
        tx.stage(&path.with_extension("md"), Some(old.body.clone()), new.body.clone())?;
        tx.stage(&path, Some(old.raw.clone()), new.raw.clone())?;
    }
    Ok(())
}

/// Build the same change for preview and application. A token binds intent and exact rendered
/// versions. The renderer never supplies replacement files or a trusted history path.
pub fn review(root: &Path, request: &Value, approval: Option<&str>) -> Result<Value, String> {
    let project = request["project"].as_str().ok_or("Missing project.")?;
    let story = request["story"].as_str().ok_or("Missing story.")?;
    let action = &request["action"];
    let kind = action["kind"].as_str().ok_or("Choose an operation.")?;
    let guards = request["guards"]
        .as_array()
        .filter(|v| (1..=2).contains(&v.len()))
        .ok_or("Review the affected chapters.")?;
    let tx = if approval.is_some() { Some(SaveTransaction::begin(root)?) } else { None };
    let workspace = read_workspace(root)?;
    if project != workspace.project_id
        || !workspace.stories.iter().any(|s| s.id == story && s.project_id == project)
    {
        return Err("Story identity changed.".into());
    }
    let mut before = vec![];
    let mut owners = HashSet::new();
    for guard in guards {
        let id = guard["id"].as_str().ok_or("Missing owner.")?;
        if !owners.insert(id)
            || workspace.documents.iter().filter(|d| d.id == id && d.story_id == story).count() != 1
        {
            return Err("Invalid or ambiguous chapter owner.".into());
        }
        let c = Chapter::load(root, story, id)?;
        check_version(
            Some(guard["version"].as_str().ok_or("Missing chapter version.")?),
            &c.version(),
        )?;
        before.push(c);
    }
    let mut after = before.clone();
    let intent = request.to_string();
    let seed = disk_version(&[Some(&intent)]);
    match kind {
        "plan" if after.len() == 1 => edit_plan(&mut after[0], action, &seed, &workspace)?,
        "undo" => {
            let group = load_group(root, action["group"].as_str().ok_or(DAMAGED)?)?;
            if group.project != project
                || group.story != story
                || group.before.len() != before.len()
            {
                return Err(DAMAGED.into());
            }
            after.clear();
            for ((old, current), expected) in
                group.before.into_iter().zip(&before).zip(&group.after)
            {
                if old.id != current.id || current.version() != *expected {
                    return Err("A chapter changed after this operation. Review its current version before reversing.".into());
                }
                let body = match (old.body, old.body_version) {
                    (Some(body), None) => body,
                    (None, Some(version)) if version == disk_version(&[Some(&current.body)]) => {
                        current.body.clone()
                    }
                    _ => return Err(DAMAGED.into()),
                };
                let restored = Chapter { id: old.id, raw: old.raw, body };
                let prev = metadata(&restored)?;
                let now = metadata(current)?;
                for field in ["id", "story_id", "content_path", "metadata_path"] {
                    if prev[field] != now[field] {
                        return Err(DAMAGED.into());
                    }
                }
                after.push(restored);
            }
        }
        _ => super::scene_edits::transform(&mut after, action, &seed, &workspace, story)?,
    }
    let mut ids = HashSet::new();
    let mut changes = Vec::new();
    for (c, old) in after.iter().zip(&before) {
        let raw = metadata(c)?;
        let data = Collection::read(&raw, &c.body)?;
        if data.records.iter().any(|r| !ids.insert(r.id.clone())) {
            return Err("Duplicate scene identities. Resolve the conflicting records first.".into());
        }
        changes.push(json!({"id":c.id,"title":raw["title"],"before":old.body,"after":c.body,"previous":metadata(old)?["scene_structure"]["records"],"records":data.records,"version":c.version()}));
    }
    let context = serde_json::to_string(&(&workspace.timeline_events, &workspace.world_entries))
        .map_err(|e| e.to_string())?;
    let token = disk_version(&[
        Some(&intent),
        Some(&serde_json::to_string(&changes).unwrap()),
        Some(&context),
    ]);
    let Some(mut tx) = tx else { return Ok(json!({"token":token,"changes":changes})) };
    if approval != Some(&token) {
        return Err("The preview changed. Review it again.".into());
    }
    publish(root, &mut tx, project, story, kind, &before, &after)?;
    tx.commit()?;
    let documents = after
        .iter()
        .map(|c| {
            let doc = read_document(root, story, &c.id)?;
            if doc.disk_version.as_deref() != Some(&c.version()) {
                return Err("The chapter changed after saving. Reopen it before editing.".into());
            }
            Ok(doc)
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(json!({"documents":documents,"workspace":read_workspace(root)?}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::document_store_create_chapters::CreateChapterRequest;
    use crate::services::{
        document_store::create_chapters::create_chapter,
        project_store::project_lifecycle::{create_project, open_project},
    };

    /// Simulate termination after every journaled publication, including between the two owners.
    #[test]
    fn recover_each_transfer_boundary() -> Result<(), String> {
        for count in 0..=5 {
            let tmp = tempfile::tempdir().unwrap();
            let p = create_project(tmp.path(), "Boundaries")?.path;
            let root = Path::new(&p);
            let story = "story-main";
            let project = read_workspace(root)?.project_id;
            let b = create_chapter(CreateChapterRequest {
                project_path: p.clone(),
                story_id: Some(story.into()),
                title: "B".into(),
                kind: "chapter".into(),
                status: "draft".into(),
            })?
            .document
            .id;
            fs::write(
                manuscript_metadata_path(root, story, "chapter-1")?.with_extension("md"),
                "First\n---\nSecond",
            )
            .unwrap();
            let before =
                vec![Chapter::load(root, story, "chapter-1")?, Chapter::load(root, story, &b)?];
            let mut after = before.clone();
            super::super::scene_edits::transform(
                &mut after,
                &json!({"kind":"move","index":1,"to":0}),
                "test",
                &read_workspace(root)?,
                story,
            )?;
            let mut tx = SaveTransaction::begin(root)?;
            publish(root, &mut tx, &project, story, "move", &before, &after)?;
            tx.prepare()?;
            drop(tx);
            let journal: Vec<Value> = serde_json::from_slice(
                &fs::read(root.join("revisions/.pending-editor-save")).unwrap(),
            )
            .unwrap();
            assert_eq!(journal.len(), 5);
            for row in journal.iter().take(count) {
                fs::write(
                    root.join(row["relative"].as_str().unwrap()),
                    row["after"].as_str().unwrap(),
                )
                .unwrap();
            }
            open_project(root)?;
            for c in &after {
                assert_eq!(Chapter::load(root, story, &c.id)?.version(), c.version());
            }
            assert_eq!(history(root, &project, story)?.len(), 1);
        }
        Ok(())
    }
}
