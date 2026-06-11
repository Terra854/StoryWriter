// Exercises Close Project Safely service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::document_store_close_project_safely::CloseProjectSafetyRequest;
use storytelling_ai_canvas_lib::services::document_store::close_project_safely::close_project_safety_status;

/// Checks that close project safety allows clean project to close immediately.
#[test]
fn close_project_safety_allows_clean_project_to_close_immediately() {
    let response =
        close_project_safety_status(CloseProjectSafetyRequest { dirty_document_count: 0 })
            .expect("safety status");

    assert!(response.can_close_immediately);
    assert!(!response.requires_decision);
    assert_eq!(response.available_actions, vec!["close"]);
}

/// Checks that close project safety lists safe choices for dirty project.
#[test]
fn close_project_safety_lists_safe_choices_for_dirty_project() {
    let response =
        close_project_safety_status(CloseProjectSafetyRequest { dirty_document_count: 1 })
            .expect("safety status");

    assert!(!response.can_close_immediately);
    assert!(response.requires_decision);
    assert!(response.message.contains("1 unsaved document"));
    assert_eq!(response.available_actions.len(), 3);
}
