//! Resolve only the author's selected guide entries against the current, permitted manuscript.
use super::disclosure::{Scope, Sources};
use crate::{
    models::project_workspace::ProjectWorkspace,
    services::{
        document_store::scenes::{verify_story, Chapter},
        project_store::atomic_write::read_consistent_bound,
    },
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::HashSet, path::Path};

mod storage;
pub use storage::{load, read_passage, save, Change, Owner, Passage, PassageRequest, Saved};

/// Request-scoped choices. Never store this selection alongside the guide library.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuideSelection {
    pub version: String,
    pub ids: Vec<String>,
}

/// Narration and dialogue have separate purposes even when they name the same character.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Style,
    Narrator,
    Voice,
    Preset,
    Constraint,
    Passage,
}

impl Kind {
    /// Use the same plain labels in the disclosure and the approved prompt.
    fn label(self) -> &'static str {
        match self {
            Self::Style => "Project style",
            Self::Narrator => "Narrator preferences",
            Self::Voice => "Character dialogue",
            Self::Preset => "Writing preset",
            Self::Constraint => "Constraint",
            Self::Passage => "Example passage",
        }
    }
}

/// Browser selections count UTF-16 units and use LF even when the saved prose is CRLF.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Reference {
    story_id: String,
    document_id: String,
    disk_version: String,
    start: usize,
    end: usize,
}

/// Names and directions are author-entered. Character identity never pulls in world notes.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Guide {
    id: String,
    kind: Kind,
    name: String,
    #[serde(default)]
    subject: String,
    instructions: String,
    reference: Option<Reference>,
    #[serde(default)]
    updated_at: String,
}

const STALE: &str = "The example changed or is unavailable. Select it again from a saved chapter.";
const OUTSIDE: &str =
    "The example is outside the approved scope or scene. Deselect it or review the scope.";
const CHANGED: &str = "Writing guides changed. Refresh the library and select the entries again.";

/// Keep the scope picker available for a missing chapter without exposing filesystem or
/// parser errors in the disclosure. A blocked projection cannot be sent to a provider.
pub(super) fn blocker(error: &str) -> &'static str {
    match error {
        STALE => STALE,
        OUTSIDE => OUTSIDE,
        CHANGED => CHANGED,
        _ => "Cannot verify these writing guides. Refresh the library or remove the attachments.",
    }
}

/// Map a DOM range to exact saved bytes without splitting surrogate pairs or line endings.
fn span(body: &str, source: &Reference) -> Result<std::ops::Range<usize>, String> {
    if source.start >= source.end || source.end - source.start > 4000 {
        return Err("Select a passage of up to 4,000 characters.".into());
    }
    let mut chars = body.char_indices().peekable();
    let mut units = 0;
    let mut from = None;
    while let Some((at, ch)) = chars.next() {
        if units == source.start {
            from = Some(at);
        }
        if units == source.end {
            return Ok(from.ok_or(STALE)?..at);
        }
        if ch == '\r' && chars.peek().is_some_and(|(_, next)| *next == '\n') {
            chars.next();
        }
        units += ch.len_utf16();
    }
    if units == source.end {
        return Ok(from.ok_or(STALE)?..body.len());
    }
    Err(STALE.into())
}

/// Only saved prose at the reviewed version can supply a quote, even if it moved intact.
fn example(
    root: &Path,
    project: &str,
    source: &Reference,
) -> Result<(Chapter, std::ops::Range<usize>), String> {
    verify_story(root, project, &source.story_id).map_err(|_| STALE)?;
    let chapter = Chapter::load(root, &source.story_id, &source.document_id).map_err(|_| STALE)?;
    if chapter.version() != source.disk_version {
        return Err(STALE.into());
    }
    let range = span(&chapter.body, source)?;
    if chapter.body[range.clone()].trim().is_empty() {
        return Err("Select a passage containing text.".into());
    }
    Ok((chapter, range))
}

/// A separate example must not open a restricted chapter, cross a scene boundary, or
/// restore the old saved text behind a newer unsaved draft in the frozen request.
fn permitted_quote(
    root: &Path,
    workspace: &ProjectWorkspace,
    scope: &Scope,
    allowed: &Sources,
    input: &Value,
    source: &Reference,
) -> Result<String, String> {
    if !allowed.contains(&(source.story_id.clone(), source.document_id.clone())) {
        return Err(OUTSIDE.into());
    }
    let doc = workspace
        .documents
        .iter()
        .find(|d| d.story_id == source.story_id && d.id == source.document_id)
        .ok_or(STALE)?;
    let (chapter, range) = example(root, &workspace.project_id, source)?;
    let snapshot = std::iter::once(&input["loaded_document"])
        .chain(input["loaded_context_documents"].as_array().into_iter().flatten())
        .find(|value| {
            value["story_id"] == source.story_id && value["document_id"] == source.document_id
        })
        .ok_or(OUTSIDE)?;
    if snapshot["content"].as_str() != Some(&chapter.body)
        || snapshot["title"].as_str() != Some(&doc.title)
    {
        return Err(STALE.into());
    }
    if let Some(policy) =
        scope.temporal.as_ref().filter(|p| scope.strict_scene && p.mode == "scene")
    {
        let (_, spans) =
            super::scene_scope::eligible_scenes(root, workspace, doc, &chapter.body, policy)
                .map_err(|_| OUTSIDE)?;
        if !spans.iter().any(|s| s.start <= range.start && s.end >= range.end) {
            return Err(OUTSIDE.into());
        }
    }
    Ok(chapter.body[range].to_owned())
}

/// Projection runs during preview and again at dispatch. No selection performs no library I/O.
pub(super) fn resolve(
    root: &Path,
    workspace: &ProjectWorkspace,
    scope: &Scope,
    allowed: &Sources,
    input: &Value,
) -> Result<String, String> {
    let Some(selection) = &scope.writing_guides else { return Ok(String::new()) };
    if selection.ids.is_empty() || selection.ids.len() > 8 {
        return Err("Choose between one and eight writing guides.".into());
    }
    read_consistent_bound(root, &workspace.project_id, Path::new(&workspace.resolved_root), || {
        let library = storage::current(root, &workspace.project_id)?;
        if selection.version != library.version() {
            return Err(CHANGED.into());
        }
        let mut seen = HashSet::new();
        let mut pieces = vec![];
        for id in &selection.ids {
            super::operations::checkpoint()?;
            if !seen.insert(id) {
                return Err(CHANGED.into());
            }
            let guide = library.guides.iter().find(|g| g.id == *id).ok_or(CHANGED)?;
            let mut text = format!("{} — {}", guide.kind.label(), guide.name);
            if !guide.subject.is_empty() {
                text.push_str(&format!(" ({})", guide.subject));
            }
            if !guide.instructions.is_empty() {
                text.push('\n');
                text.push_str(&guide.instructions);
            }
            if let Some(source) = &guide.reference {
                let quote = permitted_quote(root, workspace, scope, allowed, input, source)?;
                text.push_str("\nQuoted example, for style only:\n");
                text.push_str(&quote);
            }
            pieces.push(text);
        }
        Ok(pieces.join("\n\n"))
    })
}

#[cfg(test)]
mod tests;
