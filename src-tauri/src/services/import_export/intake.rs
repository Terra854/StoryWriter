//! Review local sources before creating new items. Only reviewed identities and choices cross
//! the write boundary. Source bytes and prior imports are always rechecked by the backend.
mod discovery;
mod recovery;
mod save;
mod split;
pub(super) use discovery::{MAX_FILE, MAX_FILES, MAX_TOTAL};

/// A multipart root gives guidance only. Never open a path supplied by an outer inventory.
#[derive(serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PartsIndex {
    pub format: String,
    pub version: u32,
    pub parts: usize,
}
use super::Job;
use crate::models::{
    import_export::{
        ImportBatch, ImportCleanProjectContentRequest,
        ImportCleanProjectContentResponse as Response, ImportExportNotice, ImportedItem,
    },
    project_workspace::ProjectWorkspace,
};
use crate::services::project_store::{
    atomic_write::{disk_version, read_optional, verify_project},
    project_lifecycle::{read_workspace, read_workspace_with_check},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashMap},
    path::Path,
};

/// The active project, proposed destination and interpretation of incoming text.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub project_path: String,
    pub project_id: String,
    pub resolved_root: String,
    pub source_paths: Vec<String>,
    pub import_as: String,
    pub target_story_id: Option<String>,
    pub world_category_id: Option<String>,
    pub split: String,
    pub level: usize,
    pub delimiter: String,
}

/// One proposed chapter or entry. The renderer can inspect text but cannot submit replacement prose.
#[derive(Debug, Serialize)]
pub struct Proposal {
    pub id: String,
    pub source_path: String,
    pub title: String,
    pub body: String,
    pub summary: String,
    pub duplicate: bool,
    pub committed: bool,
    pub changed: bool,
    #[serde(skip)]
    identity: recovery::Identity,
    #[serde(skip)]
    contributors: Vec<String>,
    pub warnings: Vec<String>,
    #[serde(skip)]
    receipt: String,
    #[serde(skip)]
    equivalent: String,
}

/// The token binds all proposed source bytes, destinations, warnings and prior receipts.
#[derive(Debug, Serialize)]
pub struct Review {
    pub token: String,
    pub target: String,
    pub other_mode: usize,
    pub skipped: Vec<ImportExportNotice>,
    pub items: Vec<Proposal>,
}

/// Each included row is listed once in the desired order. Extra copies require affirmative consent.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    pub id: String,
    pub title: String,
    pub merge_previous: bool,
    pub allow_duplicate: bool,
}

/// Rebuild the review from checked files, never trusting renderer-supplied body text.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApplyRequest {
    pub source: Request,
    pub token: String,
    pub choices: Vec<Choice>,
}

/// Private import history stores only digests and created IDs, with no source paths or prose.
#[derive(Debug, Serialize, Deserialize, Default)]
struct Receipts(BTreeMap<String, Receipt>);

/// Repeated intentional copies remain distinguishable even if the author later edits one.
#[derive(Debug, Serialize, Deserialize)]
struct Receipt {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    identity: Option<recovery::Identity>,
    equivalent: String,
    created: Vec<String>,
}

/// A destination is part of both the review and receipt. The first import may create a category.
#[derive(Debug, PartialEq, Eq, Serialize)]
struct Target {
    id: String,
    label: String,
    new_category: bool,
}

/// Snapshots are short lived. Confirmation rebuilds them and checks the token before using them.
struct Snapshot {
    review: Review,
    target: Target,
    history: Receipts,
    before: Option<String>,
    inventory: discovery::Inventory,
}

/// Include component boundaries so a comma in the title cannot alias another selection.
fn key(parts: &[&str]) -> String {
    disk_version(&parts.iter().map(|p| Some(*p)).collect::<Vec<_>>())
}

/// Record a local reason without turning a rejected source into an empty chapter.
fn notice(path: &str, reason: impl Into<String>) -> ImportExportNotice {
    ImportExportNotice { path: Some(path.to_owned()), item_id: None, reason: reason.into() }
}

/// Resolve a named destination on the current workspace. Renames invalidate an open review.
fn destination(req: &Request, ws: &ProjectWorkspace) -> Result<Target, String> {
    if req.project_id != ws.project_id {
        return Err("The project changed. Open import again.".into());
    }
    match req.import_as.as_str() {
        "manuscript" => {
            let story = req.target_story_id.as_deref().ok_or("Choose a target story.")?;
            let entry = ws
                .stories
                .iter()
                .find(|s| s.id == story && s.project_id == ws.project_id)
                .ok_or("Target story was not found. Choose an existing story.")?;
            Ok(Target { id: entry.id.clone(), label: entry.name.clone(), new_category: false })
        }
        "world_entry" => {
            if req.world_category_id.is_none() && ws.world_categories.is_empty() {
                return Ok(Target {
                    id: "cat_imported".into(),
                    label: "Imported".into(),
                    new_category: true,
                });
            }
            // A retry of the first import can carry the original null destination. Only the
            // unambiguous category created by that workflow may fulfill it without a fresh choice.
            let category = req
                .world_category_id
                .as_deref()
                .or_else(|| match ws.world_categories.as_slice() {
                    [only] if only.id == "cat_imported" && only.name == "Imported" => {
                        Some(only.id.as_str())
                    }
                    _ => None,
                })
                .ok_or("Choose a target world category.")?;
            let entry = ws
                .world_categories
                .iter()
                .find(|c| c.id == category && c.project_id == ws.project_id)
                .ok_or("Target world category was not found. Choose an existing category.")?;
            Ok(Target { id: entry.id.clone(), label: entry.name.clone(), new_category: false })
        }
        _ => Err("Choose manuscript chapters or world entries.".into()),
    }
}

/// Resolve actual selected files and receipt state in one bounded review pass.
fn snapshot(req: &Request, job: &Job) -> Result<Snapshot, String> {
    job.progress("Checking import destination", 0, req.source_paths.len())?;
    split::validate(req)?;
    let root = Path::new(&req.project_path);
    verify_project(root, &req.project_id, Path::new(&req.resolved_root))?;
    let ws = read_workspace_with_check(root, &|| job.check())?;
    let target = destination(req, &ws)?;
    let before = read_optional(&root.join("revisions/imports.json"))?;
    let history: Receipts = before
        .as_deref()
        .map(serde_json::from_str)
        .transpose()
        .map_err(|_| "Import history is unreadable. Restore a verified backup before retrying.")?
        .unwrap_or_default();
    let mut review = Review {
        token: String::new(),
        target: target.label.clone(),
        other_mode: 0,
        skipped: vec![],
        items: vec![],
    };
    let inventory = discovery::collect(req, job, &mut review, &target.id)?;
    recovery::classify(&mut review, &history, req.split != "file");
    let input =
        serde_json::to_string(&(req, &target, &review, &inventory)).map_err(|e| e.to_string())?;
    review.token = disk_version(&[Some(&input), before.as_deref()]);
    Ok(Snapshot { review, target, history, before, inventory })
}

/// Inspect proposed changes without creating a category or touching project files.
pub fn review(request: Request, job: &Job) -> Result<Review, String> {
    Ok(snapshot(&request, job)?.review)
}

/// A merged item commits receipts for each contributing row under the same transaction.
struct Group {
    row: Proposal,
    members: Vec<Contribution>,
}

/// A merged row keeps the identity and all physical sources of every constituent.
struct Contribution {
    receipt: String,
    equivalent: String,
    identity: recovery::Identity,
    paths: Vec<String>,
}

/// Enforce explicit copy consent and preserve each approved merged heading and body.
fn groups(
    items: Vec<Proposal>,
    choices: Vec<Choice>,
    skipped: &mut Vec<ImportExportNotice>,
) -> Result<Vec<Group>, String> {
    let mut indexed: HashMap<_, _> = items.into_iter().map(|row| (row.id.clone(), row)).collect();
    let mut out: Vec<Group> = vec![];
    for choice in choices {
        let mut row = indexed
            .remove(&choice.id)
            .ok_or("A selected source is missing or repeated. Review again.")?;
        if (row.duplicate || row.committed) && !choice.allow_duplicate {
            return Err("Confirm the extra copy or exclude the duplicate.".into());
        }
        if choice.title.trim().is_empty()
            || choice.title.contains(['\r', '\n', '\0'])
            || choice.title.len() > 16_384
        {
            return Err("Use a non-empty title on a single line, up to 16 KB.".into());
        }
        row.title = choice.title;
        let receipt = Contribution {
            receipt: row.receipt.clone(),
            equivalent: row.equivalent.clone(),
            identity: row.identity.clone(),
            paths: std::mem::take(&mut row.contributors),
        };
        if choice.merge_previous {
            let last = out
                .last_mut()
                .ok_or("The first included item cannot merge with a previous one.")?;
            last.row.body.push_str(&format!("\n\n# {}\n\n{}", row.title, row.body));
            if !row.summary.is_empty() {
                if !last.row.summary.is_empty() {
                    last.row.summary.push('\n');
                }
                last.row.summary.push_str(&row.summary);
            }
            last.members.push(receipt);
        } else {
            out.push(Group { row, members: vec![receipt] });
        }
    }
    let mut omitted: Vec<_> = indexed.into_values().collect();
    omitted.sort_by(|a, b| (&a.source_path, &a.id).cmp(&(&b.source_path, &b.id)));
    for row in omitted {
        let reason = if row.committed {
            "Already imported. Existing work was preserved."
        } else if row.duplicate {
            "Duplicate excluded."
        } else {
            "Excluded during review."
        };
        skipped.push(notice(&row.source_path, reason));
    }
    Ok(out)
}

/// Never create items from a stale preview, even if the source still has the same length.
pub fn apply(request: ApplyRequest, job: &Job) -> Result<Response, String> {
    let state = snapshot(&request.source, job)?;
    if state.review.token != request.token {
        return Err("Import sources, destination or history changed. Review again.".into());
    }
    if request.choices.is_empty() {
        return Err("Choose at least one item to import.".into());
    }
    commit(request.source, state, request.choices, job)
}

/// Keep a truthful count after cancellation or a late failure. A fresh review can resume safely.
fn commit(
    req: Request,
    state: Snapshot,
    choices: Vec<Choice>,
    job: &Job,
) -> Result<Response, String> {
    let Snapshot { review, mut target, mut history, mut before, inventory } = state;
    let mut skipped = review.skipped;
    let chosen = groups(review.items, choices, &mut skipped)?;
    let mut imported_items: Vec<ImportedItem> = vec![];
    let mut status = "complete";
    let mut cursor = 0;
    while cursor < chosen.len() {
        let mut end = cursor;
        let mut bytes = 0;
        while end < chosen.len() && end - cursor < 16 && bytes < 4 * 1024 * 1024 {
            bytes += chosen[end].row.body.len();
            end += 1;
        }
        let mut batch = save::Batch {
            req: &req,
            target: &mut target,
            history: &mut history,
            before: &mut before,
            inventory: &inventory,
        };
        match job
            .progress("Importing reviewed items", cursor, chosen.len())
            .and_then(|()| batch.write(&chosen[cursor..end], job))
        {
            Ok(added) => imported_items.extend(added),
            Err(reason) => {
                status = if job.check().is_err() {
                    "cancelled"
                } else if imported_items.is_empty() {
                    "failed"
                } else {
                    "partial"
                };
                for group in &chosen[cursor..] {
                    for member in &group.members {
                        skipped.push(notice(&member.paths[0], &reason));
                    }
                }
                break;
            }
        }
        cursor = end;
    }
    if status == "complete" && !skipped.is_empty() {
        status = if imported_items.is_empty() { "skipped" } else { "partial" };
    }
    let workspace = read_workspace(&req.project_path)?;
    Ok(Response {
        batch: ImportBatch {
            id: format!("import-{}", uuid::Uuid::new_v4()),
            source_paths: req.source_paths,
            status: status.into(),
        },
        imported_items,
        skipped,
        workspace,
    })
}

/// Service callers without a dialog import only fresh, non-duplicate rows in the original order.
pub fn legacy(request: ImportCleanProjectContentRequest) -> Result<Response, String> {
    let ws = read_workspace(&request.project_path)?;
    let job = Job::default();
    let req = Request {
        project_path: request.project_path,
        project_id: ws.project_id,
        resolved_root: ws.resolved_root,
        source_paths: request.source_paths,
        import_as: match request.import_as.as_str() {
            "world" => "world_entry".into(),
            "" => "manuscript".into(),
            _ => request.import_as,
        },
        target_story_id: request
            .target_story_id
            .or(ws.active_story_id)
            .or_else(|| ws.stories.first().map(|s| s.id.clone())),
        world_category_id: request
            .world_category_id
            .or_else(|| ws.world_categories.first().map(|c| c.id.clone())),
        split: "file".into(),
        level: 1,
        delimiter: String::new(),
    };
    let state = snapshot(&req, &job)?;
    let choices = state
        .review
        .items
        .iter()
        .filter(|r| !r.duplicate && !r.committed)
        .map(|r| Choice {
            id: r.id.clone(),
            title: r.title.clone(),
            merge_previous: false,
            allow_duplicate: false,
        })
        .collect();
    commit(req, state, choices, &job)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::project_store::project_lifecycle::{create_project, open_project};
    use std::{
        fs,
        sync::{atomic::Ordering, Arc},
    };

    /// Simulate a stop at an exact transaction boundary. A retry uses the persisted receipts
    /// even when previous imports have since received ordinary author changes.
    #[test]
    fn eighty_files_resume_after_interruption_without_replacing_edits() -> Result<(), String> {
        let temp = tempfile::tempdir().unwrap();
        let root = create_project(temp.path(), "Resumable")?.path;
        let source = temp.path().join("Originals");
        fs::create_dir(&source).unwrap();
        for i in 0..80 {
            fs::write(
                source.join(format!("{i:02}.md")),
                format!("# Section {i}\n\nPrivate line {i}"),
            )
            .unwrap();
        }
        let legacy_request = ImportCleanProjectContentRequest {
            project_path: root.clone(),
            source_paths: vec![source.to_string_lossy().into_owned()],
            import_as: "manuscript".into(),
            target_story_id: Some("story-main".into()),
            world_category_id: None,
        };
        let req = Request {
            project_path: root.clone(),
            project_id: read_workspace(&root)?.project_id,
            resolved_root: read_workspace(&root)?.resolved_root,
            source_paths: legacy_request.source_paths.clone(),
            import_as: "manuscript".into(),
            target_story_id: Some("story-main".into()),
            world_category_id: None,
            split: "file".into(),
            level: 1,
            delimiter: String::new(),
        };
        let mut job = Job::default();
        let flag = job.stopped.clone();
        job.report = Some(Arc::new(move |label, done, _| {
            if label == "Importing reviewed items" && done == 16 {
                flag.store(true, Ordering::Release);
            }
        }));
        let approval = review(req.clone(), &job)?;
        let choices = approval
            .items
            .into_iter()
            .map(|row| Choice {
                id: row.id,
                title: row.title,
                merge_previous: false,
                allow_duplicate: false,
            })
            .collect();
        let first = apply(ApplyRequest { source: req, choices, token: approval.token }, &job)?;
        assert_eq!(first.batch.status, "cancelled");
        assert_eq!(first.imported_items.len(), 16);
        assert_eq!(first.skipped.len(), 64);
        open_project(Path::new(&root))?;
        let folder = Path::new(&root).join("stories/story-main/manuscript");
        let changed = folder.join(format!("{}.md", first.imported_items[0].item_id));
        fs::write(&changed, "Revised after import.").unwrap();
        let resumed = legacy(legacy_request.clone())?;
        assert_eq!(resumed.imported_items.len(), 64);
        assert_eq!(resumed.workspace.documents.len(), 81);
        assert!(legacy(legacy_request)?.imported_items.is_empty());
        assert_eq!(fs::read_to_string(changed).unwrap(), "Revised after import.");
        let history = fs::read_to_string(Path::new(&root).join("revisions/imports.json")).unwrap();
        assert!(!history.contains("Private line") && !history.contains("Originals"));
        for i in 0..80 {
            assert_eq!(
                fs::read_to_string(source.join(format!("{i:02}.md"))).unwrap(),
                format!("# Section {i}\n\nPrivate line {i}")
            );
        }
        Ok(())
    }

    /// A change after the review check but before the journal was prepared cannot create
    /// a world entry, an empty fallback category, or a receipt that would block a safe retry.
    #[test]
    fn late_change_withholds_the_entire_first_world_transaction() -> Result<(), String> {
        let temp = tempfile::tempdir().unwrap();
        let root = create_project(temp.path(), "Guarded")?.path;
        let path = temp.path().join("Entry.md");
        fs::write(&path, "Approved").unwrap();
        let req = Request {
            project_path: root.clone(),
            project_id: read_workspace(&root)?.project_id,
            resolved_root: read_workspace(&root)?.resolved_root,
            source_paths: vec![path.to_string_lossy().into_owned()],
            import_as: "world_entry".into(),
            target_story_id: None,
            world_category_id: None,
            split: "file".into(),
            level: 1,
            delimiter: String::new(),
        };
        let job = Job {
            report: Some(Arc::new(move |label, _, _| {
                if label == "Importing reviewed items" {
                    fs::write(&path, "Replaced").unwrap();
                }
            })),
            ..Job::default()
        };
        let plan = review(req.clone(), &job)?;
        let choice = Choice {
            id: plan.items[0].id.clone(),
            title: "Harbor".into(),
            merge_previous: false,
            allow_duplicate: false,
        };
        let result =
            apply(ApplyRequest { source: req, choices: vec![choice], token: plan.token }, &job)?;
        assert_eq!(result.batch.status, "failed");
        assert!(result.skipped[0].reason.contains("changed"));
        assert!(result.workspace.world_entries.is_empty());
        assert!(result.workspace.world_categories.is_empty());
        assert!(!Path::new(&root).join("revisions/imports.json").exists());
        Ok(())
    }
}
