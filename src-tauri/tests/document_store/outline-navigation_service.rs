// Exercises Outline Navigation service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::document_store_outline_navigation::OutlineNavigationRequest;
use storytelling_ai_canvas_lib::services::document_store::outline_navigation::{
    outline_navigation, parse_outline_items,
};

/// Checks that outline navigation parses headings scene breaks and plain scene markers.
#[test]
fn outline_navigation_parses_headings_scene_breaks_and_plain_scene_markers() {
    let items = parse_outline_items(
        "# **Opening**\n\n---\n\n```md\n# Hidden\n```\n\n## Scene Two\nScene 3: Aftermath",
    );

    let titles: Vec<_> = items.iter().map(|item| item.title.as_str()).collect();
    assert_eq!(titles, vec!["Opening", "Scene break 1", "Scene Two", "Scene 3 Aftermath"]);
    assert!(items.iter().all(|item| item.title != "Hidden"));
}

/// Checks that outline navigation can be disabled for non manuscript documents.
#[test]
fn outline_navigation_can_be_disabled_for_non_manuscript_documents() {
    let response = outline_navigation(OutlineNavigationRequest {
        document_key: Some("world-entry:yuzuki".to_string()),
        document_title: Some("Yuzuki".to_string()),
        content: "# Profile".to_string(),
        enabled: Some(false),
    })
    .expect("outline response");

    assert!(!response.enabled);
    assert!(response.items.is_empty());
}
