//! Read-only story metrics. Bound the source snapshot under the project's shared lock,
//! then parse the publication text off the UI thread without holding up editor saves.
use crate::{
    models::manuscript_document::ManuscriptDocument,
    services::{
        document_store::{
            scenes::verify_story,
            word_and_scene_counts::{scene_count, word_count},
        },
        import_export::preflight_prose,
        project_store::{
            atomic_write::read_consistent_bound, path_safety::join_project_path,
            project_lifecycle::manuscript_metadata_path,
        },
        revisions::revision_history::activity_rows,
    },
};
use regex::Regex;
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    collections::HashSet,
    fs,
    io::{ErrorKind, Read},
    path::Path,
    sync::LazyLock,
};

const MIB: usize = 1024 * 1024;
const MAX_CHAPTERS: usize = 500;
const MAX_CHAPTER: usize = 2 * MIB;
const MAX_SNAPSHOT: usize = 24 * MIB;
const MAX_HISTORY: usize = 8 * MIB;

/// An open tab can deliberately contain an empty draft. A missing overlay means saved text.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Choice {
    id: String,
    draft: Option<String>,
    #[serde(default)]
    omit: bool,
}

/// Identity comes from the opened workspace. Selected publication chapters are saved-only.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MetricsRequest {
    project_path: String,
    resolved_root: String,
    project_id: String,
    story_id: String,
    saved_only: bool,
    chapters: Vec<Choice>,
}

/// Keep oversized or inaccessible files out of both aggregate counts and publication checks.
fn bounded(path: &Path, limit: usize) -> Result<Vec<u8>, &'static str> {
    let unavailable = "File unavailable or unsafe.";
    let meta = fs::symlink_metadata(path).map_err(|_| unavailable)?;
    if !meta.is_file() {
        return Err(unavailable);
    }
    if meta.len() > limit as u64 {
        return Err("File exceeds the review limit.");
    }
    // A second bound covers a file growing between the metadata check and the open.
    let mut bytes = Vec::new();
    fs::File::open(path)
        .and_then(|file| file.take(limit as u64 + 1).read_to_end(&mut bytes))
        .map_err(|_| unavailable)?;
    if bytes.len() > limit {
        return Err("File grew beyond the review limit.");
    }
    Ok(bytes)
}

/// A missing manifest is distinct from a healthy manifest with no rows in this scope.
fn history_snapshot(root: &Path) -> Result<Vec<u8>, &'static str> {
    let path = root.join("revisions/manifest.jsonl");
    if matches!(fs::symlink_metadata(&path), Err(e) if e.kind() == ErrorKind::NotFound) {
        return Err("No revision manifest is available.");
    }
    let bytes = bounded(&path, MAX_HISTORY)?;
    if bytes.iter().filter(|&&b| b == b'\n').take(24_001).count() > 24_000 {
        return Err("The revision manifest exceeds the review line limit.");
    }
    Ok(bytes)
}

/// Count recorded snapshots only. Old word counts and grouped saves cannot establish
/// words authored or elapsed writing time. Never open or return any revision text.
fn activity(snapshot: Result<Vec<u8>, &'static str>, request: &MetricsRequest) -> Value {
    let bytes = match snapshot {
        Ok(bytes) => bytes,
        Err(reason) => return json!({"unavailable":reason}),
    };
    let ids: HashSet<_> = request.chapters.iter().map(|c| c.id.as_str()).collect();
    let (rows, damaged) = activity_rows(bytes);
    let mut total = 0;
    let mut autosave = 0;
    let mut manual = 0;
    let mut revised = HashSet::new();
    for row in rows {
        if row.target_type == "manuscript"
            && row.story_id.as_deref() == Some(&request.story_id)
            && row.document_id.as_deref().is_some_and(|id| ids.contains(id))
        {
            total += 1;
            revised.insert(row.target_id);
            match row.source.as_str() {
                "autosave" => autosave += 1,
                "manual" => manual += 1,
                _ => {}
            }
        }
    }
    json!({"total":total,"manual":manual,"autosave":autosave,"chapters":revised.len(),"damaged":damaged})
}

/// Only fields required for the report survive past the read lock.
struct Saved {
    status: String,
    text: String,
}

/// Validate both metadata paths against the selected owner. A failed draft check never
/// substitutes the saved body, which might give a misleading result for the live story.
fn chapter(
    root: &Path,
    story: &str,
    choice: &Choice,
    remaining: &mut usize,
) -> Result<Saved, &'static str> {
    if choice.omit {
        return Err("Ambiguous identity or open draft beyond the review limit.");
    }
    let invalid = "Chapter details changed or are invalid.";
    let path = manuscript_metadata_path(root, story, &choice.id).map_err(|_| invalid)?;
    let raw = bounded(&path, (*remaining).min(MIB / 2))?;
    *remaining -= raw.len();
    let meta: ManuscriptDocument = serde_json::from_slice(&raw).map_err(|_| invalid)?;
    if meta.id != choice.id
        || meta.story_id != story
        || meta.kind != "chapter"
        || meta.status.len() > 160
        || join_project_path(root, &meta.metadata_path).map_err(|_| invalid)? != path
        || join_project_path(root, &meta.content_path).map_err(|_| invalid)?
            != path.with_extension("md")
    {
        return Err(invalid);
    }
    let bytes = bounded(&path.with_extension("md"), (*remaining).min(MAX_CHAPTER))?;
    *remaining -= bytes.len();
    let text = String::from_utf8(bytes).map_err(|_| "Chapter is not valid UTF-8.")?;
    Ok(Saved { status: meta.status, text })
}

/// Count editorial markers only in visible paragraphs, including a marker split across
/// styled runs. Return counts and compiler warnings without exposing any source snippets.
fn summarize(choice: &Choice, saved: Result<Saved, &'static str>) -> Value {
    static MARKERS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(?:TODO|TBD|FIXME|TK|XXX)\b|\[\s*(?:insert|add|write|finish|expand|placeholder)\b")
            .expect("valid editorial marker expression")
    });
    let saved = match saved {
        Ok(saved) => saved,
        Err(reason) => return json!({"id":choice.id,"omission":reason}),
    };
    let source = choice.draft.as_deref().unwrap_or(&saved.text);
    let mut row = json!({"id":choice.id,"status":saved.status,"words":word_count(source),
        "scenes":scene_count(source),"open":choice.draft.is_some(),"changed":source!=saved.text});
    match preflight_prose(source) {
        Ok((blocks, warnings)) => {
            let count: usize = blocks
                .iter()
                .map(|block| {
                    let paragraph =
                        block.runs.iter().map(|run| run.text.as_str()).collect::<String>();
                    MARKERS.find_iter(&paragraph).count()
                })
                .sum();
            row["visible"] = json!(!blocks.is_empty());
            row["markers"] = json!(count);
            row["warnings"] = json!(warnings);
        }
        Err(reason) => row["projection_error"] = json!(reason),
    }
    row
}

/// Detect an externally added chapter without loading its contents or silently claiming
/// complete coverage. A compile selection intentionally omits unselected siblings.
fn catalog_changed(root: &Path, request: &MetricsRequest) -> bool {
    if request.saved_only {
        return false;
    }
    let dir = root.join("stories").join(&request.story_id).join("manuscript");
    let Ok(entries) = fs::read_dir(dir) else { return true };
    let ids: HashSet<_> = request.chapters.iter().map(|c| c.id.as_str()).collect();
    for (index, entry) in entries.enumerate() {
        let Ok(entry) = entry else { return true };
        if index >= 4096 {
            return true;
        }
        let name = entry.file_name();
        let Some(name) = name.to_str() else { return true };
        if name.strip_suffix(".json").is_some_and(|id| !ids.contains(id)) {
            return true;
        }
    }
    false
}

/// Capture a single bounded, story-qualified set, then release the lock before projection.
fn metrics(request: MetricsRequest) -> Result<Value, String> {
    let root = Path::new(&request.project_path);
    let mut seen = HashSet::new();
    if request.chapters.is_empty()
        || request.chapters.len() > MAX_CHAPTERS
        || request.chapters.iter().any(|c| {
            c.id.is_empty()
                || c.id.len() > 512
                || !seen.insert(&c.id)
                || c.draft.as_ref().is_some_and(|d| request.saved_only || d.len() > MAX_CHAPTER)
        })
        || request.chapters.iter().flat_map(|c| &c.draft).map(String::len).sum::<usize>() > 12 * MIB
    {
        return Err("Check the selected chapters and open draft limits.".into());
    }
    // Check the small owner records before the shared read helpers deserialize them.
    // A linked revisions folder could otherwise redirect the shared lock itself.
    let manifest = root.join("storywriter.project.json");
    if root.join("revisions").is_symlink()
        || !fs::symlink_metadata(manifest).is_ok_and(|m| m.is_file() && m.len() <= MIB as u64)
    {
        return Err("Project details or revision directory unavailable.".into());
    }
    let (chapters, history, changed) = read_consistent_bound(
        root,
        &request.project_id,
        Path::new(&request.resolved_root),
        || {
            manuscript_metadata_path(root, &request.story_id, "owner")?;
            let stories = root.join("stories");
            let story = stories.join(&request.story_id);
            if stories.is_symlink()
                || story.is_symlink()
                || !fs::symlink_metadata(story.join("story.json"))
                    .is_ok_and(|m| m.is_file() && m.len() <= MIB as u64)
            {
                return Err("Story details unavailable.".into());
            }
            verify_story(root, &request.project_id, &request.story_id)?;
            if root.join("revisions").is_symlink() {
                return Err("Unsafe revision directory.".into());
            }
            let mut remaining = MAX_SNAPSHOT;
            let chapters = request
                .chapters
                .iter()
                .map(|choice| chapter(root, &request.story_id, choice, &mut remaining))
                .collect::<Vec<_>>();
            Ok((chapters, history_snapshot(root), catalog_changed(root, &request)))
        },
    )?;
    let rows = request
        .chapters
        .iter()
        .zip(chapters)
        .map(|(choice, saved)| summarize(choice, saved))
        .collect::<Vec<_>>();
    Ok(json!({"rows":rows,"activity":activity(history,&request),"catalog_changed":changed}))
}

/// Compute local analytics on demand. No model, external file or publication write is used.
#[tauri::command]
pub async fn editorial_metrics(request: MetricsRequest) -> Result<Value, String> {
    super::project::project_io(move || metrics(request)).await
}

#[cfg(test)]
#[path = "editorial_metrics_tests.rs"]
mod tests;
