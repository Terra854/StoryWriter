// Implements AI harness behavior for Document sections. Model output is parsed, repaired,
// traced, or staged so author content is never silently overwritten.
use crate::services::ai_harness::text_edit::slice_by_char_range;

/// Defines the TARGET SECTION CHARS constant used by Document sections.
const TARGET_SECTION_CHARS: usize = 4_000;

/// Carries Document Section data across the Document sections backend boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentSection {
    pub id: String,
    pub title: String,
    pub range_start: usize,
    pub range_end: usize,
    pub text: String,
}

/// Implements the detect document sections operation for Document sections.
pub fn detect_document_sections(content: &str) -> Vec<DocumentSection> {
    let mut starts = markdown_heading_starts(content);
    if starts.len() < 2 {
        starts = scene_marker_starts(content);
    }
    if starts.len() < 2 {
        starts = paragraph_window_starts(content);
    }
    sections_from_starts(content, starts)
}

/// Implements the markdown heading starts operation for Document sections.
fn markdown_heading_starts(content: &str) -> Vec<(usize, String)> {
    content
        .split_inclusive('\n')
        .scan(0usize, |byte_start, line| {
            let current = *byte_start;
            *byte_start += line.len();
            Some((current, line))
        })
        .filter_map(|(byte_start, line)| {
            let trimmed = line.trim_start();
            let hashes = trimmed.chars().take_while(|ch| *ch == '#').count();
            if (1..=3).contains(&hashes) && trimmed.chars().nth(hashes) == Some(' ') {
                let title = trimmed[hashes + 1..].trim().to_string();
                return Some((content[..byte_start].chars().count(), title));
            }
            None
        })
        .collect()
}

/// Implements the scene marker starts operation for Document sections.
fn scene_marker_starts(content: &str) -> Vec<(usize, String)> {
    content
        .split_inclusive('\n')
        .scan(0usize, |byte_start, line| {
            let current = *byte_start;
            *byte_start += line.len();
            Some((current, line))
        })
        .filter_map(|(byte_start, line)| {
            let trimmed = line.trim();
            if looks_like_scene_marker(trimmed) {
                return Some((content[..byte_start].chars().count(), trimmed.to_string()));
            }
            None
        })
        .collect()
}

/// Implements the looks like scene marker operation for Document sections.
fn looks_like_scene_marker(line: &str) -> bool {
    let lower = line.to_lowercase();
    lower.starts_with("scene ") || lower.starts_with("chapter ") || lower == "***"
}

/// Implements the paragraph window starts operation for Document sections.
fn paragraph_window_starts(content: &str) -> Vec<(usize, String)> {
    let total_chars = content.chars().count();
    if total_chars <= TARGET_SECTION_CHARS {
        return vec![(0, "Document".to_string())];
    }

    let mut starts = vec![(0, "Section 1".to_string())];
    let mut next_cut = TARGET_SECTION_CHARS;
    let mut section_index = 2;
    for (byte_index, _) in content.match_indices("\n\n") {
        let char_index = content[..byte_index].chars().count();
        if char_index >= next_cut {
            starts.push((char_index + 2, format!("Section {section_index}")));
            section_index += 1;
            next_cut = char_index + TARGET_SECTION_CHARS;
        }
    }
    starts
}

/// Implements the sections from starts operation for Document sections.
fn sections_from_starts(content: &str, mut starts: Vec<(usize, String)>) -> Vec<DocumentSection> {
    let total_chars = content.chars().count();
    if starts.is_empty() {
        starts.push((0, "Document".to_string()));
    }
    if starts.first().is_some_and(|(start, _)| *start > 0) {
        starts.insert(0, (0, "Opening".to_string()));
    }
    starts.sort_by_key(|(start, _)| *start);
    starts.dedup_by_key(|(start, _)| *start);
    merge_leading_title_with_first_body_section(content, &mut starts);

    starts
        .iter()
        .enumerate()
        .filter_map(|(index, (start, title))| {
            let end = starts.get(index + 1).map(|(next, _)| *next).unwrap_or(total_chars);
            if *start >= end {
                return None;
            }
            let text = slice_by_char_range(content, *start, end)?;
            Some(DocumentSection {
                id: format!("section-{}", index + 1),
                title: if title.trim().is_empty() {
                    format!("Section {}", index + 1)
                } else {
                    title.trim().to_string()
                },
                range_start: *start,
                range_end: end,
                text,
            })
        })
        .collect()
}

/// Implements the merge leading title with first body section operation for Document sections.
fn merge_leading_title_with_first_body_section(content: &str, starts: &mut Vec<(usize, String)>) {
    if starts.len() < 2 || starts.first().map(|(start, _)| *start != 0).unwrap_or(true) {
        return;
    }
    let Some((second_start, _)) = starts.get(1) else {
        return;
    };
    let Some(prefix) = slice_by_char_range(content, 0, *second_start) else {
        return;
    };
    if prefix.lines().all(|line| {
        let trimmed = line.trim();
        trimmed.is_empty() || markdown_heading_title(trimmed).is_some()
    }) {
        starts.remove(1);
    }
}

/// Implements the markdown heading title operation for Document sections.
fn markdown_heading_title(line: &str) -> Option<String> {
    let hashes = line.chars().take_while(|ch| *ch == '#').count();
    if (1..=3).contains(&hashes) && line.chars().nth(hashes) == Some(' ') {
        return Some(line[hashes + 1..].trim().to_string());
    }
    None
}
