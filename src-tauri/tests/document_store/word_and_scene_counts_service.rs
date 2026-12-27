// Exercises Word And Scene Counts service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::document_store_word_and_scene_counts::WordAndSceneCountsRequest;
use storytelling_ai_canvas_lib::services::document_store::word_and_scene_counts::word_and_scene_counts;

/// Checks that word and scene counts reports content and cursor position.
#[test]
fn word_and_scene_counts_reports_content_and_cursor_position() {
    let response = word_and_scene_counts(WordAndSceneCountsRequest {
        content: "# Opening\nTwo words\n\n## Scene Two\nFour more words here".to_string(),
        cursor_offset: Some("# Opening\nTwo".chars().count()),
    })
    .expect("metrics");

    assert_eq!(response.word_count, 9);
    assert_eq!(response.scene_count, 1);
    assert_eq!(response.line, 2);
    assert_eq!(response.column, 4);
}
