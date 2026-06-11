// Locks the Tauri command contract for Close Project Safely and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::document_store_close_project_safely::close_project_safety_status;
use storytelling_ai_canvas_lib::models::document_store_close_project_safely::CloseProjectSafetyRequest;

/// Checks that close project safety command requires decision for dirty documents.
#[test]
fn close_project_safety_command_requires_decision_for_dirty_documents() {
    let response =
        close_project_safety_status(CloseProjectSafetyRequest { dirty_document_count: 2 })
            .expect("safety status");

    assert!(!response.can_close_immediately);
    assert!(response.requires_decision);
    assert_eq!(response.dirty_document_count, 2);
    assert!(response.available_actions.contains(&"save_and_close".to_string()));
    assert!(response.available_actions.contains(&"discard_and_close".to_string()));
}
