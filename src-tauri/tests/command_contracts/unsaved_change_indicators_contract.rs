// Locks the Tauri command contract for Unsaved Change Indicators and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::document_store_unsaved_change_indicators::unsaved_change_indicator_status;
use storytelling_ai_canvas_lib::models::document_store_unsaved_change_indicators::UnsavedChangeIndicatorRequest;

/// Checks that unsaved change indicator command reports dirty document state.
#[test]
fn unsaved_change_indicator_command_reports_dirty_document_state() {
    let response = unsaved_change_indicator_status(UnsavedChangeIndicatorRequest {
        document_id: Some("chapter-1".to_string()),
        title: "Chapter 1".to_string(),
        dirty: true,
        saving: false,
        word_count: 128,
    })
    .expect("indicator");

    assert_eq!(response.status, "dirty");
    assert_eq!(response.label, "Unsaved changes");
    assert_eq!(response.tab_badge.as_deref(), Some("Modified"));
    assert!(response.can_save);
    assert_eq!(response.aria_label, "Chapter 1 has unsaved changes.");
}
