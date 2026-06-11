// Exercises Unsaved Change Indicators service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::document_store_unsaved_change_indicators::UnsavedChangeIndicatorRequest;
use storytelling_ai_canvas_lib::services::document_store::unsaved_change_indicators::unsaved_change_indicator_status;

/// Checks that unsaved change indicator distinguishes clean dirty and saving.
#[test]
fn unsaved_change_indicator_distinguishes_clean_dirty_and_saving() {
    let clean = unsaved_change_indicator_status(UnsavedChangeIndicatorRequest {
        document_id: Some("chapter-1".to_string()),
        title: "Chapter 1".to_string(),
        dirty: false,
        saving: false,
        word_count: 12,
    })
    .expect("clean");
    let dirty = unsaved_change_indicator_status(UnsavedChangeIndicatorRequest {
        document_id: Some("chapter-1".to_string()),
        title: "Chapter 1".to_string(),
        dirty: true,
        saving: false,
        word_count: 12,
    })
    .expect("dirty");
    let saving = unsaved_change_indicator_status(UnsavedChangeIndicatorRequest {
        document_id: Some("chapter-1".to_string()),
        title: "Chapter 1".to_string(),
        dirty: true,
        saving: true,
        word_count: 12,
    })
    .expect("saving");

    assert_eq!(clean.status, "clean");
    assert_eq!(clean.label, "Saved");
    assert_eq!(dirty.status, "dirty");
    assert!(dirty.can_save);
    assert_eq!(saving.status, "saving");
    assert!(!saving.can_save);
}

/// Checks that unsaved change indicator handles missing document.
#[test]
fn unsaved_change_indicator_handles_missing_document() {
    let response = unsaved_change_indicator_status(UnsavedChangeIndicatorRequest {
        document_id: None,
        title: String::new(),
        dirty: true,
        saving: false,
        word_count: 0,
    })
    .expect("missing document");

    assert_eq!(response.status, "clean");
    assert_eq!(response.label, "No document open");
    assert!(!response.can_save);
}
