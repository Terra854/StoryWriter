// Implements AI harness behavior for Text edit. Model output is parsed, repaired, traced, or
// staged so author content is never silently overwritten.
/// Carries Resolved Text Edit data across the Text edit backend boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedTextEdit {
    pub range_start: usize,
    pub range_end: usize,
    pub original_text: String,
    pub replacement_text: String,
}

/// Implements the resolve text edit for content operation for Text edit.
pub fn resolve_text_edit_for_content(
    content: &str,
    original_text: Option<&str>,
    replacement_text: Option<&str>,
    range: Option<(usize, usize)>,
    edit_label: &str,
) -> Result<ResolvedTextEdit, String> {
    let replacement_text = replacement_text
        .ok_or_else(|| format!("{edit_label} did not include replacement text."))?;

    let (range_start, range_end, original_text) =
        resolve_text_edit_range(content, original_text, range, edit_label)?;

    if replacement_text.trim().is_empty() || replacement_text == original_text {
        return Err(format!("{edit_label} has an empty or unchanged replacement."));
    }
    Ok(ResolvedTextEdit {
        range_start,
        range_end,
        original_text,
        replacement_text: replacement_text.to_string(),
    })
}

/// Implements the resolve text edit range operation for Text edit.
fn resolve_text_edit_range(
    content: &str,
    original_text: Option<&str>,
    range: Option<(usize, usize)>,
    edit_label: &str,
) -> Result<(usize, usize, String), String> {
    if let Some((start, end)) = range {
        if start > end {
            return Err(format!("{edit_label} has a reversed range."));
        }
        let ranged_text = match slice_by_utf16_range(content, start, end) {
            Some(ranged_text) => ranged_text,
            None => {
                return Err(format!(
                    "{edit_label} target range is invalid or outside the active document."
                ))
            }
        };

        if let Some(expected) = original_text {
            if expected != ranged_text {
                return find_unique_text_range(content, expected, edit_label);
            }
        }

        return Ok((start, end, ranged_text.to_string()));
    }

    if let Some(original_text) = original_text {
        return find_unique_text_range(content, original_text, edit_label);
    }

    Err(format!("{edit_label} did not include a safe target range or exact original text."))
}

/// Convert browser half-open UTF-16 offsets without rounding across a surrogate pair.
pub fn slice_by_utf16_range(content: &str, start: usize, end: usize) -> Option<&str> {
    if start > end {
        return None;
    }
    let mut position = 0;
    let mut first = None;
    for (byte, ch) in content.char_indices().chain(std::iter::once((content.len(), '\0'))) {
        if position == start {
            first = Some(byte);
        }
        if position == end {
            return content.get((first?)..byte);
        }
        if position > end {
            return None;
        }
        position = position.checked_add(ch.len_utf16())?;
    }
    None
}

/// Section planning counts Rust characters and is separate from editor offsets.
pub fn slice_by_char_range(content: &str, start: usize, end: usize) -> Option<String> {
    if start > end || end > content.chars().count() {
        return None;
    }
    let start_byte = byte_index_for_char_offset(content, start)?;
    let end_byte = byte_index_for_char_offset(content, end)?;
    Some(content[start_byte..end_byte].to_string())
}

/// Implements the text edit ranges overlap operation for Text edit.
pub fn text_edit_ranges_overlap(
    left_start: usize,
    left_end: usize,
    right_start: usize,
    right_end: usize,
) -> bool {
    left_start < right_end && right_start < left_end
}

/// Implements the byte index for char offset operation for Text edit.
fn byte_index_for_char_offset(content: &str, offset: usize) -> Option<usize> {
    if offset == content.chars().count() {
        return Some(content.len());
    }
    content.char_indices().nth(offset).map(|(index, _)| index)
}

/// Resolve a unique edit or audit quote to browser offsets, rejecting overlapping matches.
pub(crate) fn find_unique_text_range(
    content: &str,
    original_text: &str,
    edit_label: &str,
) -> Result<(usize, usize, String), String> {
    if original_text.is_empty() {
        return Err(format!("{edit_label} original text was empty."));
    }

    let byte_start = content.find(original_text).ok_or_else(|| {
        format!("{edit_label} original text was not found in the active document.")
    })?;
    // Search one scalar past the start so overlapping matches such as 'aa' in 'aaa' count.
    let next = byte_start + original_text.chars().next().unwrap().len_utf8();
    if content[next..].contains(original_text) {
        return Err(format!(
            "{edit_label} original text matched multiple places; ask for a more specific edit."
        ));
    }
    let start = content[..byte_start].encode_utf16().count();
    Ok((start, start + original_text.encode_utf16().count(), original_text.to_owned()))
}
