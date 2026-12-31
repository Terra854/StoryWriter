//! Review and publish timeline events under the same owner lock as their story and scene links.
use crate::models::project_workspace::ProjectWorkspace;
use crate::models::timeline::TimelineEvent;
use crate::models::world_store_timeline_events::{
    CreateTimelineEventRequest, DeleteTimelineEventRequest, PreviewTimelineEventRemovalRequest,
    TimelineEventsRequest, TimelineEventsResponse, TimelineRemovalImpact,
    UpdateTimelineEventRequest,
};
use crate::services::project_store::{
    atomic_write::{read_consistent_bound, read_optional, SaveTransaction},
    project_lifecycle::read_workspace,
};
use crate::services::timeline::validate_chronology;
use std::path::{Path, PathBuf};
use time::OffsetDateTime;
use uuid::Uuid;
mod impact;
#[cfg(test)]
mod tests;

const CONFLICT: &str =
    "save_conflict: The event or its references changed. Refresh the timeline and review again.";

/// Refresh only the project whose identity was captured when it was opened.
pub fn list_timeline_events(
    request: TimelineEventsRequest,
) -> Result<TimelineEventsResponse, String> {
    let root = Path::new(&request.project_path);
    read_consistent_bound(root, &request.project_id, Path::new(&request.resolved_root), || {
        let workspace = read_workspace(root)?;
        Ok(response(workspace))
    })
}

/// Never derive an ID from a title. The UUID contains hyphens that the old slug format
/// could not produce, and survives every later rename and date edit.
pub fn create_timeline_event(
    request: CreateTimelineEventRequest,
) -> Result<TimelineEventsResponse, String> {
    let title = request.title.trim();
    if title.is_empty() {
        return Err("Timeline event title is required.".into());
    }
    let date_mode = normalized_date_mode(&request.date_mode);
    validate_event_date(&date_mode, request.year, request.relative_to_event_id.as_deref())?;
    let now = now_rfc3339();
    let event = TimelineEvent {
        id: format!("event_{}", Uuid::new_v4()),
        project_id: request.owner.project_id.clone(),
        title: title.to_owned(),
        description: request.description.trim().to_owned(),
        date_mode,
        year: request.year,
        time_order: request.time_order,
        relative_to_event_id: request.relative_to_event_id.as_deref().and_then(non_empty),
        tags: normalize_tags(request.tags),
        created_at: now.clone(),
        updated_at: now,
    };
    mutate(&request.owner, |_, workspace| {
        impact::guard_title(workspace, &event.title)?;
        workspace.timeline_events.push(event);
        Ok(())
    })
}

/// A draft never supplies its own base version. Compare the independent reviewed record
/// under the lock, including every field in case an external editor kept the timestamp.
pub fn update_timeline_event(
    request: UpdateTimelineEventRequest,
) -> Result<TimelineEventsResponse, String> {
    mutate(&request.owner, |_, workspace| {
        let index = reviewed_index(workspace, &request.reviewed_event)?;
        let original = &workspace.timeline_events[index];
        let mut event = normalize_event(request.event);
        if event.id != original.id || event.project_id != original.project_id {
            return Err(CONFLICT.into());
        }
        if event.title.is_empty() {
            return Err("Timeline event title is required.".into());
        }
        if event.title != original.title {
            impact::guard_title(workspace, &original.title)?;
            impact::guard_title(workspace, &event.title)?;
        }
        validate_event_date(&event.date_mode, event.year, event.relative_to_event_id.as_deref())?;
        event.created_at = original.created_at.clone();
        event.updated_at = now_rfc3339();
        workspace.timeline_events[index] = event;
        Ok(())
    })
}

/// A preview has no authority to mutate. Every dependency is evaluated again on confirm.
pub fn preview_timeline_event_removal(
    request: PreviewTimelineEventRemovalRequest,
) -> Result<TimelineRemovalImpact, String> {
    let root = Path::new(&request.owner.project_path);
    read_consistent_bound(
        root,
        &request.owner.project_id,
        Path::new(&request.owner.resolved_root),
        || {
            let workspace = read_workspace(root)?;
            reviewed_index(&workspace, &request.reviewed_event)?;
            impact::inspect(root, &workspace, &request.reviewed_event)
        },
    )
}

/// Only remove the named row. Story and scene references retain the retired identity.
pub fn delete_timeline_event(
    request: DeleteTimelineEventRequest,
) -> Result<TimelineEventsResponse, String> {
    mutate(&request.review.owner, |root, workspace| {
        let event = &request.review.reviewed_event;
        let index = reviewed_index(workspace, event)?;
        let current = impact::inspect(root, workspace, event)?;
        if current.impact_version != request.impact_version {
            return Err(CONFLICT.into());
        }
        if !current.blockers.is_empty() {
            return Err(current.blockers.join(" "));
        }
        workspace.timeline_events.remove(index);
        Ok(())
    })
}

/// Never select the first of several duplicate or foreign records.
fn reviewed_index(workspace: &ProjectWorkspace, reviewed: &TimelineEvent) -> Result<usize, String> {
    let mut matches =
        workspace.timeline_events.iter().enumerate().filter(|(_, e)| e.id == reviewed.id);
    let (index, current) = matches.next().ok_or(CONFLICT)?;
    if matches.next().is_some()
        || reviewed.id.trim().is_empty()
        || current != reviewed
        || current.project_id != workspace.project_id
    {
        return Err(CONFLICT.into());
    }
    Ok(index)
}

/// Stage the same bytes checked during review so a racing external edit cannot be replaced.
/// The response carries the in-lock workspace with only its timeline projection changed.
fn mutate(
    owner: &TimelineEventsRequest,
    change: impl FnOnce(&Path, &mut ProjectWorkspace) -> Result<(), String>,
) -> Result<TimelineEventsResponse, String> {
    let root = Path::new(&owner.project_path);
    let mut tx =
        SaveTransaction::begin_review(root, &owner.project_id, Path::new(&owner.resolved_root))?;
    let path = timeline_events_path(root);
    let mut workspace = read_workspace(root)?;
    let raw = read_optional(&path)?;
    if workspace.timeline_events != parse_events(raw.as_deref().unwrap_or_default())?
        || workspace.project_id != owner.project_id
    {
        return Err(CONFLICT.into());
    }
    let before = workspace.timeline_events.clone();
    change(root, &mut workspace)?;
    workspace.timeline_events = sort_events(workspace.timeline_events);
    let content =
        render_timeline(raw.as_deref().unwrap_or_default(), &before, &workspace.timeline_events)?;
    tx.stage(&path, raw, content)?;
    tx.commit()?;
    Ok(response(workspace))
}

/// Keep legacy chronology problems visible when opening a project, without rewriting it.
fn response(workspace: ProjectWorkspace) -> TimelineEventsResponse {
    let events = workspace.timeline_events.clone();
    TimelineEventsResponse {
        diagnostics: validate_chronology(&events).err().into_iter().collect(),
        events,
        workspace,
    }
}

/// Load an optional timeline without creating it or following a redirected directory.
pub fn read_timeline_events(root: impl AsRef<Path>) -> Result<Vec<TimelineEvent>, String> {
    let root = root.as_ref();
    let path = timeline_events_path(root);
    if root.join("timeline").is_symlink() || path.is_symlink() {
        return Err("Unsafe timeline path.".into());
    }
    parse_events(read_optional(&path)?.as_deref().unwrap_or_default())
}

/// Preserve line numbers so an unreadable external record can be diagnosed.
fn parse_events(content: &str) -> Result<Vec<TimelineEvent>, String> {
    let mut events = Vec::new();
    for (line_index, line) in content.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let event: TimelineEvent = serde_json::from_str(trimmed).map_err(|error| {
            format!("Invalid timeline event at line {}: {error}", line_index + 1)
        })?;
        events.push(normalize_event(event));
    }
    Ok(sort_events(events))
}

/// Merge only edited fields into their original records so unknown metadata and unrelated
/// rows survive author edits, including the distinction between missing and zero order.
fn render_timeline(
    raw: &str,
    before: &[TimelineEvent],
    events: &[TimelineEvent],
) -> Result<String, String> {
    validate_chronology(events)?;
    let previous: std::collections::HashMap<_, _> =
        before.iter().map(|e| (e.id.as_str(), e)).collect();
    let mut originals = std::collections::HashMap::new();
    for line in raw.lines().filter(|line| !line.trim().is_empty()) {
        let row = serde_json::from_str::<serde_json::Value>(line)
            .map_err(|_| "Cannot preserve the original timeline.")?;
        if let Some(id) = row.get("id").and_then(|v| v.as_str()) {
            originals.insert(id.to_owned(), (line, row));
        }
    }
    let mut content = String::new();
    for event in events {
        if previous.get(event.id.as_str()).copied() == Some(event) {
            let (line, _) = originals.remove(&event.id).ok_or(CONFLICT)?;
            content.push_str(line);
            content.push('\n');
            continue;
        }
        let mut row = originals
            .remove(&event.id)
            .map(|(_, row)| row)
            .unwrap_or_else(|| serde_json::json!({}));
        // Clearing a previously authored position must remove the retained raw field.
        if let Some(object) = row.as_object_mut() {
            object.remove("time_order");
        }
        let fields = serde_json::to_value(event).map_err(|e| e.to_string())?;
        row.as_object_mut()
            .ok_or("Invalid timeline record.")?
            .extend(fields.as_object().ok_or("Invalid timeline fields.")?.clone());
        let line = serde_json::to_string(&row).map_err(|error| error.to_string())?;
        content.push_str(&line);
        content.push('\n');
    }
    Ok(content)
}

/// Implements the timeline events path operation for Timeline events.
fn timeline_events_path(root: impl AsRef<Path>) -> PathBuf {
    root.as_ref().join("timeline").join("events.jsonl")
}

/// Implements the normalize event operation for Timeline events.
fn normalize_event(mut event: TimelineEvent) -> TimelineEvent {
    event.title = event.title.trim().to_string();
    event.description = event.description.trim().to_string();
    event.date_mode = normalized_date_mode(&event.date_mode);
    event.tags = normalize_tags(event.tags);
    event
}

/// Implements the sort events operation for Timeline events.
fn sort_events(mut events: Vec<TimelineEvent>) -> Vec<TimelineEvent> {
    events.sort_by(|left, right| {
        left.year
            .unwrap_or(i32::MAX)
            .cmp(&right.year.unwrap_or(i32::MAX))
            .then_with(|| {
                (left.time_order.is_none(), left.time_order)
                    .cmp(&(right.time_order.is_none(), right.time_order))
            })
            .then_with(|| left.title.to_lowercase().cmp(&right.title.to_lowercase()))
    });
    events
}

/// Implements the normalized date mode operation for Timeline events.
fn normalized_date_mode(value: &str) -> String {
    match value.trim().to_lowercase().as_str() {
        "approximate" => "approximate".to_string(),
        "relative" => "relative".to_string(),
        "unknown" => "unknown".to_string(),
        other => other.to_string(),
    }
}

/// Implements the validate event date operation for Timeline events.
fn validate_event_date(
    date_mode: &str,
    year: Option<i32>,
    relative_to_event_id: Option<&str>,
) -> Result<(), String> {
    if date_mode == "exact" && year.is_none() {
        return Err("Exact timeline events require a year.".to_string());
    }
    if date_mode == "relative" && relative_to_event_id.and_then(non_empty).is_none() {
        return Err("Relative timeline events require a target event.".to_string());
    }
    Ok(())
}

/// Implements the normalize tags operation for Timeline events.
fn normalize_tags(tags: Vec<String>) -> Vec<String> {
    let mut normalized = Vec::new();
    for tag in tags {
        let tag = tag.trim();
        if !tag.is_empty() && !normalized.iter().any(|existing: &String| existing == tag) {
            normalized.push(tag.to_string());
        }
    }
    normalized
}

/// Implements the non empty operation for Timeline events.
fn non_empty(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// Implements the now rfc3339 operation for Timeline events.
fn now_rfc3339() -> String {
    OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_else(|_| "1970-01-01T00:00:00Z".to_string())
}
