//! Keep author-visible selection spans and conservative whole-document eligibility in one place.
use crate::{
    models::{
        ai_harness_selection_edit::SelectionTextRange, manuscript_document::ManuscriptDocument,
        project_workspace::ProjectWorkspace, story_memory::ScenePolicy,
    },
    services::document_store::{
        scene_boundaries::ranges,
        scenes::{self, Chapter},
    },
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;

/// Each choice belongs to a single preview. Widening the excerpt requires a new ticket.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SelectionMode {
    /// Limit the excerpt to the one scene containing the selection.
    #[default]
    Scene,
    /// Suppress all surrounding prose, including across ambiguous boundaries.
    Selection,
    /// The author reviewed the bounded window across scene breaks.
    Nearby,
}

/// The two strings are the literal provider inputs. Keep the selected range separate
/// from its surroundings so even a literal "[selected text]" cannot confuse slicing.
#[derive(Default, Serialize)]
pub(super) struct SelectionPreview {
    pub selected: String,
    pub excerpt: String,
    pub before_bytes: usize,
    pub after_bytes: usize,
    pub needs_choice: bool,
}

impl SelectionPreview {
    /// Charge the actual UTF-8 strings, including omission markers.
    pub(super) fn bytes(&self) -> usize {
        self.selected.len() + self.excerpt.len()
    }
}

/// Resolve the original editor range against the supplied draft, including CRLF and emoji.
/// A selection crossing a delimiter cannot silently borrow a neighboring scene.
pub(super) fn selection_context(
    text: &str,
    range: &Value,
    window: usize,
    mode: SelectionMode,
) -> Result<SelectionPreview, String> {
    let selection: SelectionTextRange =
        serde_json::from_value(range.clone()).map_err(|_| "invalid_selection")?;
    let selected = super::text_edit::slice_by_utf16_range(text, selection.start, selection.end)
        .filter(|slice| !slice.trim().is_empty() && *slice == selection.text)
        .ok_or("stale_source")?;
    let start = selected.as_ptr() as usize - text.as_ptr() as usize;
    let end = start + selected.len();
    let bounds = match mode {
        SelectionMode::Selection => Some(start..end),
        SelectionMode::Nearby => Some(0..text.len()),
        SelectionMode::Scene => ranges(text).into_iter().find(|r| start >= r.start && end <= r.end),
    };
    let needs_choice = bounds.is_none();
    let bounds = bounds.unwrap_or(start..end);
    let radius = (window / 16).min(2048);
    let mut left = start.saturating_sub(radius).max(bounds.start);
    let mut right = end.saturating_add(radius).min(bounds.end);
    while !text.is_char_boundary(left) {
        left += 1;
    }
    while !text.is_char_boundary(right) {
        right -= 1;
    }
    let excerpt = format!(
        "{}{}[selected text]{}{}",
        if left > bounds.start { "…" } else { "" },
        &text[left..start],
        &text[end..right],
        if right < bounds.end { "…" } else { "" }
    );
    Ok(SelectionPreview {
        selected: selection.text,
        excerpt,
        before_bytes: start - left,
        after_bytes: right - end,
        needs_choice,
    })
}

const UNKNOWN: &str = "Missing or uncertain scene details";

/// Only an unambiguous, same-project exact event can supply a year. Use checked arithmetic
/// for signed offsets, matching the scene controls rather than inferring narrative order.
fn plan_year(plan: &Value, workspace: &ProjectWorkspace) -> Option<i32> {
    let year = |value: &Value| i32::try_from(value.as_i64()?).ok();
    if plan["event"].is_null() {
        return year(&plan["year"]);
    }
    if !plan["year"].is_null() {
        return None;
    }
    let id = plan["event"].as_str().filter(|s| !s.trim().is_empty())?;
    let mut matches = workspace.timeline_events.iter().filter(|e| e.id == id);
    let event = matches.next()?;
    if matches.next().is_some()
        || event.project_id != workspace.project_id
        || event.date_mode != "exact"
        || event.relative_to_event_id.is_some()
    {
        return None;
    }
    let offset = if plan["offset"].is_null() { 0 } else { year(&plan["offset"])? };
    event.year?.checked_add(offset)
}

/// The catalog, pins and later model follow-ups can expose a complete document. Admit
/// only a fully verified chapter rather than approving one early hit and exposing the rest.
pub(crate) fn verified_chapter(
    root: &Path,
    workspace: &ProjectWorkspace,
    doc: &ManuscriptDocument,
    text: &str,
    policy: &ScenePolicy,
) -> Result<String, &'static str> {
    let cutoff = policy.cutoff.filter(|_| policy.mode == "scene").ok_or(UNKNOWN)?;
    let mut stories = workspace.stories.iter().filter(|story| story.id == doc.story_id);
    if stories.next().is_none_or(|story| story.project_id != workspace.project_id)
        || stories.next().is_some()
    {
        return Err(UNKNOWN);
    }
    let chapter = Chapter::load(root, &doc.story_id, &doc.id).map_err(|_| UNKNOWN)?;
    // Inventory reads can project order and entity links. Check the disclosed title
    // directly instead of requiring byte equality for unrelated projected fields.
    if serde_json::from_str::<ManuscriptDocument>(&chapter.raw).map_err(|_| UNKNOWN)?.title
        != doc.title
    {
        return Err(UNKNOWN);
    }
    if chapter.body != text {
        return Err("Unsaved chapter has unverified scene dates");
    }
    let plans = scenes::verified_scene_plans(&chapter).map_err(|_| UNKNOWN)?;
    let plans = plans.as_array().ok_or(UNKNOWN)?;
    let spans = ranges(text);
    if spans.is_empty() || plans.len() != spans.len() {
        return Err(UNKNOWN);
    }
    // Header text outside any scene could disclose unverified prose in a full-source pin.
    if !text[..spans[0].start].trim().is_empty() {
        return Err(UNKNOWN);
    }
    let mut seen = vec![false; spans.len()];
    for plan in plans {
        let index = plan["index"].as_u64().and_then(|n| usize::try_from(n).ok()).ok_or(UNKNOWN)?;
        let slot = seen.get_mut(index).ok_or(UNKNOWN)?;
        if std::mem::replace(slot, true) {
            return Err(UNKNOWN);
        }
        if plan_year(plan, workspace).ok_or(UNKNOWN)? > cutoff {
            return Err("A scene is later than the cutoff");
        }
        let pov = plan["pov"].as_str();
        if let Some(id) = pov {
            let mut entries = workspace.world_entries.iter().filter(|e| e.id == id);
            if entries.next().is_none_or(|e| e.project_id != workspace.project_id)
                || entries.next().is_some()
            {
                return Err(UNKNOWN);
            }
        }
        if policy.viewpoint_id.is_some() && policy.viewpoint_id.as_deref() != pov {
            return Err("A scene has a different or unknown viewpoint");
        }
    }
    // Hash exactly the verified plan snapshot, never a later read of the same filename.
    scenes::structure_context_from_raw(&chapter.raw, doc, workspace).map_err(|_| UNKNOWN)
}
