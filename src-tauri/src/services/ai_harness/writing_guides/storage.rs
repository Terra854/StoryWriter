//! The optional project library stores directions and anchors, never copied manuscript passages.
use super::{example, verify_story, Chapter, Guide, Kind, CHANGED};
use crate::services::project_store::{
    atomic_write::{
        check_version, disk_version, read_consistent_bound, read_optional, SaveTransaction,
    },
    project_lifecycle::now_rfc3339,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashSet},
    fs,
    path::{Path, PathBuf},
};
use uuid::Uuid;

/// The physical location and manifest must match the opened workspace on every operation.
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Owner {
    project_path: PathBuf,
    resolved_root: PathBuf,
    project_id: String,
}

/// Select a chapter by identity. No renderer file path or supplied quotation is trusted.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PassageRequest {
    owner: Owner,
    story_id: String,
    document_id: String,
}

/// Only the local example editor needs the chapter text and its reviewed version.
#[derive(Serialize)]
pub struct Passage {
    content: String,
    disk_version: String,
}

/// Save and delete are distinct, deliberate actions. A blank ID creates a new entry.
#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
enum Mutation {
    Save { guide: Guide },
    Delete { id: String },
}

/// Whole-library comparison protects unrelated edits by another window.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Change {
    owner: Owner,
    version: String,
    change: Mutation,
}

/// The canonical file stays reviewable. Unknown extensions are never silently dropped.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Library {
    project_id: String,
    pub(super) guides: Vec<Guide>,
    #[serde(skip)]
    raw: Option<String>,
}

/// Local display quotes are transient. Missing entries in examples mark stale references.
#[derive(Debug, Serialize)]
pub struct Saved {
    pub(super) version: String,
    pub(super) guides: Vec<Guide>,
    pub(super) examples: BTreeMap<String, String>,
}

const MAX_BYTES: usize = 1024 * 1024;
const INVALID: &str =
    "Writing guides are invalid or unreadable. Check ai/writing-guides.json before saving.";

/// Reject redirected folders, devices and large files before reading any private text.
fn location(root: &Path) -> Result<PathBuf, String> {
    let dir = root.join("ai");
    let file = dir.join("writing-guides.json");
    if dir.is_symlink()
        || (dir.try_exists().map_err(|_| INVALID)?
            && (!dir.is_dir()
                || fs::canonicalize(&dir).map_err(|_| INVALID)?
                    != fs::canonicalize(root).map_err(|_| INVALID)?.join("ai")))
        || file.is_symlink()
        || (file.try_exists().map_err(|_| INVALID)?
            && !fs::metadata(&file).is_ok_and(|m| m.is_file() && m.len() <= MAX_BYTES as u64))
    {
        return Err(INVALID.into());
    }
    Ok(file)
}

/// Ownership remains strict even if someone copied a library between two project folders.
pub(super) fn current(root: &Path, project: &str) -> Result<Library, String> {
    let raw = read_optional(&location(root)?).map_err(|_| INVALID)?;
    let mut library: Library = match raw.as_ref() {
        Some(text) => serde_json::from_str(text).map_err(|_| INVALID)?,
        None => Library { project_id: project.into(), guides: vec![], raw: None },
    };
    if library.project_id != project {
        return Err("These writing guides belong to a different project.".into());
    }
    library.validate()?;
    library.raw = raw;
    Ok(library)
}

impl Library {
    /// Hash absence separately to protect concurrent first writes.
    pub(super) fn version(&self) -> String {
        disk_version(&[self.raw.as_deref()])
    }

    /// Structural checks apply to disk edits too. Unavailable examples can still be repaired
    /// or deleted without blocking changes to the rest of the library.
    fn validate(&self) -> Result<(), String> {
        if self.guides.len() > 100 {
            return Err("Keep up to 100 entries in this project.".into());
        }
        let mut ids = HashSet::new();
        let mut names = HashSet::new();
        for guide in &self.guides {
            if Uuid::parse_str(&guide.id).is_err()
                || !ids.insert(&guide.id)
                || guide.updated_at.is_empty()
                || guide.updated_at.len() > 64
                || (guide.kind == Kind::Passage) != guide.reference.is_some()
            {
                return Err(INVALID.into());
            }
            if guide.name.trim().is_empty()
                || !names.insert(guide.name.trim().to_lowercase())
                || [&guide.name, &guide.subject]
                    .iter()
                    .any(|s| s.chars().count() > 100 || s.chars().any(char::is_control))
            {
                return Err(
                    "Use a distinct name and keep names and viewpoints within 100 characters."
                        .into(),
                );
            }
            if guide.kind == Kind::Voice && guide.subject.trim().is_empty() {
                return Err("Name the character whose dialogue this describes.".into());
            }
            if (guide.kind != Kind::Passage && guide.instructions.trim().is_empty())
                || guide.instructions.chars().count() > 4000
                || guide.instructions.chars().any(|c| c.is_control() && !c.is_whitespace())
            {
                return Err("Enter directions of up to 4,000 characters.".into());
            }
        }
        Ok(())
    }

    /// Staleness is derived from the manuscript every time, never persisted as an assertion.
    fn display(self, root: &Path) -> Saved {
        let mut examples = BTreeMap::new();
        for guide in &self.guides {
            if let Some(source) = &guide.reference {
                if let Ok((chapter, range)) = example(root, &self.project_id, source) {
                    examples.insert(guide.id.clone(), chapter.body[range].to_owned());
                }
            }
        }
        Saved { version: self.version(), guides: self.guides, examples }
    }
}

/// Opening the library is read-only even in projects predating writing guides.
pub fn load(owner: Owner) -> Result<Saved, String> {
    let root = &owner.project_path;
    read_consistent_bound(root, &owner.project_id, &owner.resolved_root, || {
        Ok(current(root, &owner.project_id)?.display(root))
    })
}

/// Read the saved source for the author's range picker without opening another editor tab.
pub fn read_passage(request: PassageRequest) -> Result<Passage, String> {
    let owner = request.owner;
    let root = &owner.project_path;
    read_consistent_bound(root, &owner.project_id, &owner.resolved_root, || {
        verify_story(root, &owner.project_id, &request.story_id)?;
        let chapter = Chapter::load(root, &request.story_id, &request.document_id)?;
        Ok(Passage { disk_version: chapter.version(), content: chapter.body })
    })
}

/// Write only under the normal project lock and replay journal. A stale form cannot recreate
/// a removed entry or overwrite the library; a stale passage must be explicitly reselected.
pub fn save(request: Change) -> Result<Saved, String> {
    let owner = request.owner;
    let root = &owner.project_path;
    let mut tx = SaveTransaction::begin_review(root, &owner.project_id, &owner.resolved_root)?;
    let mut library = current(root, &owner.project_id)?;
    check_version(Some(&request.version), &library.version())?;
    match request.change {
        Mutation::Delete { id } => {
            let at = library.guides.iter().position(|g| g.id == id).ok_or(CHANGED)?;
            library.guides.remove(at);
        }
        Mutation::Save { mut guide } => {
            guide.updated_at = now_rfc3339();
            if let Some(source) = &guide.reference {
                example(root, &owner.project_id, source)?;
            }
            if guide.id.is_empty() {
                guide.id = Uuid::new_v4().to_string();
                library.guides.push(guide);
            } else {
                let original =
                    library.guides.iter_mut().find(|g| g.id == guide.id).ok_or(CHANGED)?;
                *original = guide;
            }
        }
    }
    library.validate()?;
    let raw = serde_json::to_string_pretty(&library).map_err(|_| INVALID)? + "\n";
    if raw.len() > MAX_BYTES {
        return Err("The writing guide library exceeds 1 MiB. Shorten the directions.".into());
    }
    fs::create_dir_all(root.join("ai")).map_err(|_| "Cannot create the writing guide folder.")?;
    tx.stage(&location(root)?, library.raw.replace(raw.clone()), raw)?;
    tx.commit()?;
    Ok(library.display(root))
}
