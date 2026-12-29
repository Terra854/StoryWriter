//! Recover proposed chapter boundaries using the same fenced-block and header rules as the editor.
use super::Request;
use crate::services::document_store::scene_boundaries::scan;

/// Reject unknown policies rather than silently consuming a title or changing the destination.
pub(super) fn validate(req: &Request) -> Result<(), String> {
    if req.source_paths.is_empty()
        || req.source_paths.len() > 2000
        || req.source_paths.iter().any(|v| v.trim().is_empty())
    {
        return Err("Choose between one and 2,000 source paths.".into());
    }
    match req.split.as_str() {
        "file" | "numbered" => Ok(()),
        "bounded" if req.import_as == "manuscript" => Ok(()),
        "heading" if (1..=6).contains(&req.level) => Ok(()),
        "custom"
            if !req.delimiter.trim().is_empty()
                && req.delimiter.chars().count() <= 128
                && !req.delimiter.contains(['\r', '\n', '\0']) =>
        {
            Ok(())
        }
        _ => {
            Err("Choose a heading level or one non-empty separator line up to 128 characters."
                .into())
        }
    }
}

/// A title is consumed only at a recognized Markdown boundary. Leave paragraph indentation intact.
fn after_line(text: &str) -> &str {
    let Some(at) = text.find(['\r', '\n']) else {
        return "";
    };
    let rest = &text[at..];
    rest.strip_prefix("\r\n").unwrap_or(&rest[1..])
}

/// Consume at most the conventional blank separator following a title.
fn after_title(text: &str) -> &str {
    let rest = after_line(text);
    if rest.starts_with(['\r', '\n']) {
        after_line(rest)
    } else {
        rest
    }
}

/// Recognize a chapter label with Arabic or Roman numbers, or a stand-alone numbered title.
fn numbered(line: &str) -> bool {
    let line = line.trim();
    if let Some(first) = line.split_whitespace().next() {
        if first.eq_ignore_ascii_case("chapter") {
            let number = line[first.len()..]
                .trim_start()
                .split([' ', '.', ':', '-', '—', ')', '\t'])
                .next()
                .unwrap_or("");
            return !number.is_empty()
                && (number.bytes().all(|b| b.is_ascii_digit())
                    || number.chars().all(|c| "IVXLCDM".contains(c.to_ascii_uppercase())));
        }
    }
    line.split_once(['.', ')']).is_some_and(|(number, tail)| {
        !number.is_empty()
            && number.bytes().all(|b| b.is_ascii_digit())
            && (tail.is_empty() || tail.starts_with(char::is_whitespace))
    })
}

/// Return slices of the original input, preserving every body byte and original line ending.
pub(super) fn parts<'a>(
    req: &Request,
    source: &'a str,
    base: &str,
    markdown: bool,
    word_headings: Option<&std::collections::HashSet<usize>>,
    warnings: &mut Vec<String>,
) -> Result<Vec<(String, &'a str)>, String> {
    if req.split == "bounded" {
        warnings.push("Size-based parts preserve text and headings. Check chapter boundaries and Markdown formatting before import.".into());
        return Ok(bounded(source, base, super::discovery::MAX_FILE));
    }
    if req.split == "file" {
        if markdown && word_headings.is_none_or(|marks| marks.contains(&0)) {
            let first = source.split(['\r', '\n']).next().unwrap_or("");
            if let Some(label) = first.strip_prefix("# ").map(str::trim).filter(|s| !s.is_empty()) {
                return Ok(vec![(label.to_string(), after_title(source))]);
            }
        }
        return Ok(vec![(base.into(), source)]);
    }
    let prefix = format!("{} ", "#".repeat(req.level.min(6)));
    let mut marks = vec![];
    scan(source, |raw, _, _, _| {
        if marks.len() > 2000 {
            return;
        }
        let offset = raw.as_ptr() as usize - source.as_ptr() as usize;
        if req.split == "heading" && word_headings.is_some_and(|marks| !marks.contains(&offset)) {
            return;
        }
        let label = match req.split.as_str() {
            "heading" => raw.strip_prefix(&prefix).map(str::trim).filter(|s| !s.is_empty()),
            "custom" if raw.trim() == req.delimiter.trim() => Some(""),
            "numbered" if numbered(raw) => Some(raw.trim()),
            _ => None,
        };
        if let Some(title) = label {
            // The scanner gives slices of the original string. Convert the start to a byte index
            // so CRLF and supplementary characters do not shift later sections.
            marks.push((offset, title.to_owned()));
        }
    });
    if marks.len() > 2000 {
        return Err("Too many section breaks. Select a more specific split rule.".into());
    }
    if marks.is_empty() {
        warnings.push("No matching split lines. The file is shown as a single item.".into());
        return Ok(vec![(base.into(), source)]);
    }
    let mut out = vec![];
    let lead = &source[..marks[0].0];
    if !lead.is_empty() {
        out.push((base.into(), lead));
    }
    for (i, (start, label)) in marks.iter().enumerate() {
        let segment = &source[*start..marks.get(i + 1).map_or(source.len(), |m| m.0)];
        if req.split == "custom" {
            out.push((format!("{base} {}", out.len() + 1), after_line(segment)));
        } else {
            out.push((label.clone(), after_title(segment)));
        }
    }
    Ok(out)
}

/// Prefer paragraph or line boundaries near the cap. Even unbroken paragraphs
/// preserve every scalar and CRLF pair, without consuming headings as metadata.
fn bounded<'a>(mut text: &'a str, base: &str, limit: usize) -> Vec<(String, &'a str)> {
    let mut parts = Vec::new();
    while !text.is_empty() {
        let mut end = text.len().min(limit);
        if end < text.len() {
            while !text.is_char_boundary(end) {
                end -= 1;
            }
            if text[..end].ends_with('\r') && text[end..].starts_with('\n') {
                end -= 1;
            }
            let prefix = &text[..end];
            for separator in ["\r\n\r\n", "\n\n", "\n"] {
                if let Some(at) = prefix.rfind(separator).filter(|at| *at >= limit * 3 / 4) {
                    end = at + separator.len();
                    break;
                }
            }
        }
        parts.push((format!("{base} · Part {}", parts.len() + 1), &text[..end]));
        text = &text[end..];
    }
    parts
}

/// Chunks must concatenate exactly, even when the boundary is inside a surrogate or newline.
#[test]
fn bounded_parts_preserve_text() {
    let input = "# title\r\n012345🌊text\r\nend  ";
    for limit in 5..22 {
        let parts = bounded(input, "Story", limit);
        assert!(parts.iter().all(|(_, s)| s.len() <= limit && !s.ends_with('\r')));
        assert_eq!(parts.into_iter().map(|(_, s)| s).collect::<String>(), input);
    }
}
