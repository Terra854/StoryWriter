// Exposes World store timeline events operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::world_store_timeline_events::{
    CreateTimelineEventRequest, DeleteTimelineEventRequest, PreviewTimelineEventRemovalRequest,
    TimelineEventsRequest, TimelineEventsResponse, TimelineRemovalImpact,
    UpdateTimelineEventRequest,
};

/// Handles the list timeline events Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub async fn list_timeline_events(
    request: TimelineEventsRequest,
) -> Result<TimelineEventsResponse, String> {
    super::project::project_io(move || {
        crate::services::world_store::timeline_events::list_timeline_events(request)
    })
    .await
}

/// Handles the create timeline event Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub async fn create_timeline_event(
    request: CreateTimelineEventRequest,
) -> Result<TimelineEventsResponse, String> {
    super::project::project_io(move || {
        crate::services::world_store::timeline_events::create_timeline_event(request)
    })
    .await
}

/// Handles the update timeline event Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub async fn update_timeline_event(
    request: UpdateTimelineEventRequest,
) -> Result<TimelineEventsResponse, String> {
    super::project::project_io(move || {
        crate::services::world_store::timeline_events::update_timeline_event(request)
    })
    .await
}

/// Handles the delete timeline event Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub async fn delete_timeline_event(
    request: DeleteTimelineEventRequest,
) -> Result<TimelineEventsResponse, String> {
    super::project::project_io(move || {
        crate::services::world_store::timeline_events::delete_timeline_event(request)
    })
    .await
}

/// Compute removal impact off the UI thread, without changing any timeline or scene.
#[tauri::command]
pub async fn preview_timeline_event_removal(
    request: PreviewTimelineEventRemovalRequest,
) -> Result<TimelineRemovalImpact, String> {
    super::project::project_io(move || {
        crate::services::world_store::timeline_events::preview_timeline_event_removal(request)
    })
    .await
}
