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

/// A leading rule is a header only when followed by a key and a closing rule.
fn header_end(source: &str) -> usize {
    if !source.starts_with("---") {
        return 0;
    }
    let mut lines = source.split_inclusive(['\r', '\n']).filter(|s| *s != "\n");
    if lines.next().is_none_or(|s| s.trim_end() != "---")
        || lines.next().is_none_or(|s| !s.contains(':'))
    {
        return 0;
    }
    for part in lines {
        if part.trim_end() == "---" && part.starts_with("---") {
            return part.as_ptr() as usize - source.as_ptr() as usize + part.len();
        }
    }
    0
}

/// Byte ranges are private to Rust. Every public editor coordinate uses raw UTF-16.
pub fn ranges(source: &str) -> Vec<Range<usize>> {
    scan(source, |_, _, _, _| {})
}
