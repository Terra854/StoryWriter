// Locks the Tauri command contract for Outline Navigation and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::document_store_outline_navigation::outline_navigation;
use storytelling_ai_canvas_lib::models::document_store_outline_navigation::OutlineNavigationRequest;

/// Checks that outline navigation command returns jump targets for loaded content.
#[test]
fn outline_navigation_command_returns_jump_targets_for_loaded_content() {
    let response = outline_navigation(OutlineNavigationRequest {
        document_key: Some("story-main:chapter-1".to_string()),
        document_title: Some("Chapter 1".to_string()),
        content: "# Opening\n\nText\n\n---\n\n## Second Scene".to_string(),
        enabled: Some(true),
    })
    .expect("outline response");

    assert_eq!(response.document_title, "Chapter 1");
    assert_eq!(response.items.len(), 3);
    assert_eq!(response.items[0].title, "Opening");
    assert_eq!(response.items[1].kind, "scene");
    assert_eq!(response.items[2].line, 7);
}
