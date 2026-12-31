//! Immutable named checkpoints of saved chapter text. A checkpoint has no dependency on a
//! mutable index or on another checkpoint. Only the editor can apply text selected for restore.
use crate::models::{manuscript_document::ManuscriptDocument, story::Story};
use crate::services::{
    document_store::{structural::ensure_folder, word_and_scene_counts::word_count},
    project_store::{
        atomic_write::{disk_version, verify_project, write_new_atomic, SaveTransaction},
        project_lifecycle::now_rfc3339,
    },
};
use imara_diff::{Algorithm, BasicLineDiffPrinter, Diff, InternedInput, UnifiedDiffConfig};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
};
use uuid::Uuid;
mod limits;
use limits::*;

const FOLDER: &str = "revisions/milestones";
const STALE: &str = "The saved story or milestone changed. Compare again before restoring.";
const DAMAGED: &str = "This milestone is damaged or belongs to another project.";

/// All requests carry the identities originally opened by the author.
#[derive(Deserialize)]
pub struct Request {
    project_path: PathBuf,
    resolved_root: PathBuf,
    project_id: String,
    story_id: String,
    #[serde(flatten)]
    action: Action,
}

/// The second comparison endpoint defaults to the current saved story, never an open buffer.
#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
enum Action {
    List { after: Option<Uuid> },
    Capture { name: String },
    Compare { from_id: Uuid, to_id: Option<Uuid> },
    Inspect { from_id: Uuid, to_id: Option<Uuid>, document_id: String, token: String },
}

/// Preserve raw UTF-8 including blank chapters and mixed line endings. The disk guard also
/// covers the original metadata, although only prose can ever be staged for restoration.
#[derive(Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Chapter {
    id: String,
    title: String,
    content: String,
    disk_version: String,
    saved_at: Option<String>,
    display_order: i32,
}

/// Chapter order follows the same deterministic tie-break used by the workspace.
#[derive(Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Manuscript {
    story_name: String,
    #[serde(deserialize_with = "limits::chapters")]
    chapters: Vec<Chapter>,
}

/// Each file is self-contained so a damaged sibling cannot hide intact work.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Milestone {
    version: u8,
    id: Uuid,
    project_id: String,
    story_id: String,
    name: String,
    created_at: String,
    manuscript: Manuscript,
}

/// The checksum covers all identity, provenance, ordering and text fields.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    checksum: String,
    snapshot: Milestone,
}

/// Hash a canonical serialization. This is an integrity check, not a signature.
fn digest(value: &impl Serialize) -> Result<String, String> {
    let raw = String::from_utf8(encode(value)?).map_err(|_| DAMAGED)?;
    Ok(disk_version(&[Some(&raw)]))
}

/// Project and chapter IDs must stay within a single project-relative path component.
fn valid_id(id: &str) -> bool {
    !matches!(id, "" | "." | "..") && id.trim() == id && !id.contains(['/', '\\', ':', '\0'])
}

/// Resolve the chosen story through its verified descriptor, not the last focused tab.
fn story(request: &Request) -> Result<Story, String> {
    let id = &request.story_id;
    if !valid_id(id) || id == "world-entry" {
        return Err("Invalid milestone story.".into());
    }
    let raw =
        bounded_text(request, &format!("stories/{id}/story.json"), DESCRIPTOR_BYTES, STORY_LIMIT)?;
    let story: Story = serde_json::from_str(&raw).map_err(|_| "Cannot read story identity.")?;
    if story.project_id != request.project_id || story.id != *id {
        return Err("The selected story belongs to another project.".into());
    }
    Ok(story)
}

/// Fail closed on a redirected or malformed sidecar instead of silently dropping a chapter.
fn current(request: &Request) -> Result<Manuscript, String> {
    let owner = story(request)?;
    let root = &request.project_path;
    let folder = format!("stories/{}/manuscript", owner.id);
    let dir = root.join(&folder);
    if dir.canonicalize().ok().as_ref() != Some(&request.resolved_root.join(&folder)) {
        return Err("Cannot verify the manuscript folder.".into());
    }
    let mut chapters = Vec::new();
    let mut remaining = STORY_BYTES;
    for (index, entry) in fs::read_dir(dir).map_err(|e| e.to_string())?.enumerate() {
        if index >= DIRECTORY_ENTRIES {
            return Err(DIRECTORY_LIMIT.into());
        }
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().is_none_or(|ext| ext != "json") {
            continue;
        }
        let id = path
            .file_stem()
            .and_then(|s| s.to_str())
            .filter(|id| valid_id(id))
            .ok_or("Invalid manuscript filename.")?;
        let relative = format!("{folder}/{id}.json");
        if chapters.len() >= MAX_CHAPTERS {
            return Err(STORY_LIMIT.into());
        }
        let raw = bounded_text(request, &relative, remaining.min(DESCRIPTOR_BYTES), STORY_LIMIT)?;
        remaining -= raw.len() as u64;
        let doc: ManuscriptDocument =
            serde_json::from_str(&raw).map_err(|_| "Cannot read a chapter descriptor.")?;
        if doc.story_id != owner.id
            || doc.id != id
            || Path::new(&doc.metadata_path) != Path::new(&relative)
            || Path::new(&doc.content_path) != Path::new(&format!("{folder}/{id}.md"))
        {
            return Err("Chapter identity changed. Reopen the story.".into());
        }
        let content = bounded_text(
            request,
            &format!("{folder}/{id}.md"),
            remaining.min(CHAPTER_BYTES),
            STORY_LIMIT,
        )?;
        remaining -= content.len() as u64;
        chapters.push(Chapter {
            id: doc.id,
            title: doc.title,
            display_order: doc.display_order,
            saved_at: doc.last_saved_at,
            disk_version: disk_version(&[Some(&raw), Some(&content)]),
            content,
        });
    }
    chapters.sort_by(|a, b| (a.display_order, &a.id).cmp(&(b.display_order, &b.id)));
    Ok(Manuscript { story_name: owner.name, chapters })
}

impl Milestone {
    /// Listing never transports chapter bodies to the renderer.
    fn summary(&self) -> Value {
        json!({"id":self.id,"name":self.name,"created_at":self.created_at,
            "story_name":self.manuscript.story_name,"chapter_count":self.manuscript.chapters.len(),
            "word_count":self.manuscript.chapters.iter().map(|c| word_count(&c.content)).sum::<usize>()})
    }
}

/// File names come only from parsed UUIDs. Detect replacements before using any text.
fn read(request: &Request, id: Uuid, limit: u64) -> Result<File, String> {
    let raw = bounded_text(request, &format!("{FOLDER}/{id}.json"), limit, FILE_LIMIT)?;
    let file: File = serde_json::from_str(&raw).map_err(|_| DAMAGED)?;
    drop(raw);
    let m = &file.snapshot;
    let mut seen = HashSet::new();
    if m.version != 1
        || m.id != id
        || m.project_id != request.project_id
        || !valid_id(&m.story_id)
        || m.name.trim().is_empty()
        || digest(m)? != file.checksum
        || m.manuscript.chapters.iter().any(|c| !valid_id(&c.id) || !seen.insert(&c.id))
    {
        return Err(DAMAGED.into());
    }
    Ok(file)
}

/// Preserve malformed files and list independent healthy checkpoints newest first.
fn list(request: &Request, after: Option<Uuid>) -> Result<Value, String> {
    let folder = request.project_path.join(FOLDER);
    let mut rows = Vec::new();
    let mut damaged = 0;
    let mut oversized = 0;
    let mut files = Vec::new();
    if folder.is_symlink() {
        return Err("Invalid milestones folder.".into());
    }
    if folder.try_exists().map_err(|e| e.to_string())? {
        if folder.canonicalize().ok() != Some(request.resolved_root.join(FOLDER)) {
            return Err("Invalid milestones folder.".into());
        }
        for (index, entry) in fs::read_dir(folder).map_err(|e| e.to_string())?.enumerate() {
            if index >= DIRECTORY_ENTRIES {
                return Err(DIRECTORY_LIMIT.into());
            }
            let Ok(entry) = entry else {
                damaged += 1;
                continue;
            };
            let path = entry.path();
            if path.extension().is_none_or(|ext| ext != "json") {
                continue;
            }
            let id = path
                .file_stem()
                .and_then(|s| s.to_str())
                .and_then(|s| Uuid::parse_str(s).ok())
                .filter(|id| path.file_name() == Some(std::ffi::OsStr::new(&format!("{id}.json"))));
            let Some((id, meta)) = id.zip(entry.metadata().ok()).filter(|(_, m)| m.is_file())
            else {
                damaged += 1;
                continue;
            };
            if meta.len() > FILE_BYTES {
                oversized += 1;
                continue;
            }
            files.push((meta.modified().ok(), id, meta.len()));
        }
    }
    // Sort metadata before opening the files. The continuation is an identity, never a path.
    files.sort_unstable_by(|a, b| b.cmp(a));
    // Directory-wide invalid names were counted on the first page. Only count unreadable
    // payloads from this page when appending to the renderer's running warning total.
    if after.is_some() {
        damaged = 0;
    }
    let start = match after {
        None => 0,
        Some(id) => files.iter().position(|row| row.1 == id).ok_or(STALE)? + 1,
    };
    let mut remaining = FILE_BYTES;
    let mut next = None;
    for (i, &(_, id, bytes)) in files.iter().enumerate().skip(start) {
        if i - start >= PAGE_FILES || bytes > remaining {
            next = Some(files[i - 1].1);
            break;
        }
        remaining -= bytes;
        let Ok(file) = read(request, id, bytes) else {
            damaged += 1;
            continue;
        };
        if file.snapshot.story_id == request.story_id {
            rows.push(file.snapshot.summary());
        }
    }
    rows.sort_by(|a, b| {
        b["created_at"]
            .as_str()
            .cmp(&a["created_at"].as_str())
            .then_with(|| b["id"].as_str().cmp(&a["id"].as_str()))
    });
    Ok(json!({"milestones":rows,"damaged":damaged,"oversized":oversized,"next":next}))
}

/// Capture one saved inventory under the project lock. A second read detects external writers
/// that do not participate in the lock. Publish a complete new file or leave the originals alone.
fn capture(request: &Request, name: &str) -> Result<Value, String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 120 || name.chars().any(char::is_control) {
        return Err("Give the milestone a name of 1 to 120 characters.".into());
    }
    let manuscript = current(request)?;
    if manuscript.chapters.is_empty() {
        return Err("Add a saved chapter before creating a milestone.".into());
    }
    let snapshot = Milestone {
        version: 1,
        id: Uuid::new_v4(),
        project_id: request.project_id.clone(),
        story_id: request.story_id.clone(),
        name: name.into(),
        created_at: now_rfc3339(),
        manuscript,
    };
    let file = File { checksum: digest(&snapshot)?, snapshot };
    let bytes = encode(&file)?;
    let root = &request.project_path;
    if current(request)? != file.snapshot.manuscript {
        return Err(STALE.into());
    }
    verify_project(root, &request.project_id, &request.resolved_root)?;
    ensure_folder(root, Path::new(FOLDER))?;
    room_for_capture(&root.join(FOLDER))?;
    write_new_atomic(&root.join(FOLDER).join(format!("{}.json", file.snapshot.id)), &bytes)?;
    Ok(file.snapshot.summary())
}

/// Compare surviving positions separately from absolute positions. Adding a prologue should
/// not label every following chapter as reordered.
fn comparison(before: &Manuscript, after: &Manuscript, token: &str) -> Value {
    let index = |chapters: &[Chapter]| -> HashMap<String, usize> {
        chapters.iter().enumerate().map(|(i, c)| (c.id.clone(), i)).collect()
    };
    let left = index(&before.chapters);
    let right = index(&after.chapters);
    let ranks = |chapters: &[Chapter], other: &HashMap<String, usize>| -> HashMap<String, usize> {
        chapters
            .iter()
            .filter(|c| other.contains_key(&c.id))
            .enumerate()
            .map(|(i, c)| (c.id.clone(), i))
            .collect()
    };
    let left_rank = ranks(&before.chapters, &right);
    let right_rank = ranks(&after.chapters, &left);
    let mut rows = Vec::new();
    for chapter in
        after.chapters.iter().chain(before.chapters.iter().filter(|c| !right.contains_key(&c.id)))
    {
        let id = &chapter.id;
        let old = left.get(id).map(|i| &before.chapters[*i]);
        let new = right.get(id).map(|i| &after.chapters[*i]);
        let pair = old.zip(new);
        let renamed = pair.is_some_and(|(a, b)| a.title != b.title);
        let text_changed = pair.is_some_and(|(a, b)| a.content != b.content);
        let reordered = left_rank.get(id) != right_rank.get(id);
        let change = if old.is_none() {
            "added"
        } else if new.is_none() {
            "removed"
        } else if renamed || text_changed || reordered {
            "changed"
        } else {
            "unchanged"
        };
        rows.push(json!({"id":id, "title":chapter.title,"old_title":old.map(|c| &c.title),
            "position":right.get(id).map(|n| n+1),"old_position":left.get(id).map(|n| n+1),
            "change":change,"renamed":renamed,"text_changed":text_changed,"reordered":reordered}));
    }
    json!({"chapters":rows,"token":token})
}

/// Resolve both endpoints on each request. Inspect rechecks the same comparison for staging
/// and again for acceptance. A changed chapter outside the selection also expires this review.
fn compare(
    request: &Request,
    from: Uuid,
    to: Option<Uuid>,
    inspect: Option<(&str, &str)>,
) -> Result<Value, String> {
    let source = read(request, from, FILE_BYTES)?;
    if source.snapshot.story_id != request.story_id || to == Some(from) {
        return Err(STALE.into());
    }
    let before = source.snapshot.manuscript;
    let (after, version) = if let Some(id) = to {
        let target = read(request, id, FILE_BYTES)?;
        if target.snapshot.story_id != request.story_id {
            return Err(STALE.into());
        }
        (target.snapshot.manuscript, target.checksum)
    } else {
        let saved = current(request)?;
        let version = digest(&saved)?;
        (saved, version)
    };
    let token = disk_version(&[
        Some(&source.checksum),
        Some(&version),
        Some(&request.resolved_root.to_string_lossy()),
    ]);
    let Some((id, expected)) = inspect else {
        return Ok(comparison(&before, &after, &token));
    };
    if token != expected {
        return Err(STALE.into());
    }
    let old = before.chapters.iter().find(|c| c.id == id);
    let new = after.chapters.iter().find(|c| c.id == id);
    if old.is_none() && new.is_none() {
        return Err(STALE.into());
    }
    let a = old.map_or("", |c| c.content.as_str());
    let b = new.map_or("", |c| c.content.as_str());
    if !allow_diff(a, b) {
        return Ok(
            json!({"before":old, "after":new, "diff":"", "diff_omitted":true, "token":token}),
        );
    }
    let input = InternedInput::new(a, b);
    let mut diff = Diff::compute(Algorithm::Histogram, &input);
    diff.postprocess_lines(&input);
    let lines = diff
        .unified_diff(&BasicLineDiffPrinter(&input.interner), UnifiedDiffConfig::default(), &input)
        .to_string();
    Ok(json!({"before":old, "after":new, "diff":lines, "token":token}))
}

/// Reject pending recovery journals without replaying an unrelated edit from the history dialog.
pub fn run(request: Request) -> Result<Value, String> {
    let _lock = SaveTransaction::begin_review(
        &request.project_path,
        &request.project_id,
        &request.resolved_root,
    )?;
    story(&request)?;
    let result = match &request.action {
        Action::List { after } => list(&request, *after),
        Action::Capture { name } => capture(&request, name),
        Action::Compare { from_id, to_id } => compare(&request, *from_id, *to_id, None),
        Action::Inspect { from_id, to_id, document_id, token } => {
            compare(&request, *from_id, *to_id, Some((document_id, token)))
        }
    }?;
    verify_project(&request.project_path, &request.project_id, &request.resolved_root)?;
    Ok(result)
}

#[cfg(test)]
mod tests;
