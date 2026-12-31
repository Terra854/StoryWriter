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
    pub utf16_start: usize,
    pub utf16_end: usize,
    pub text: String,
}

/// Implements the detect document sections operation for Document sections.
pub fn detect_document_sections(content: &str) -> Vec<DocumentSection> {
    let mut headings = Vec::new();
    let mut labels = Vec::new();
    let mut consumed = 0;
    let mut chars = 0;
    // Keep headings and numbered labels as legacy model windows only. An actual scene
    // boundary always takes precedence, including a single toolbar break.
    let spans =
        crate::services::document_store::scene_boundaries::scan(content, |raw, _, _, separator| {
            if separator {
                return;
            }
            let line = raw.trim();
            let heading = markdown_heading_title(line);
            let label = line.get(..6).is_some_and(|s| s.eq_ignore_ascii_case("scene "))
                || line.get(..8).is_some_and(|s| s.eq_ignore_ascii_case("chapter "));
            if heading.is_none() && !label {
                return;
            }
            let byte = raw.as_ptr() as usize - content.as_ptr() as usize;
            chars += content[consumed..byte].chars().count();
            consumed = byte;
            if let Some(title) = heading {
                headings.push((chars, title));
            }
            if label {
                labels.push((chars, line.to_string()));
            }
        });
    let starts = if spans.len() > 1 {
        let mut offset = 0;
        let mut cursor = 0;
        spans
            .iter()
            .enumerate()
            .map(|(i, span)| {
                let start = if i == 0 { 0 } else { span.start };
                offset += content[cursor..start].chars().count();
                cursor = start;
                (offset, format!("Scene {}", i + 1))
            })
            .collect()
    } else if headings.len() >= 2 {
        headings
    } else if labels.len() >= 2 {
        labels
    } else {
        paragraph_window_starts(content)
    };
    sections_from_starts(content, starts)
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
    let mut cursor = 0;
    let mut char_index = 0;
    for (byte_index, _) in content.match_indices("\n\n") {
        char_index += content[cursor..byte_index].chars().count();
        cursor = byte_index;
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

    // Convert each character once. Rescanning every prefix would be quadratic for
    // long manuscripts with hundreds of headings.
    let mut source = content.chars();
    let mut utf16_cursor = 0;
    starts
        .iter()
        .enumerate()
        .filter_map(|(index, (start, title))| {
            let end = starts.get(index + 1).map(|(next, _)| *next).unwrap_or(total_chars);
            if *start >= end {
                return None;
            }
            let text = source.by_ref().take(end - *start).collect::<String>();
            let utf16_start = utf16_cursor;
            utf16_cursor += text.encode_utf16().count();
            Some(DocumentSection {
                utf16_start,
                utf16_end: utf16_cursor,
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

/// Partition a document using natural boundaries first. Split oversized scenes
/// by UTF-8 byte cost while retaining the exact original text and separators.
pub fn bounded_sections(content: &str, max_bytes: usize) -> Result<Vec<DocumentSection>, String> {
    let mut result = Vec::new();
    let mut utf16_start = 0;
    for parent in detect_document_sections(content) {
        // A malformed heading may span the whole scene. Only repeat a bounded label
        // on each split target. Its original bytes still belong to the target text.
        let title_limit = max_bytes.min(96).min(parent.title.len());
        let title = &parent.title[..parent.title.floor_char_boundary(title_limit)];
        let mut remaining = parent.text.as_str();
        let mut start = parent.range_start;
        while !remaining.is_empty() {
            let mut end = remaining.len().min(max_bytes);
            while end > 0 && !remaining.is_char_boundary(end) {
                end -= 1;
            }
            // Two adjacent raw source units form a single editor line break. Keep them
            // together so a split proposal cannot target one half of a CRLF sequence.
            if remaining[..end].ends_with('\r') && remaining[end..].starts_with('\n') {
                end -= 1;
            }
            if end == 0 {
                return Err(
                    "budget_exceeded: one source character exceeds the available section window"
                        .into(),
                );
            }
            if end < remaining.len() {
                // Prefer complete scenes and paragraphs, then lines or words.
                let prefix = &remaining[..end];
                if let Some(cut) = ["\n***\n", "\n\n", "\n", " "].iter().find_map(|separator| {
                    prefix
                        .rfind(separator)
                        .map(|i| i + separator.len())
                        .filter(|i| *i >= end / 3 && *i > 0)
                }) {
                    end = cut;
                }
            }
            let text = &remaining[..end];
            let range_end = start + text.chars().count();
            let utf16_end = utf16_start + text.encode_utf16().count();
            result.push(DocumentSection {
                id: format!("section-{}", result.len() + 1),
                title: title.to_owned(),
                range_start: start,
                range_end,
                utf16_start,
                utf16_end,
                text: text.into(),
            });
            remaining = &remaining[end..];
            start = range_end;
            utf16_start = utf16_end;
        }
    }
    Ok(result)
}

/// Include at most the selected byte allowance from each immediate neighbor.
/// These strings never contribute to the editable target range or coverage.
pub fn read_only_overlap(
    sections: &[DocumentSection],
    index: usize,
    allowance: usize,
) -> (String, String) {
    let prior =
        index.checked_sub(1).and_then(|i| sections.get(i)).map(|s| s.text.as_str()).unwrap_or("");
    let next = sections.get(index.saturating_add(1)).map(|s| s.text.as_str()).unwrap_or("");
    let mut start = prior.len().saturating_sub(allowance.min(prior.len() / 3));
    while !prior.is_char_boundary(start) {
        start += 1
    }
    let mut end = (next.len() / 3).min(allowance);
    while !next.is_char_boundary(end) {
        end -= 1
    }
    (prior[start..].into(), next[..end].into())
}

/// Assembly is permitted only if every target appears once and in source order.
pub fn check_coverage<'a>(
    sections: &[DocumentSection],
    actual: impl IntoIterator<Item = &'a str>,
) -> Result<(), String> {
    let mut completed = actual.into_iter();
    for expected in sections {
        if completed.next() != Some(expected.id.as_str()) {
            return Err(format!(
                "incomplete_coverage: missing, duplicate or out-of-order target {}",
                expected.id
            ));
        }
    }
    if completed.next().is_some() {
        return Err("incomplete_coverage: unexpected target".into());
    }
    Ok(())
}
