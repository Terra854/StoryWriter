//! Owner-bound editorial records. One optional sidecar holds private author work,
//! never manuscript edits, provider permissions or cached claims of anchor freshness.
use super::{
    document_store::scenes::{verify_story, Chapter},
    project_store::{
        atomic_write::{check_version, disk_version, read_consistent_bound, SaveTransaction},
        project_lifecycle::now_rfc3339,
    },
};
use crate::models::story_memory::{EvidenceAnchor, SourceDependency};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};
use uuid::Uuid;

mod anchors;
mod plans;
#[cfg(test)]
mod tests;
mod validation;

const INVALID: &str =
    "Cannot read these editorial records safely. Check revisions/editorial.json before saving.";
const CHANGED: &str = "save_conflict: Editorial records changed. Refresh before editing again.";
const MAX_BYTES: u64 = 16 * 1024 * 1024;

/// Compare both identifiers with the workspace before recovery and before writing.
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Owner {
    project_path: PathBuf,
    resolved_root: PathBuf,
    project_id: String,
}

/// A note, imported comment or task belongs to exactly one story. Optional
/// evidence records its origin and cannot be reused as edit authorization.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Item {
    #[serde(default)]
    pub(crate) id: String,
    pub(crate) kind: String,
    pub(crate) annotation_type: Option<String>,
    pub(crate) story_id: String,
    pub(crate) document_id: Option<String>,
    pub(crate) anchor: Option<EvidenceAnchor>,
    #[serde(default)]
    pub(crate) evidence: Vec<EvidenceAnchor>,
    #[serde(default)]
    pub(crate) dependencies: Vec<SourceDependency>,
    pub(crate) title: String,
    #[serde(default)]
    pub(crate) body: String,
    pub(crate) status: String,
    pub(crate) priority: String,
    #[serde(default)]
    pub(crate) category: String,
    pub(crate) due_date: Option<String>,
    pub(crate) pass_id: Option<String>,
    pub(crate) origin: String,
    pub(crate) origin_key: Option<String>,
    #[serde(default)]
    pub(crate) reviewer: String,
    #[serde(default)]
    pub(crate) provenance: String,
    pub(crate) source_date: Option<String>,
    #[serde(default)]
    pub(crate) source_quote: String,
    #[serde(default)]
    pub(crate) created_at: String,
    #[serde(default)]
    pub(crate) updated_at: String,
}

/// Progress is always derived from the full linked item set, never the filtered view.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Pass {
    #[serde(default)]
    id: String,
    story_id: String,
    name: String,
    kind: String,
    #[serde(default)]
    description: String,
    status: String,
    due_date: Option<String>,
    #[serde(default)]
    created_at: String,
    #[serde(default)]
    updated_at: String,
}

/// Each attachment captures one exact range against the named saved version.
/// An open buffer is used only in memory, never serialized as part of an item.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Target {
    story_id: String,
    document_id: String,
    disk_version: String,
    start: usize,
    end: usize,
    quote: String,
    content: Option<String>,
}

/// A multi-item submission has one file version and one commit point.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    item: Item,
    target: Option<Target>,
}

/// Explicit mutations keep unrelated, possibly stale records intact.
#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
enum Change {
    SaveItem {
        item: Box<Item>,
        target: Option<Target>,
    },
    SaveItems {
        entries: Vec<Entry>,
    },
    DeleteItem {
        id: String,
    },
    SavePass {
        pass: Pass,
    },
    DeletePass {
        id: String,
    },
    ImportPlan {
        plan_key: String,
        story_id: String,
        title: String,
        body: String,
        pass_id: Option<String>,
    },
    ImportFeedback {
        import: super::feedback::Import,
    },
}

/// Any other writer changing this file, including an external editor, invalidates the form.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Update {
    owner: Owner,
    version: String,
    change: Change,
}

/// Do not silently discard unknown extensions or replace a malformed file with an empty one.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Library {
    project_id: String,
    items: Vec<Item>,
    passes: Vec<Pass>,
}

/// Prior plans are read-only context, derived separately from the editorial sidecar.
#[derive(Debug, Serialize)]
pub struct Snapshot {
    version: String,
    items: Vec<Item>,
    passes: Vec<Pass>,
    planned_revisions: Vec<plans::Plan>,
    planned_warning: Option<String>,
}

/// Reject links, redirected parents and oversized inputs before parsing. A missing
/// sidecar means an older project, while a failed read must block a replacement.
fn read_sidecar(root: &Path, dir: &str, name: &str, limit: u64) -> Result<Option<String>, String> {
    let parent = root.join(dir);
    let file = parent.join(name);
    if parent.is_symlink()
        || file.is_symlink()
        || (parent.try_exists().map_err(|_| INVALID)?
            && (!parent.is_dir()
                || fs::canonicalize(&parent).map_err(|_| INVALID)?
                    != fs::canonicalize(root).map_err(|_| INVALID)?.join(dir)))
    {
        return Err(INVALID.into());
    }
    if !file.try_exists().map_err(|_| INVALID)? {
        return Ok(None);
    }
    let metadata = fs::metadata(&file).map_err(|_| INVALID)?;
    if !metadata.is_file() || metadata.len() > limit {
        return Err(INVALID.into());
    }
    let mut raw = String::new();
    use std::io::Read;
    fs::File::open(file)
        .map_err(|_| INVALID)?
        .take(limit + 1)
        .read_to_string(&mut raw)
        .map_err(|_| INVALID)?;
    if raw.len() as u64 > limit {
        return Err(INVALID.into());
    }
    Ok(Some(raw))
}

impl Library {
    /// Preserve the exact before-image, including whitespace and initial absence.
    fn read(owner: &Owner) -> Result<(Self, Option<String>), String> {
        let raw = read_sidecar(&owner.project_path, "revisions", "editorial.json", MAX_BYTES)?;
        let library = match &raw {
            Some(data) => serde_json::from_str(data).map_err(|_| INVALID)?,
            None => Self { project_id: owner.project_id.clone(), items: vec![], passes: vec![] },
        };
        if library.project_id != owner.project_id {
            return Err(INVALID.into());
        }
        library.validate()?;
        Ok((library, raw))
    }

    /// Expose incomplete legacy sources as a warning, never as an empty successful import.
    fn snapshot(self, root: &Path, version: String) -> Snapshot {
        let (planned_revisions, planned_warning) = match plans::read(root) {
            Ok(rows) => (rows, None),
            Err(reason) => (Vec::new(), Some(reason)),
        };
        Snapshot {
            version,
            items: self.items,
            passes: self.passes,
            planned_revisions,
            planned_warning,
        }
    }

    /// Apply changes to an isolated in-memory copy. A failed sibling cancels the entire batch.
    fn apply(&mut self, root: &Path, change: Change) -> Result<(), String> {
        match change {
            Change::SaveItem { item, target } => self.save_item(root, *item, target)?,
            Change::SaveItems { entries } => {
                if !(1..=100).contains(&entries.len()) {
                    return Err("Choose 1 to 100 editorial items at a time.".into());
                }
                let mut seen = std::collections::HashSet::new();
                for entry in entries {
                    if !entry.item.id.is_empty() && !seen.insert(entry.item.id.clone()) {
                        return Err("A batch cannot edit the same item twice.".into());
                    }
                    self.save_item(root, entry.item, entry.target)?;
                }
            }
            Change::DeleteItem { id } => {
                let index = self.items.iter().position(|i| i.id == id).ok_or(CHANGED)?;
                self.items.remove(index);
            }
            Change::SavePass { mut pass } => {
                verify_story(root, &self.project_id, &pass.story_id)?;
                pass.updated_at = now_rfc3339();
                if pass.id.is_empty() {
                    pass.id = Uuid::new_v4().to_string();
                    pass.created_at = pass.updated_at.clone();
                    self.passes.push(pass);
                } else {
                    let old = self
                        .passes
                        .iter_mut()
                        .find(|p| p.id == pass.id && p.story_id == pass.story_id)
                        .ok_or(CHANGED)?;
                    pass.created_at.clone_from(&old.created_at);
                    *old = pass;
                }
            }
            Change::DeletePass { id } => {
                if self.items.iter().any(|i| i.pass_id.as_ref() == Some(&id)) {
                    return Err("Unassign linked items before deleting this pass.".into());
                }
                let index = self.passes.iter().position(|p| p.id == id).ok_or(CHANGED)?;
                self.passes.remove(index);
            }
            Change::ImportFeedback { import } => {
                super::feedback::apply(root, &self.project_id, &mut self.items, import)?
            }
            Change::ImportPlan { plan_key, story_id, title, body, pass_id } => {
                let task = plans::import(
                    root,
                    &self.project_id,
                    &plan_key,
                    story_id,
                    title,
                    body,
                    pass_id,
                )?;
                self.items.push(task);
            }
        }
        self.validate()
    }
}

/// Read-only until the first explicit author mutation, including in older projects.
pub fn load(owner: Owner) -> Result<Snapshot, String> {
    let root = &owner.project_path;
    read_consistent_bound(root, &owner.project_id, &owner.resolved_root, || {
        let (library, raw) = Library::read(&owner)?;
        Ok(library.snapshot(root, disk_version(&[raw.as_deref()])))
    })
}

/// Guard project ownership and the full editorial before-image under one project lock.
pub fn update(request: Update) -> Result<Snapshot, String> {
    let owner = request.owner;
    let root = &owner.project_path;
    let mut transaction =
        SaveTransaction::begin_review(root, &owner.project_id, &owner.resolved_root)?;
    let (mut library, old) = Library::read(&owner)?;
    check_version(Some(&request.version), &disk_version(&[old.as_deref()]))?;
    library.apply(root, request.change)?;
    let raw = serde_json::to_string_pretty(&library).map_err(|_| INVALID)? + "\n";
    if raw.len() as u64 > MAX_BYTES {
        return Err("Editorial records exceed 16 MiB. Shorten or remove older entries.".into());
    }
    let version = disk_version(&[Some(&raw)]);
    transaction.stage(&root.join("revisions/editorial.json"), old, raw)?;
    // Capture the response while the same validated workspace is still locked.
    let snapshot = library.snapshot(root, version);
    transaction.commit()?;
    Ok(snapshot)
}
