// Exposes World store timeline events operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::world_store_timeline_events::{
    CreateTimelineEventRequest, DeleteTimelineEventRequest, TimelineEventsRequest,
    TimelineEventsResponse, UpdateTimelineEventRequest,
};

/// Handles the list timeline events Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn list_timeline_events(
    request: TimelineEventsRequest,
) -> Result<TimelineEventsResponse, String> {
    crate::services::world_store::timeline_events::list_timeline_events(request)
}

/// Handles the create timeline event Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn create_timeline_event(
    request: CreateTimelineEventRequest,
) -> Result<TimelineEventsResponse, String> {
    crate::services::world_store::timeline_events::create_timeline_event(request)
}

/// Handles the update timeline event Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn update_timeline_event(
    request: UpdateTimelineEventRequest,
) -> Result<TimelineEventsResponse, String> {
    crate::services::world_store::timeline_events::update_timeline_event(request)
}

/// Handles the delete timeline event Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn delete_timeline_event(
    request: DeleteTimelineEventRequest,
) -> Result<TimelineEventsResponse, String> {
    crate::services::world_store::timeline_events::delete_timeline_event(request)
}
