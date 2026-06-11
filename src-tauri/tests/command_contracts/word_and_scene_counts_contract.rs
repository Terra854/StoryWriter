// Locks the Tauri command contract for Word And Scene Counts and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::document_store_word_and_scene_counts::word_and_scene_counts;
use storytelling_ai_canvas_lib::models::document_store_word_and_scene_counts::WordAndSceneCountsRequest;

/// Checks that word and scene counts command returns status bar metrics.
#[test]
fn word_and_scene_counts_command_returns_status_bar_metrics() {
    let response = word_and_scene_counts(WordAndSceneCountsRequest {
        content: "# One\nA clean line.".to_string(),
        cursor_offset: Some("# One\nA clean".chars().count()),
    })
    .expect("metrics");

    assert_eq!(response.word_count, 4);
    assert_eq!(response.scene_count, 1);
    assert_eq!(response.line, 2);
    assert_eq!(response.column, 8);
}
