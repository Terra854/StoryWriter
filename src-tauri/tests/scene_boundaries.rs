//! Cross-language examples keep raw coordinates and saved chapter metrics consistent.
use storytelling_ai_canvas_lib::services::document_store::{
    outline_navigation::parse_outline_items,
    word_and_scene_counts::{scene_count, word_count},
};

/// Use the editor's actual corpus including long fences, emoji, front matter and CRLF.
#[test]
fn editor_and_saved_metrics_agree() {
    let examples: Vec<(String, usize, usize, Vec<usize>)> =
        serde_json::from_str(include_str!("../../tests/fixtures/scene-boundaries.json")).unwrap();
    for (text, scenes, words, breaks) in examples {
        assert_eq!((scene_count(&text), word_count(&text)), (scenes, words), "{text:?}");
        let items = parse_outline_items(&text);
        assert_eq!(
            items
                .iter()
                .filter(|i| i.title.starts_with("Scene break"))
                .map(|i| i.position)
                .collect::<Vec<_>>(),
            breaks,
            "{text:?}"
        );
        if text.contains("Fake") {
            assert!(items.is_empty());
        }
    }
}

/// The toolbar break must survive every budget split, with exact coverage and Unicode positions.
#[test]
fn explicit_scenes_have_lossless_model_windows() {
    use storytelling_ai_canvas_lib::services::ai_harness::document_sections::{
        bounded_sections, detect_document_sections,
    };
    let source = "# Title\r\n🌒 one\r\n\r\n---\r\n\r\nTwo\n## Note";
    let parts = detect_document_sections(source);
    assert_eq!(parts.len(), 2);
    assert_eq!(parts[1].text, "Two\n## Note");
    let small = bounded_sections(source, 9).unwrap();
    assert_eq!(small.iter().map(|w| w.text.as_str()).collect::<String>(), source);
    assert!(small.iter().all(|w| w.text.len() <= 9));
    assert!(small.windows(2).all(|p| p[0].utf16_end == p[1].utf16_start));
    assert_eq!(small.last().unwrap().utf16_end, source.encode_utf16().count());
    assert_eq!(detect_document_sections("~~~\n# Fake\n~~~\n```\n## Also fake\n```").len(), 1);
}
