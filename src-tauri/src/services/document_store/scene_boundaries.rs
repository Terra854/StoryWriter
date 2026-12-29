//! Lossless byte spans for authored scenes, with UTF-16 landmark positions for the renderer.
use std::ops::Range;

/// Visit non-fenced lines while collecting movable prose. Delimiters and outer whitespace
/// remain outside prose spans so edits can preserve untouched source bytes.
pub fn scan(source: &str, mut landmark: impl FnMut(&str, usize, usize, bool)) -> Vec<Range<usize>> {
    let mut spans = Vec::new();
    let (mut pos, mut utf16, mut line) = (0, 0, 0);
    let (mut start, mut end) = (None, 0);
    let mut fence: Option<(char, usize)> = None;
    let header = header_end(source);
    while pos < source.len() {
        let rest = &source[pos..];
        let length = rest.find(['\r', '\n']).unwrap_or(rest.len());
        let raw = &rest[..length];
        let newline =
            if rest[length..].starts_with("\r\n") { 2 } else { usize::from(length < rest.len()) };
        let at = pos;
        let offset = utf16;
        pos += length + newline;
        utf16 += raw.encode_utf16().count() + newline;
        line += 1;
        let text = raw.trim();
        if at < header || text.is_empty() {
            continue;
        }
        let first = text.chars().next().unwrap();
        let run = text.chars().take_while(|&c| c == first).count();
        let marker = matches!(first, '`' | '~') && run >= 3;
        let hidden = fence.is_some() || marker;
        if let Some((c, n)) = fence {
            if c == first && run >= n && run == text.len() {
                fence = None;
            }
        } else if marker {
            fence = Some((first, run));
        }
        let separator =
            !hidden && matches!(first, '-' | '*' | '#') && run >= 3 && run == text.len();
        if !hidden {
            landmark(raw, line, offset, separator);
        }
        if separator {
            if let Some(s) = start.take() {
                spans.push(s..end);
            }
        } else {
            start.get_or_insert(at);
            end = at + length;
        }
    }
    if let Some(s) = start {
        spans.push(s..end);
    }
    spans
}

/// Only a closed front-matter block may affect persisted scene ordinals. Publication can also
/// distinguish an unclosed mapping from a leading divider followed by ordinary prose.
pub(crate) enum OpeningHeader {
    None,
    Ambiguous,
    Unclosed,
    Closed(usize),
}

/// Ignore leading comments without normalizing bytes. Keep this grammar aligned with the editor.
pub(crate) fn opening_header(source: &str) -> OpeningHeader {
    let mut body = source.trim_start_matches(['\u{feff}', ' ', '\t', '\r', '\n']);
    while let Some(comment) = body.strip_prefix("<!--") {
        let Some((_, tail)) = comment.split_once("-->") else { return OpeningHeader::None };
        body = tail.trim_start_matches([' ', '\t', '\r', '\n']);
    }
    let mut lines = body.split_inclusive(['\r', '\n']);
    if lines.next().is_none_or(|line| line.trim_end() != "---") {
        return OpeningHeader::None;
    }
    let mut mapping = false;
    for line in lines {
        let text = line.trim();
        if text.is_empty() || text.starts_with('#') {
            continue;
        }
        if !mapping {
            // A time such as “At 8:30” does not establish a YAML key.
            let key = text.split_once(':').map(|(key, _)| key.trim());
            mapping = key.is_some_and(|k| {
                !k.is_empty()
                    && k.chars().any(char::is_alphabetic)
                    && k.chars().all(|ch| ch.is_alphanumeric() || matches!(ch, '_' | '-' | '.'))
            });
            if !mapping {
                return if key.is_some() || text.starts_with("- ") {
                    OpeningHeader::Ambiguous
                } else {
                    OpeningHeader::None
                };
            }
        } else if matches!(text, "---" | "...") {
            return OpeningHeader::Closed(
                line.as_ptr() as usize - source.as_ptr() as usize + line.len(),
            );
        }
    }
    if mapping {
        OpeningHeader::Unclosed
    } else {
        OpeningHeader::None
    }
}

/// Keep uncertain or incomplete prose editable until the author resolves it.
fn header_end(source: &str) -> usize {
    match opening_header(source) {
        OpeningHeader::Closed(end) => end,
        _ => 0,
    }
}

/// Byte ranges are private to Rust. Every public editor coordinate uses raw UTF-16.
pub fn ranges(source: &str) -> Vec<Range<usize>> {
    scan(source, |_, _, _, _| {})
}
