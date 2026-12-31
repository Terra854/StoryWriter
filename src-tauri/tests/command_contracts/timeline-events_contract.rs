// Locks the Tauri command contract for Timeline Events and protects the payload shape consumed
// by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::world_store_timeline_events::{
    create_timeline_event, delete_timeline_event, preview_timeline_event_removal,
    update_timeline_event,
};
use storytelling_ai_canvas_lib::models::world_store_timeline_events::{
    CreateTimelineEventRequest, DeleteTimelineEventRequest, PreviewTimelineEventRemovalRequest,
    TimelineEventsRequest, UpdateTimelineEventRequest,
};
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that timeline event commands create update and delete events.
#[test]
fn timeline_event_commands_create_update_and_delete_events() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Timeline Contract").expect("create");

    let owner =
        TimelineEventsRequest::from(&project_lifecycle::read_workspace(&project.path).unwrap());
    tauri::async_runtime::block_on(async {
        let created = create_timeline_event(CreateTimelineEventRequest {
            owner: owner.clone(),
            title: "Ringfall".to_string(),
            description: "The old ring broke.".to_string(),
            date_mode: "exact".to_string(),
            year: Some(1247),
            time_order: None,
            relative_to_event_id: None,
            tags: vec!["cataclysm".to_string()],
        })
        .await
        .expect("create event");
        assert_eq!(created.events.len(), 1);
        assert_eq!(created.workspace.timeline_events[0].title, "Ringfall");

        let mut event = created.events[0].clone();
        event.title = "Second Ringfall".to_string();
        event.year = Some(1250);
        let updated = update_timeline_event(UpdateTimelineEventRequest {
            owner: owner.clone(),
            reviewed_event: created.events[0].clone(),
            event,
        })
        .await
        .expect("update event");
        assert_eq!(updated.events[0].title, "Second Ringfall");
        assert_eq!(updated.events[0].year, Some(1250));

        let review =
            PreviewTimelineEventRemovalRequest { owner, reviewed_event: updated.events[0].clone() };
        let preview = preview_timeline_event_removal(review.clone()).await.expect("preview");
        let deleted = delete_timeline_event(DeleteTimelineEventRequest {
            review,
            impact_version: preview.impact_version,
        })
        .await
        .expect("delete event");
        assert!(deleted.events.is_empty());
    });
}
