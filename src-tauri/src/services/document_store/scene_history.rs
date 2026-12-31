//! Structural changes have one verified history group across all affected chapters.
//! Ordinary manuscript history cannot restore one half of a transfer independently.
use super::{
    scene_records::{edit_plan, metadata, Collection, Record},
    scenes::Chapter,
};
use crate::services::project_store::{
    atomic_write::{check_version, disk_version, read_consistent_bound, SaveTransaction},
    project_lifecycle::{manuscript_metadata_path, now_rfc3339, read_document, read_workspace},
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::{HashSet, VecDeque},
    fs,
    path::Path,
    sync::Mutex,
};

/// A fresh native nonce gives every new scene a distinct identity even if undo restores
/// byte-identical input. Store only opaque digests, never a project path or author text.
struct Ticket {
    digest: String,
    nonce: String,
    owner: String,
}

/// Approval is process-local and single-use. Dropping an old preview only requires a fresh
/// review. No registry entry grants permission to skip normal owner and version checks.
static TICKETS: Mutex<VecDeque<Ticket>> = Mutex::new(VecDeque::new());
const REVIEW_AGAIN: &str = "This scene preview expired or changed. Review it again.";

/// Take the candidate before rebuilding the edit. A failed or replayed approval cannot be
/// revived by reverting the underlying files to an earlier state.
fn take_nonce(token: &str, owner: &str) -> Result<String, String> {
    let mut tickets = TICKETS.lock().map_err(|_| REVIEW_AGAIN)?;
    let pos =
        tickets.iter().position(|t| t.digest == token && t.owner == owner).ok_or(REVIEW_AGAIN)?;
    Ok(tickets.remove(pos).ok_or(REVIEW_AGAIN)?.nonce)
}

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

/// Load only plans from the selected immutable before-images. Even after prose changes
/// the old plans can be inspected without restoring any chapter or returning manuscript text.
fn archived_plans(
    root: &Path,
    project: &str,
    story: &str,
    id: &str,
) -> Result<Vec<(String, Record)>, String> {
    let group = load_group(root, id)?;
    if group.project != project || group.story != story {
        return Err(DAMAGED.into());
    }
    let mut plans = Vec::new();
    let mut owners = HashSet::new();
    for image in group.before {
        let raw: Value = serde_json::from_str(&image.raw).map_err(|_| DAMAGED)?;
        if raw["story_id"] != story || raw["id"] != image.id || !owners.insert(image.id.clone()) {
            return Err(DAMAGED.into());
        }
        // Metadata-only groups omit the body. We recover an unassigned plan, never its index.
        let data = Collection::read(&raw, image.body.as_deref().unwrap_or_default())?;
        for record in data.records {
            if record.plan != json!({}) {
                plans.push((image.id.clone(), record));
            }
        }
    }
    Ok(plans)
}

/// Read an explicitly selected group under the identity and journal guard used by the outline.
pub fn inspect(
    root: &Path,
    project: &str,
    resolved: &Path,
    story: &str,
    id: &str,
) -> Result<Value, String> {
    read_consistent_bound(root, project, resolved, || {
        super::scenes::verify_story(root, project, story)?;
        let plans = archived_plans(root, project, story, id)?
            .into_iter()
            .map(|(owner, record)| json!({"owner":owner,"id":record.id,"plan":record.plan}))
            .collect::<Vec<_>>();
        Ok(json!({"plans":plans}))
    })
}

/// Read at most 20 immutable records per page. File time is only a navigation
/// hint. The digest and the qualified owners still gate every displayed action.
pub fn history_page(
    root: &Path,
    project: &str,
    story: &str,
    offset: usize,
) -> Result<Value, String> {
    let resolved = fs::canonicalize(root).map_err(|e| e.to_string())?;
    read_consistent_bound(root, project, &resolved, || {
        history_page_locked(root, project, story, offset)
    })
}

/// Read summaries under an existing guard without acquiring a second lock.
pub(crate) fn history_page_locked(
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

/// Inspect sibling identities as well as the selected chapters. The batched outline can
/// detect copies after its final page, but a concurrent filesystem copy can race that UI.
fn sibling_identities(
    root: &Path,
    story: &str,
    owners: &HashSet<&str>,
    workspace: &crate::models::project_workspace::ProjectWorkspace,
) -> Result<HashSet<String>, String> {
    let mut identities = HashSet::new();
    for doc in workspace
        .documents
        .iter()
        .filter(|doc| doc.story_id == story && !owners.contains(doc.id.as_str()))
    {
        let path = manuscript_metadata_path(root, story, &doc.id)?;
        if path.is_symlink() {
            return Err("Unsafe chapter path.".into());
        }
        let raw: Value = serde_json::from_slice(
            &fs::read(path).map_err(|_| "Unable to verify sibling scene identities.")?,
        )
        .map_err(|_| "Unable to verify sibling scene identities.")?;
        for record in raw["scene_structure"]["records"].as_array().into_iter().flatten() {
            if let Some(id) = record["id"].as_str() {
                identities.insert(id.to_owned());
            }
        }
    }
    Ok(identities)
}

/// Replace the identity of each copied scene while retaining its location and private fields.
fn separate(chapter: &mut Chapter, siblings: &HashSet<String>, seed: &str) -> Result<(), String> {
    let mut raw = metadata(chapter)?;
    let mut data = Collection::read(&raw, &chapter.body)?;
    let mut copied = false;
    for record in &mut data.records {
        if siblings.contains(&record.id) {
            record.id = disk_version(&[Some(seed), Some(&record.id)]);
            copied = true;
        }
    }
    if !copied {
        return Err("These scenes are already independent. Refresh the outline.".into());
    }
    data.store(&mut raw, &chapter.body)?;
    chapter.raw = super::structural::pretty(&raw)?;
    Ok(())
}

/// Recover only the selected historical plan. Keep its extensions and quotation evidence,
/// but never give it the original ID or let it take ownership of current prose automatically.
fn recover_plan(
    root: &Path,
    project: &str,
    story: &str,
    chapter: &mut Chapter,
    action: &Value,
    seed: &str,
) -> Result<(), String> {
    let group = action["group"].as_str().ok_or(DAMAGED)?;
    let selected = action["record"].as_str().ok_or(DAMAGED)?;
    let (_, mut record) = archived_plans(root, project, story, group)?
        .into_iter()
        .find(|(owner, r)| owner == &chapter.id && r.id == selected)
        .ok_or(DAMAGED)?;
    let mut raw = metadata(chapter)?;
    let mut data = Collection::read(&raw, &chapter.body)?;
    record.id = disk_version(&[Some(seed), Some(&record.id)]);
    record.index = None;
    data.records.push(record);
    data.store(&mut raw, &chapter.body)?;
    chapter.raw = super::structural::pretty(&raw)?;
    Ok(())
}

/// Build the same change for preview and application. A token binds intent and exact rendered
/// versions. The renderer never supplies replacement files or a trusted history path.
pub fn review(root: &Path, request: &Value, approval: Option<&str>) -> Result<Value, String> {
    let project = request["project"].as_str().ok_or("Missing project.")?;
    // Native callers may work directly with a physical root. Desktop requests must
    // always supply the actual root captured on open, including on the first preview.
    let resolved = match request.get("resolvedRoot") {
        Some(value) => std::path::PathBuf::from(value.as_str().ok_or("Missing project location.")?),
        None => fs::canonicalize(root).map_err(|e| e.to_string())?,
    };
    if let Some(token) = approval {
        // Approval is never authority to replay another write. A fresh read must first
        // reconcile any pending journal and produce a new preview of the resulting bytes.
        let tx = SaveTransaction::begin_review(root, project, &resolved)?;
        review_locked(root, request, project, &resolved, Some((tx, token)))
    } else {
        read_consistent_bound(root, project, &resolved, || {
            review_locked(root, request, project, &resolved, None)
        })
    }
}

/// Both sides of the review resolve under a single shared or exclusive project snapshot.
fn review_locked(
    root: &Path,
    request: &Value,
    project: &str,
    resolved: &Path,
    approval: Option<(SaveTransaction<'_>, &str)>,
) -> Result<Value, String> {
    let story = request["story"].as_str().ok_or("Missing story.")?;
    let owner = disk_version(&[Some(&resolved.to_string_lossy()), Some(project), Some(story)]);
    let nonce = match &approval {
        Some((_, token)) => take_nonce(token, &owner)?,
        None => uuid::Uuid::new_v4().to_string(),
    };
    super::scenes::verify_story(root, project, story)?;
    let action = &request["action"];
    let kind = action["kind"].as_str().ok_or("Choose an operation.")?;
    let guards = request["guards"]
        .as_array()
        .filter(|v| (1..=2).contains(&v.len()))
        .ok_or("Review the affected chapters.")?;
    let workspace = read_workspace(root)?;
    // A scene date can be derived from an event the author saw before opening this preview.
    // Compare that original event now. The review token then covers the entire context on apply.
    if let Some(expected) = action.get("expectedEvent") {
        let event: crate::models::timeline::TimelineEvent =
            serde_json::from_value(expected.clone()).map_err(|_| "Invalid reviewed event.")?;
        let mut rows = workspace.timeline_events.iter().filter(|e| e.id == event.id);
        if kind != "plan"
            || event.project_id != project
            || action["plan"]["event"] != event.id
            || rows.next() != Some(&event)
            || rows.next().is_some()
        {
            return Err("The timeline event changed. Refresh before reviewing the date.".into());
        }
    }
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
    let mut ids = sibling_identities(root, story, &owners, &workspace)?;
    if kind != "separate" {
        let mut reviewed = HashSet::new();
        for c in &before {
            let data = Collection::read(&metadata(c)?, &c.body)?;
            if data.records.iter().any(|r| ids.contains(&r.id) || !reviewed.insert(r.id.clone())) {
                return Err(
                    "Duplicate scene identities. Make the copied scenes independent first.".into(),
                );
            }
        }
    }
    let mut after = before.clone();
    let intent = request.to_string();
    let seed = disk_version(&[Some(&intent), Some(&nonce)]);
    match kind {
        "separate" if after.len() == 1 => separate(&mut after[0], &ids, &seed)?,
        "recover_plan" if after.len() == 1 => {
            recover_plan(root, project, story, &mut after[0], action, &seed)?
        }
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
    let mut changes = Vec::new();
    for (c, old) in after.iter().zip(&before) {
        let raw = metadata(c)?;
        let data = Collection::read(&raw, &c.body)?;
        if data.records.iter().any(|r| !ids.insert(r.id.clone())) {
            return Err("Duplicate scene identities. Resolve the conflicting records first.".into());
        }
        let previous = Collection::read(&metadata(old)?, &old.body)?;
        changes.push(json!({"id":c.id,"title":raw["title"],"before":old.body,"after":c.body,"previous":previous.records,"records":data.records,"version":c.version()}));
    }
    let context = serde_json::to_string(&(&workspace.timeline_events, &workspace.world_entries))
        .map_err(|e| e.to_string())?;
    let token = disk_version(&[
        Some(&nonce),
        Some(&resolved.to_string_lossy()),
        Some(&intent),
        Some(&serde_json::to_string(&changes).unwrap()),
        Some(&context),
    ]);
    let Some((mut tx, accepted)) = approval else {
        let mut tickets = TICKETS.lock().map_err(|_| REVIEW_AGAIN)?;
        if tickets.len() >= 256 {
            tickets.pop_front();
        }
        tickets.push_back(Ticket { digest: token.clone(), nonce, owner });
        return Ok(json!({"token":token,"changes":changes}));
    };
    if accepted != token {
        return Err("The preview changed. Review it again.".into());
    }
    publish(root, &mut tx, project, story, kind, &before, &after)?;
    // Invalidate sibling previews before releasing the project lock. Otherwise undo could
    // inadvertently make a second, unused preview from the previous generation valid again.
    TICKETS.lock().map_err(|_| REVIEW_AGAIN)?.retain(|t| t.owner != owner);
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
