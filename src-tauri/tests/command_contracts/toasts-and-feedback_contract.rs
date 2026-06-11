// Locks the Tauri command contract for Toasts And Feedback and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::app_shell_feedback::feedback_event_status;
use storytelling_ai_canvas_lib::models::app_shell_feedback::FeedbackEventRequest;

/// Checks that feedback command normalizes event for display.
#[test]
fn feedback_command_normalizes_event_for_display() {
    let response = feedback_event_status(FeedbackEventRequest {
        message: "  Saved\nChapter 1 ".to_string(),
        tone: Some("success".to_string()),
        icon: None,
        recovery: vec![],
        ttl_ms: None,
    })
    .expect("feedback event");

    assert_eq!(response.aria_live, "polite");
    assert_eq!(response.toast.message, "Saved Chapter 1");
    assert_eq!(response.toast.tone, "success");
    assert_eq!(response.toast.icon.as_deref(), Some("check"));
    assert_eq!(response.toast.ttl_ms, 2400);
}
