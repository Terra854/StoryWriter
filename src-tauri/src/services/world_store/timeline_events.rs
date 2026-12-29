// Implements worldbuilding persistence and projections for Timeline events. World documents
// remain editable project files while derived views are rebuilt from them.
use crate::services::project_store::atomic_write::read_optional;
use crate::services::timeline::validate_chronology;
use std::path::{Path, PathBuf};

use time::OffsetDateTime;

use crate::models::timeline::TimelineEvent;
use crate::models::world_store_timeline_events::{
    CreateTimelineEventRequest, DeleteTimelineEventRequest, TimelineEventsRequest,
    TimelineEventsResponse, UpdateTimelineEventRequest,
};
use crate::services::project_store::atomic_write::write_atomic;
use crate::services::project_store::manifest_repository::read_manifest;
use crate::services::project_store::project_lifecycle::read_workspace;

/// Implements the list timeline events operation for Timeline events.
pub fn list_timeline_events(
    request: TimelineEventsRequest,
) -> Result<TimelineEventsResponse, String> {
    let root = Path::new(&request.project_path);
    let events = read_timeline_events(root)?;
    let workspace = read_workspace(root)?;
    Ok(TimelineEventsResponse {
        diagnostics: validate_chronology(&events).err().into_iter().collect(),
        events,
        workspace,
    })
}

/// Implements the create timeline event operation for Timeline events.
pub fn create_timeline_event(
    request: CreateTimelineEventRequest,
) -> Result<TimelineEventsResponse, String> {
    let root = Path::new(&request.project_path);
    let manifest = read_manifest(root)?;
    let _lock = crate::services::project_store::atomic_write::SaveTransaction::begin(root)?;
    let mut events = read_timeline_events(root)?;
    let title = request.title.trim();
    if title.is_empty() {
        return Err("Timeline event title is required.".to_string());
    }

    let date_mode = normalized_date_mode(&request.date_mode);
    validate_event_date(&date_mode, request.year, request.relative_to_event_id.as_deref())?;
    let now = now_rfc3339();
    let event = TimelineEvent {
        id: unique_event_id(&events, title),
        project_id: manifest.id,
        title: title.to_string(),
        description: request.description.trim().to_string(),
        date_mode,
        year: request.year,
        time_order: request.time_order,
        relative_to_event_id: request
            .relative_to_event_id
            .and_then(|value| non_empty(value.trim())),
        tags: normalize_tags(request.tags),
        created_at: now.clone(),
        updated_at: now,
    };
    events.push(event);
    write_timeline_events(root, &events)?;
    let workspace = read_workspace(root)?;
    Ok(TimelineEventsResponse { diagnostics: vec![], events: sort_events(events), workspace })
}

/// Implements the update timeline event operation for Timeline events.
pub fn update_timeline_event(
    request: UpdateTimelineEventRequest,
) -> Result<TimelineEventsResponse, String> {
    let root = Path::new(&request.project_path);
    let _lock = crate::services::project_store::atomic_write::SaveTransaction::begin(root)?;
    let mut events = read_timeline_events(root)?;
    let index = events
        .iter()
        .position(|event| event.id == request.event.id)
        .ok_or_else(|| "Timeline event was not found.".to_string())?;
    let mut event = request.event;
    if event.project_id != events[index].project_id {
        return Err("Timeline event belongs to a different project.".into());
    }
    event.title = event.title.trim().to_string();
    if event.title.is_empty() {
        return Err("Timeline event title is required.".to_string());
    }
    event.description = event.description.trim().to_string();
    event.date_mode = normalized_date_mode(&event.date_mode);
    validate_event_date(&event.date_mode, event.year, event.relative_to_event_id.as_deref())?;
    event.tags = normalize_tags(event.tags);
    event.updated_at = now_rfc3339();
    if event.created_at.trim().is_empty() {
        event.created_at = event.updated_at.clone();
    }
    events[index] = event;
    write_timeline_events(root, &events)?;
    let workspace = read_workspace(root)?;
    Ok(TimelineEventsResponse { diagnostics: vec![], events: sort_events(events), workspace })
}

/// Implements the delete timeline event operation for Timeline events.
pub fn delete_timeline_event(
    request: DeleteTimelineEventRequest,
) -> Result<TimelineEventsResponse, String> {
    let root = Path::new(&request.project_path);
    let _lock = crate::services::project_store::atomic_write::SaveTransaction::begin(root)?;
    let mut events = read_timeline_events(root)?;
    if events.iter().filter(|event| event.id == request.event_id).count() > 1 {
        return Err("Cannot delete an ambiguous timeline event identity.".into());
    }
    let before = events.len();
    events.retain(|event| event.id != request.event_id);
    if events.len() == before {
        return Err("Timeline event was not found.".to_string());
    }
    write_timeline_events(root, &events)?;
    let workspace = read_workspace(root)?;
    Ok(TimelineEventsResponse { diagnostics: vec![], events: sort_events(events), workspace })
}

/// Implements the read timeline events operation for Timeline events.
pub fn read_timeline_events(root: impl AsRef<Path>) -> Result<Vec<TimelineEvent>, String> {
    let root = root.as_ref();
    let path = timeline_events_path(root);
    let Some(content) = read_optional(&path)? else { return Ok(vec![]) };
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

/// Implements the write timeline events operation for Timeline events.
fn write_timeline_events(root: impl AsRef<Path>, events: &[TimelineEvent]) -> Result<(), String> {
    validate_chronology(events)?;
    // Merge known fields into their original objects so extensions from older projects survive.
    let path = timeline_events_path(root.as_ref());
    let mut originals = std::collections::HashMap::new();
    let raw = read_optional(&path)?.unwrap_or_default();
    for line in raw.lines().filter(|line| !line.trim().is_empty()) {
        let row = serde_json::from_str::<serde_json::Value>(line)
            .map_err(|_| "Cannot preserve the original timeline.")?;
        if let Some(id) = row.get("id").and_then(|v| v.as_str()) {
            originals.insert(id.to_owned(), row);
        }
    }
    let mut content = String::new();
    for event in sort_events(events.to_vec()) {
        let mut row = originals.remove(&event.id).unwrap_or_else(|| serde_json::json!({}));
        // Clearing a previously authored position must remove the retained raw field.
        if let Some(object) = row.as_object_mut() {
            object.remove("time_order");
        }
        let fields = serde_json::to_value(&event).map_err(|e| e.to_string())?;
        row.as_object_mut()
            .ok_or("Invalid timeline record.")?
            .extend(fields.as_object().ok_or("Invalid timeline fields.")?.clone());
        let line = serde_json::to_string(&row).map_err(|error| error.to_string())?;
        content.push_str(&line);
        content.push('\n');
    }
    write_atomic(timeline_events_path(root), content.as_bytes())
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

/// Implements the unique event id operation for Timeline events.
fn unique_event_id(events: &[TimelineEvent], title: &str) -> String {
    let base = slugify(title);
    let mut candidate = format!("event_{base}");
    let mut suffix = 2;
    while events.iter().any(|event| event.id == candidate) {
        candidate = format!("event_{base}_{suffix}");
        suffix += 1;
    }
    candidate
}

/// Implements the slugify operation for Timeline events.
fn slugify(value: &str) -> String {
    let mut output = String::new();
    let mut last_underscore = false;
    for ch in value.chars().flat_map(|ch| ch.to_lowercase()) {
        if ch.is_ascii_alphanumeric() {
            output.push(ch);
            last_underscore = false;
        } else if !last_underscore {
            output.push('_');
            last_underscore = true;
        }
    }
    let trimmed = output.trim_matches('_').to_string();
    if trimmed.is_empty() {
        "event".to_string()
    } else {
        trimmed
    }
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
