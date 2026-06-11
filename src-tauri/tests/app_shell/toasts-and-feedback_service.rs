// Exercises Toasts And Feedback service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::app_shell_feedback::FeedbackEventRequest;
use storytelling_ai_canvas_lib::services::app_shell::feedback::feedback_event_status;

/// Checks that feedback service keeps error feedback assertive and readable.
#[test]
fn feedback_service_keeps_error_feedback_assertive_and_readable() {
    let response = feedback_event_status(FeedbackEventRequest {
        message: " Could not save. ".to_string(),
        tone: Some("error".to_string()),
        icon: None,
        recovery: vec![" Check project folder. ".to_string()],
        ttl_ms: None,
    });

    assert_eq!(response.aria_live, "assertive");
    assert_eq!(response.toast.message, "Could not save.");
    assert_eq!(response.toast.tone, "error");
    assert_eq!(response.toast.icon.as_deref(), Some("x"));
    assert!(response.toast.ttl_ms >= 6000);
    assert_eq!(response.toast.recovery, vec!["Check project folder."]);
}

/// Checks that feedback service falls back for empty or unknown events.
#[test]
fn feedback_service_falls_back_for_empty_or_unknown_events() {
    let response = feedback_event_status(FeedbackEventRequest {
        message: " ".to_string(),
        tone: Some("unknown".to_string()),
        icon: None,
        recovery: vec![],
        ttl_ms: Some(500),
    });

    assert_eq!(response.toast.tone, "info");
    assert_eq!(response.toast.message, "Action unavailable.");
    assert_eq!(response.toast.ttl_ms, 500);
}
