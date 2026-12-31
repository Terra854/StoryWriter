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
    /// Exact original UTF-8 span, without display markers. Local retrieval rebases
    /// manuscript links against this span rather than searching for a repeated quote.
    #[serde(skip)]
    pub raw_range: std::ops::Range<usize>,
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
        raw_range: left..right,
        selected: selection.text,
        excerpt,
        before_bytes: start - left,
        after_bytes: right - end,
        needs_choice,
    })
}

/// Resolve one exact raw cursor. A UTF-16 offset cannot split a surrogate pair
/// or a Windows line ending, and a continuation cannot consume any source text.
pub(super) fn cursor_byte(text: &str, cursor: &SelectionTextRange) -> Result<usize, String> {
    if cursor.start != cursor.end || !cursor.text.is_empty() {
        return Err("invalid_cursor".into());
    }
    let point = super::text_edit::slice_by_utf16_range(text, cursor.start, cursor.end)
        .ok_or("invalid_cursor")?;
    let byte = point.as_ptr() as usize - text.as_ptr() as usize;
    if text[..byte].ends_with('\r') && text[byte..].starts_with('\n') {
        return Err("invalid_cursor".into());
    }
    Ok(byte)
}

/// The default exposes only the insertion marker, even at the end of the chapter.
/// Following text needs a second explicit choice, independent of scene vs nearby.
pub(super) fn cursor_context(
    text: &str,
    cursor: &Value,
    window: usize,
    mode: SelectionMode,
    include_following: bool,
) -> Result<SelectionPreview, String> {
    let range: SelectionTextRange =
        serde_json::from_value(cursor.clone()).map_err(|_| "invalid_cursor")?;
    let at = cursor_byte(text, &range)?;
    let bounds = match mode {
        SelectionMode::Selection => Some(at..at),
        SelectionMode::Nearby => Some(0..text.len()),
        SelectionMode::Scene if text.trim().is_empty() => Some(at..at),
        SelectionMode::Scene => ranges(text).into_iter().find(|r| at >= r.start && at <= r.end),
    };
    let needs_choice = bounds.is_none();
    let bounds = bounds.unwrap_or(at..at);
    let radius = (window / 16).min(2048);
    let mut left = at.saturating_sub(radius).max(bounds.start);
    let mut right = if include_following { at.saturating_add(radius).min(bounds.end) } else { at };
    while !text.is_char_boundary(left) {
        left += 1;
    }
    while !text.is_char_boundary(right) {
        right -= 1;
    }
    if text[..left].ends_with('\r') && text[left..].starts_with('\n') {
        left += 1;
    }
    if text[..right].ends_with('\r') && text[right..].starts_with('\n') {
        right -= 1;
    }
    Ok(SelectionPreview {
        raw_range: left..right,
        selected: String::new(),
        excerpt: format!("{}[cursor]{}", &text[left..at], &text[at..right]),
        before_bytes: at - left,
        after_bytes: right - at,
        needs_choice,
    })
}

const UNKNOWN: &str = "Missing or uncertain scene details";

/// Exact events supply their author's position unless the scene explicitly overrides it.
/// A signed offset moves by whole years. No scene index, chapter order or event title is time.
fn plan_time(plan: &Value, workspace: &ProjectWorkspace) -> Option<(i32, Option<i32>)> {
    let integer = |value: &Value| i32::try_from(value.as_i64()?).ok();
    let order = if plan["time_order"].is_null() {
        None
    } else {
        Some(integer(&plan["time_order"]).filter(|n| *n >= 0)?)
    };
    if plan["event"].is_null() {
        return Some((integer(&plan["year"])?, order));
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
        || event.time_order.is_some_and(|n| n < 0)
    {
        return None;
    }
    let offset = if plan["offset"].is_null() { 0 } else { integer(&plan["offset"])? };
    Some((event.year?.checked_add(offset)?, order.or(event.time_order)))
}

/// Apply the same time and viewpoint requirements to whole chapters and clipped passages.
fn check_plan(
    plan: &Value,
    workspace: &ProjectWorkspace,
    policy: &ScenePolicy,
) -> Result<(), &'static str> {
    let (year, order) = plan_time(plan, workspace).ok_or(UNKNOWN)?;
    if policy.compare_time(year, order).ok_or(UNKNOWN)?.is_gt() {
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
    Ok(())
}

/// Full-source disclosure still requires every scene and the complete chapter prefix.
pub(crate) fn verified_chapter(
    root: &Path,
    workspace: &ProjectWorkspace,
    doc: &ManuscriptDocument,
    text: &str,
    policy: &ScenePolicy,
) -> Result<String, &'static str> {
    inspect_chapter(root, workspace, doc, text, policy, false).map(|(binding, _)| binding)
}

/// Only a caller that will clip evidence to the returned byte ranges may use this path.
/// The binding was captured alongside the dates and must accompany any later approval.
pub(crate) fn eligible_scenes(
    root: &Path,
    workspace: &ProjectWorkspace,
    doc: &ManuscriptDocument,
    text: &str,
    policy: &ScenePolicy,
) -> Result<(String, Vec<std::ops::Range<usize>>), &'static str> {
    inspect_chapter(root, workspace, doc, text, policy, true)
}

/// Verify one immutable chapter/structure pair. Missing and undated plans have no ranges.
/// Reject duplicate ownership rather than relying on plan iteration order.
fn inspect_chapter(
    root: &Path,
    workspace: &ProjectWorkspace,
    doc: &ManuscriptDocument,
    text: &str,
    policy: &ScenePolicy,
    partial: bool,
) -> Result<(String, Vec<std::ops::Range<usize>>), &'static str> {
    policy.cutoff.filter(|_| policy.mode == "scene").ok_or(UNKNOWN)?;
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
    if spans.is_empty()
        || (!partial && (plans.len() != spans.len() || !text[..spans[0].start].trim().is_empty()))
    {
        return Err(UNKNOWN);
    }
    let mut eligible = vec![None; spans.len()];
    for plan in plans {
        let index = plan["index"].as_u64().and_then(|n| usize::try_from(n).ok()).ok_or(UNKNOWN)?;
        let slot = eligible.get_mut(index).ok_or(UNKNOWN)?;
        if slot.is_some() {
            return Err(UNKNOWN);
        }
        let decision = check_plan(plan, workspace, policy);
        if !partial {
            decision?;
        }
        *slot = Some(decision.is_ok());
    }
    let accepted = spans
        .into_iter()
        .zip(eligible)
        .filter_map(|(span, admitted)| (admitted == Some(true)).then_some(span))
        .collect::<Vec<_>>();
    if accepted.is_empty() {
        return Err(UNKNOWN);
    }
    let binding =
        scenes::structure_context_from_raw(&chapter.raw, doc, workspace).map_err(|_| UNKNOWN)?;
    Ok((binding, accepted))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::story_memory::source_version;
    use crate::services::{
        project_store::project_lifecycle::{create_project, read_workspace},
        world_store::{
            create_world_categories::create_world_category,
            create_world_entries::create_world_entry,
        },
    };
    use serde_json::json;
    use std::fs;

    /// Author order may differ from manuscript order. Return original UTF-8 byte ranges
    /// for the eligible flashback and tied scenes while excluding unknown and late prose.
    #[test]
    fn ordered_scene_ranges_recheck_event_positions_without_using_chapter_order(
    ) -> Result<(), String> {
        let temp = tempfile::tempdir().unwrap();
        let project = create_project(temp.path(), "Scene dates")?;
        let root = Path::new(&project.path);
        let category = create_world_category(
            serde_json::from_value(json!({
                "project_path":root,"name":"Person","icon_key":"user","accent_color":"#119955"
            }))
            .unwrap(),
        )?
        .category;
        let pov = create_world_entry(serde_json::from_value(json!({
            "project_path":root,"category_id":category.id,"name":"Mara","status":"canon","summary":""
        })).unwrap())?.entry.id;
        let mut ws = read_workspace(root)?;
        let doc = ws.documents[0].clone();
        let text = "Later 🌊\r\n***\r\nFlashback\r\n***\r\nTied\r\n***\r\nUnknown order\r\n***\r\nExplicit\r\n***\r\nNo POV";
        let plans = [
            json!({"year":5,"time_order":3,"pov":pov}),
            json!({"year":4,"pov":pov}),
            json!({"event":"bell","pov":pov}),
            json!({"year":5,"pov":pov}),
            json!({"event":"bell","offset":0,"time_order":0,"pov":pov}),
            json!({"year":5,"time_order":1}),
        ];
        let spans = ranges(text);
        assert_eq!(spans.len(), plans.len());
        let records = spans.iter().zip(plans).enumerate().map(|(index,(span,plan))| {
            json!({"id":format!("s{index}"),"index":index,"digest":source_version(&text[span.clone()]),
                   "prefix":"","suffix":"","plan":plan})
        }).collect::<Vec<_>>();
        let meta = root.join(&doc.metadata_path);
        let mut raw: Value = serde_json::from_slice(&fs::read(&meta).unwrap()).unwrap();
        raw["scene_structure"] =
            json!({"schema":1,"source":source_version(text),"records":records});
        fs::write(meta, raw.to_string()).unwrap();
        fs::write(root.join(&doc.content_path), text).unwrap();
        ws.timeline_events = vec![serde_json::from_value(json!({
            "project_id":ws.project_id,"id":"bell","date_mode":"exact","year":5,"time_order":2
        }))
        .unwrap()];
        let policy = ScenePolicy {
            mode: "scene".into(),
            cutoff: Some(5),
            cutoff_order: Some(2),
            viewpoint_id: Some(pov),
        };
        let get = |ws: &ProjectWorkspace| eligible_scenes(root, ws, &doc, text, &policy).unwrap();
        let (before, allowed) = get(&ws);
        assert_eq!(allowed, [spans[1].clone(), spans[2].clone(), spans[4].clone()]);
        assert!(verified_chapter(root, &ws, &doc, text, &policy).is_err());
        assert!(eligible_scenes(root, &ws, &doc, "Different draft", &policy).is_err());
        ws.timeline_events[0].time_order = Some(3);
        let (after, allowed) = get(&ws);
        assert_ne!(before, after);
        assert_eq!(allowed, [spans[1].clone(), spans[4].clone()]);
        ws.timeline_events[0].relative_to_event_id = Some("unexpected".into());
        assert_eq!(get(&ws).1, [spans[1].clone()]);
        ws.timeline_events[0].relative_to_event_id = None;
        let whole_year = ScenePolicy { cutoff_order: None, viewpoint_id: None, ..policy };
        assert!(verified_chapter(root, &ws, &doc, text, &whole_year).is_ok());
        Ok(())
    }
}
