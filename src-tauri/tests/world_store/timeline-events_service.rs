// Exercises Timeline Events service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::world_store_timeline_events::CreateTimelineEventRequest;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::world_store::timeline_events::{
    create_timeline_event, read_timeline_events,
};

/// Checks that timeline event service sorts events and requires year for exact dates.
#[test]
fn timeline_event_service_sorts_events_and_requires_year_for_exact_dates() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Timeline Service").expect("create");

    let invalid = create_timeline_event(CreateTimelineEventRequest {
        owner: (&project_lifecycle::read_workspace(&project.path).unwrap()).into(),
        title: "Undated".to_string(),
        description: String::new(),
        date_mode: "exact".to_string(),
        year: None,
        time_order: None,
        relative_to_event_id: None,
        tags: vec![],
    });
    assert!(invalid.expect_err("must fail").contains("require a year"));

    create_timeline_event(CreateTimelineEventRequest {
        owner: (&project_lifecycle::read_workspace(&project.path).unwrap()).into(),
        title: "Later".to_string(),
        description: String::new(),
        date_mode: "exact".to_string(),
        year: Some(20),
        time_order: None,
        relative_to_event_id: None,
        tags: vec![],
    })
    .expect("later");
    create_timeline_event(CreateTimelineEventRequest {
        owner: (&project_lifecycle::read_workspace(&project.path).unwrap()).into(),
        title: "Earlier".to_string(),
        description: String::new(),
        date_mode: "exact".to_string(),
        year: Some(10),
        time_order: None,
        relative_to_event_id: None,
        tags: vec![],
    })
    .expect("earlier");

    let events = read_timeline_events(project.path).expect("read events");
    assert_eq!(
        events.iter().map(|event| event.title.as_str()).collect::<Vec<_>>(),
        vec!["Earlier", "Later",]
    );
}
