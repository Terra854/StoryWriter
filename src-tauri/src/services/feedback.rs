//! Review externally authored feedback as editorial items. No manuscript write path exists here.
use super::{
    document_store::scenes::{verify_story, Chapter},
    editorial::Item,
    import_export::office::read_word_comments,
    project_store::{
        atomic_write::{disk_version, read_consistent_bound},
        project_lifecycle::now_rfc3339,
    },
};
use crate::models::{
    manuscript_document::ManuscriptDocument,
    story_memory::{make_anchor, SourceKey},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    fs,
    io::Read,
    path::{Path, PathBuf},
};

const STALE: &str = "The source or chapter changed. Preview the feedback again.";
const BAD: &str = "Choose a regular local TXT, JSON or DOCX file without links.";
const DUPLICATE: &str =
    "This feedback was already imported or selected twice. Review the list again.";

/// The renderer can name a local source and a saved destination, never supply accepted prose.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Source {
    path: PathBuf,
    reviewer: String,
    story_id: String,
    document_id: String,
    disk_version: String,
}

/// Preview uses the same project owner guard as the editorial write transaction.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    project_path: PathBuf,
    resolved_root: PathBuf,
    project_id: String,
    source: Source,
}

/// Rebuild the preview inside the editorial transaction instead of trusting returned rows.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Import {
    source: Source,
    token: String,
    ids: Vec<String>,
}

/// A JSON packet may specify a reviewer once, with optional overrides for individual notes.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Packet {
    reviewer: Option<String>,
    notes: Vec<Note>,
}

/// Both Word and plain text are converted to this deliberately narrow author-facing schema.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Note {
    note: String,
    quote: Option<String>,
    reviewer: Option<String>,
    date: Option<String>,
}

/// Only a unique literal match receives a range. Missing quotes stay available for review.
#[derive(Debug, Serialize)]
struct Row {
    id: String,
    reviewer: String,
    note: String,
    quote: String,
    date: Option<String>,
    location: &'static str,
    start: Option<usize>,
    duplicate: bool,
}

/// Local preview rows never include a full chapter, file path, model instructions or edit.
#[derive(Debug, Serialize)]
pub struct Preview {
    token: String,
    source: String,
    warnings: Vec<String>,
    rows: Vec<Row>,
}

/// Reject redirected inputs and cap the actual stream even if the source grows after stat.
fn read_file(path: &Path, limit: u64) -> Result<Vec<u8>, String> {
    if !path.is_absolute() || path.components().any(|c| c == std::path::Component::ParentDir) {
        return Err(BAD.into());
    }
    #[cfg(windows)]
    {
        use std::path::{Component, Prefix};
        let Some(Component::Prefix(prefix)) = path.components().next() else {
            return Err(BAD.into());
        };
        if !matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_))
            || path.file_name().is_none_or(|v| v.to_string_lossy().contains(':'))
        {
            return Err(BAD.into());
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // A local-looking parent junction could redirect to a network share. Inspect
        // ancestors from the drive down, before following any component to the file.
        for part in path.ancestors().collect::<Vec<_>>().into_iter().rev() {
            if fs::symlink_metadata(part).map_err(|_| BAD)?.file_attributes() & 0x400 != 0 {
                return Err(BAD.into());
            }
        }
    }
    let meta = fs::symlink_metadata(path).map_err(|_| BAD)?;
    if !meta.is_file() || meta.is_symlink() {
        return Err(BAD.into());
    }
    let size = "Feedback files must be at most 16 MiB for Word or 1 MiB for text and JSON.";
    if meta.len() > limit {
        return Err(size.into());
    }
    let mut bytes = Vec::new();
    fs::File::open(path)
        .map_err(|_| BAD)?
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| BAD)?;
    if bytes.len() as u64 > limit {
        return Err(size.into());
    }
    if bytes.len() as u64 != meta.len() {
        return Err(STALE.into());
    }
    Ok(bytes)
}

/// Use the selected extension only; links and field instructions in the source are never followed.
fn parse(bytes: &[u8], extension: &str, warnings: &mut Vec<String>) -> Result<Packet, String> {
    if extension == "docx" {
        let notes = read_word_comments(bytes, warnings)?
            .into_iter()
            .map(|c| Note { note: c.note, quote: c.quote, reviewer: c.reviewer, date: c.date })
            .collect();
        return Ok(Packet { reviewer: None, notes });
    }
    let text = std::str::from_utf8(bytes).map_err(|_| "Feedback must use UTF-8.")?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    if extension == "json" {
        serde_json::from_str(text).map_err(|_| {
            "Check the JSON notes array and each note, reviewer, quote and date.".into()
        })
    } else {
        Ok(Packet {
            reviewer: None,
            notes: vec![Note { note: text.into(), quote: None, reviewer: None, date: None }],
        })
    }
}

/// Count overlapping occurrences too: a quote of “aa” in “aaa” is ambiguous.
fn locate(body: &str, quote: &str) -> (&'static str, Option<usize>) {
    let Some(first) = quote.chars().next() else { return ("chapter", None) };
    let Some(at) = body.find(quote) else { return ("missing", None) };
    if body[at + first.len_utf8()..].contains(quote) {
        return ("ambiguous", None);
    }
    ("exact", Some(body[..at].encode_utf16().count()))
}

/// Validate each row before creating an identity. The source filename and date deliberately
/// do not distinguish repeated copies of the same reviewer's comment on the same passage.
fn inspect(root: &Path, project: &str, source: &Source) -> Result<(Preview, Chapter), String> {
    verify_story(root, project, &source.story_id)?;
    let chapter = Chapter::load(root, &source.story_id, &source.document_id)?;
    if chapter.version() != source.disk_version {
        return Err(STALE.into());
    }
    let extension =
        source.path.extension().and_then(|v| v.to_str()).ok_or(BAD)?.to_ascii_lowercase();
    let limit = match extension.as_str() {
        "txt" | "json" => 1024 * 1024,
        "docx" => 16 * 1024 * 1024,
        _ => return Err(BAD.into()),
    };
    let bytes = read_file(&source.path, limit)?;
    let filename = source.path.file_name().and_then(|v| v.to_str()).ok_or(BAD)?;
    if filename.len() > 900 || filename.chars().any(char::is_control) {
        return Err(BAD.into());
    }
    let mut warnings = vec![];
    let packet = parse(&bytes, &extension, &mut warnings)?;
    if packet.notes.is_empty() || packet.notes.len() > 100 {
        return Err("Choose a source with 1–100 visible reader notes.".into());
    }
    let serialized = serde_json::to_string(source).map_err(|_| BAD)?;
    let fingerprint = format!("{:x}", Sha256::digest(&bytes));
    let token = disk_version(&[Some(project), Some(&serialized), Some(&fingerprint)]);
    let mut seen = HashSet::new();
    let mut rows = vec![];
    for row in packet.notes {
        let reviewer =
            [row.reviewer.as_deref(), packet.reviewer.as_deref(), Some(&source.reviewer)]
                .into_iter()
                .flatten()
                .map(str::trim)
                .find(|v| !v.is_empty())
                .unwrap_or("Reader");
        let quote = row.quote.unwrap_or_default();
        if row.note.trim().is_empty()
            || row.note.chars().count() > 16_000
            || reviewer.chars().count() > 200
            || reviewer.chars().any(char::is_control)
            || row
                .date
                .as_ref()
                .is_some_and(|d| d.chars().count() > 100 || d.chars().any(char::is_control))
            || quote.encode_utf16().count() > 4000
            || (!quote.is_empty() && quote.trim().is_empty())
            || [&row.note, &quote]
                .iter()
                .any(|v| v.chars().any(|c| c.is_control() && !matches!(c, '\r' | '\n' | '\t')))
        {
            return Err(
                "Check for blank or oversized notes, quotes, reviewer names or dates.".into()
            );
        }
        let id = disk_version(&[
            Some(project),
            Some(&source.story_id),
            Some(&source.document_id),
            Some(reviewer),
            Some(&quote),
            Some(row.note.trim()),
        ]);
        let (location, start) = locate(&chapter.body, &quote);
        rows.push(Row {
            duplicate: !seen.insert(id.clone()),
            id,
            reviewer: reviewer.into(),
            quote,
            note: row.note,
            date: row.date,
            location,
            start,
        });
    }
    Ok((
        Preview {
            token,
            source: format!("{} · {filename}", extension.to_ascii_uppercase()),
            warnings,
            rows,
        },
        chapter,
    ))
}

/// Only a local preview is returned. It grants no permission to modify the chapter.
pub fn preview(request: Request) -> Result<Preview, String> {
    let root = &request.project_path;
    read_consistent_bound(root, &request.project_id, &request.resolved_root, || {
        Ok(inspect(root, &request.project_id, &request.source)?.0)
    })
}

/// Called under the editorial store's existing project lock and library-version guard.
/// Stage all rows before mutating the in-memory collection so a rejected choice adds nothing.
pub(crate) fn apply(
    root: &Path,
    project_id: &str,
    items: &mut Vec<Item>,
    import: Import,
) -> Result<(), String> {
    let source = &import.source;
    let (preview, chapter) = inspect(root, project_id, source)?;
    if preview.token != import.token
        || import.ids.is_empty()
        || import.ids.len() > preview.rows.len()
    {
        return Err(STALE.into());
    }
    let meta: ManuscriptDocument = serde_json::from_str(&chapter.raw).map_err(|_| STALE)?;
    let mut seen: HashSet<&str> =
        items.iter().filter_map(|item| item.origin_key.as_deref()).collect();
    let mut pending = vec![];
    let now = now_rfc3339();
    for id in &import.ids {
        if !seen.insert(id) {
            return Err(DUPLICATE.into());
        }
        let row = preview.rows.iter().find(|row| &row.id == id && !row.duplicate).ok_or(STALE)?;
        let anchor = if let Some(start) = row.start {
            Some(
                make_anchor(
                    SourceKey {
                        project_id: project_id.into(),
                        kind: "manuscript".into(),
                        story_id: Some(source.story_id.clone()),
                        document_id: source.document_id.clone(),
                    },
                    "body",
                    &meta.title,
                    None,
                    &chapter.body,
                    start,
                    start + row.quote.encode_utf16().count(),
                )
                .ok_or(STALE)?,
            )
        } else {
            None
        };
        pending.push(Item {
            id: uuid::Uuid::new_v4().to_string(),
            kind: "feedback".into(),
            story_id: source.story_id.clone(),
            document_id: Some(source.document_id.clone()),
            anchor,
            title: format!("Feedback from {}", row.reviewer).chars().take(200).collect(),
            body: row.note.clone(),
            status: "open".into(),
            priority: "normal".into(),
            origin: "feedback".into(),
            origin_key: Some(id.clone()),
            reviewer: row.reviewer.clone(),
            source_date: row.date.clone(),
            source_quote: row.quote.clone(),
            provenance: format!("{} · {}", preview.source, row.location),
            created_at: now.clone(),
            updated_at: now.clone(),
            ..Item::default()
        });
    }
    items.extend(pending);
    Ok(())
}

#[cfg(test)]
mod tests;
