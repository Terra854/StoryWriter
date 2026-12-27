// Implements manuscript and document-store behavior for Word and scene counts. Service
// functions own validation and workspace updates behind thin Tauri commands.
use crate::models::document_store_word_and_scene_counts::{
    WordAndSceneCountsRequest, WordAndSceneCountsResponse,
};

/// Implements the word and scene counts operation for Word and scene counts.
pub fn word_and_scene_counts(
    request: WordAndSceneCountsRequest,
) -> Result<WordAndSceneCountsResponse, String> {
    let cursor_offset = request.cursor_offset.unwrap_or_else(|| request.content.chars().count());
    let (line, column) = line_column_at(&request.content, cursor_offset);

    Ok(WordAndSceneCountsResponse {
        word_count: word_count(&request.content),
        scene_count: scene_count(&request.content),
        line,
        column,
    })
}

/// Implements the word count operation for Word and scene counts.
pub fn word_count(content: &str) -> usize {
    let mut count = 0;
    let mut in_word = false;
    let mut apostrophe = false;
    for ch in content.chars() {
        if ch.is_alphanumeric() {
            if !in_word {
                count += 1;
            }
            in_word = true;
            apostrophe = false;
        } else if matches!(ch, '\'' | '’') && in_word && !apostrophe {
            apostrophe = true;
        } else {
            in_word = false;
            apostrophe = false;
        }
    }
    count
}

/// Implements the scene count operation for Word and scene counts.
pub fn scene_count(content: &str) -> usize {
    super::scene_boundaries::ranges(content).len()
}

/// Implements the line column at operation for Word and scene counts.
pub fn line_column_at(content: &str, cursor_offset: usize) -> (usize, usize) {
    let mut line = 1;
    let mut column = 1;

    for (index, character) in content.chars().enumerate() {
        if index >= cursor_offset {
            break;
        }

        if character == '\n' {
            line += 1;
            column = 1;
        } else {
            column += 1;
        }
    }

    (line, column)
}
