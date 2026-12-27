//! Convert authored Markdown into public, source-independent paragraphs without opening links.
use super::{Block, Edition, Layout, Run, Section};
use crate::services::document_store::scene_boundaries;
use pulldown_cmark::{Event, Parser, Tag, TagEnd};
use std::collections::BTreeSet;
use std::sync::LazyLock;

/// Link destinations never enter public runs. Also catch local file URIs and paths
/// written directly as text or contained in an automatic link's visible label.
fn public_text(text: &str, warnings: &mut BTreeSet<&'static str>) -> String {
    static PATH: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(
            r"(?i)(?:\bfile:/+|\b[a-z]:[\\/]|(?:^|\s)/(?:home|users|private|var|tmp)/)[^\s<>]+",
        )
        .expect("valid local reference pattern")
    });
    if PATH.is_match(text) {
        warnings.insert("A local file path was removed. Check the reading copy.");
        PATH.replace_all(text, " [local file omitted]").into_owned()
    } else {
        text.to_owned()
    }
}

/// Titles and catalog fields are used by book metadata as well as the visible page.
/// Project markup to a single label once so both destinations contain the same text.
pub(super) fn label(input: &str, warnings: &mut BTreeSet<&'static str>) -> String {
    let masked = mask_comments(input);
    if masked != input {
        warnings.insert("Private HTML comments are excluded.");
    }
    let clean = masked.replace('\0', "");
    if clean.contains("](") || clean.contains("][") || clean.contains('<') {
        let mut result = String::new();
        for event in Parser::new(&clean) {
            match event {
                Event::Text(value) | Event::Code(value) => result.push_str(&value),
                Event::SoftBreak | Event::HardBreak => result.push(' '),
                _ => {}
            }
        }
        warnings.insert("Publication labels use visible text only. Check titles and bylines.");
        return public_text(result.trim(), warnings);
    }
    public_text(clean.trim(), warnings)
}

/// Markup exclusions keep every byte boundary valid for the original scene ranges. A comment
/// spanning a scene break stays private even if the author selects only its closing scene.
fn mask_comments(source: &str) -> String {
    let mut masked = String::with_capacity(source.len());
    let mut tail = source;
    while let Some((before, after)) = tail.split_once("<!--") {
        masked.push_str(before);
        let length = after.find("-->").map_or(after.len(), |end| end + 3);
        masked.push_str("\0\0\0\0");
        for b in after.as_bytes()[..length].iter().copied() {
            masked.push(if matches!(b, b'\r' | b'\n') { b as char } else { '\0' });
        }
        tail = &after[length..];
    }
    masked.push_str(tail);
    masked
}

/// Unstyled paragraphs are used for separators and explicitly approved publication details.
fn plain(text: &str) -> Block {
    Block { heading: 0, runs: vec![Run { text: text.into(), ..Run::default() }] }
}

/// Keep soft wraps, verse and emphasis. Paragraph boundaries never depend on a viewport.
fn blocks(source: &str, warnings: &mut BTreeSet<&'static str>) -> Vec<Block> {
    let mut out = Vec::new();
    let mut block = Block::default();
    let (mut bold, mut italic) = (0usize, 0usize);
    let flush = |block: &mut Block, out: &mut Vec<Block>| {
        if block.runs.iter().any(|r| !r.text.trim().is_empty()) {
            out.push(std::mem::take(block));
        } else {
            *block = Block::default();
        }
    };
    for event in Parser::new(source) {
        let text = match event {
            Event::Start(Tag::Heading { level, .. }) => {
                flush(&mut block, &mut out);
                block.heading = level as u8;
                continue;
            }
            Event::Start(Tag::Strong) => {
                bold += 1;
                continue;
            }
            Event::End(TagEnd::Strong) => {
                bold = bold.saturating_sub(1);
                continue;
            }
            Event::Start(Tag::Emphasis) => {
                italic += 1;
                continue;
            }
            Event::End(TagEnd::Emphasis) => {
                italic = italic.saturating_sub(1);
                continue;
            }
            Event::Start(Tag::Image { .. } | Tag::Link { .. }) => {
                warnings.insert("Only link labels and image descriptions are included. Targets and assets are omitted.");
                continue;
            }
            Event::Html(_) | Event::InlineHtml(_) => {
                warnings.insert("Raw HTML is excluded. Check that the intended prose is present.");
                continue;
            }
            Event::Start(Tag::CodeBlock(_) | Tag::BlockQuote(_) | Tag::List(_)) => {
                warnings.insert("Code, quotations and lists use plain paragraph styling.");
                continue;
            }
            Event::End(
                TagEnd::Paragraph
                | TagEnd::Heading(_)
                | TagEnd::CodeBlock
                | TagEnd::Item
                | TagEnd::BlockQuote(_),
            ) => {
                flush(&mut block, &mut out);
                continue;
            }
            Event::Rule => {
                flush(&mut block, &mut out);
                out.push(plain("—"));
                continue;
            }
            Event::Text(text) | Event::Code(text) => public_text(&text, warnings),
            Event::SoftBreak | Event::HardBreak => "\n".into(),
            _ => continue,
        };
        if let Some(last) =
            block.runs.last_mut().filter(|r| r.bold == (bold > 0) && r.italic == (italic > 0))
        {
            last.text.push_str(&text);
        } else {
            block.runs.push(Run { text, bold: bold > 0, italic: italic > 0 })
        }
    }
    flush(&mut block, &mut out);
    out
}

/// Parse only the requested scene ordinals against the exact version checked by the compiler.
pub(super) fn chapter(
    source: &str,
    selection: Option<&[usize]>,
    separator: &str,
    warnings: &mut BTreeSet<&'static str>,
) -> Result<Vec<Block>, String> {
    let spans = scene_boundaries::ranges(source);
    if selection.is_some_and(|set| {
        set.is_empty()
            || set.windows(2).any(|pair| pair[0] >= pair[1])
            || set.iter().any(|i| *i >= spans.len())
    }) {
        return Err("Select current scenes in reading order or include the full chapter.".into());
    }
    let masked = mask_comments(source);
    if masked != source {
        warnings.insert("Private HTML comments are excluded.");
    }
    let text = source.trim_start_matches(['\u{feff}', ' ', '\n', '\r', '\t']);
    let mut header = 0;
    // The editor uses raw offsets, including CR-only and mixed line endings. Skip YAML
    // comments and blank lines before deciding whether a leading rule opens metadata.
    let mut lines = text.split_inclusive(['\r', '\n']);
    let opens = lines.next().is_some_and(|s| s.trim() == "---");
    let key = lines.clone().map(str::trim).find(|s| !s.is_empty() && !s.starts_with('#'));
    if opens && key.is_some_and(|s| s.contains(':')) {
        for line in lines {
            if matches!(line.trim(), "---" | "...") {
                header = line.as_ptr() as usize - source.as_ptr() as usize + line.len();
                break;
            }
        }
        if header == 0 {
            return Err("Close the opening metadata block before compiling.".into());
        }
        warnings.insert("Opening metadata is excluded from the reading copy.");
    }
    let mut result = Vec::new();
    for (i, range) in spans.into_iter().enumerate() {
        if selection.is_some_and(|set| set.binary_search(&i).is_err()) || range.end <= header {
            continue;
        }
        let selected = &masked[range.start.max(header)..range.end];
        let mut prose = blocks(&selected.replace('\0', ""), warnings);
        if prose.is_empty() {
            continue;
        }
        if !result.is_empty() {
            result.push(plain(separator))
        }
        result.append(&mut prose);
    }
    Ok(result)
}

/// Public front and back matter use the same privacy rules as the manuscript.
pub(super) fn matter(
    heading: &str,
    parts: &[&str],
    warnings: &mut BTreeSet<&'static str>,
) -> Result<Section, String> {
    let mut result = Section { heading: heading.to_owned(), blocks: Vec::new() };
    for part in parts {
        result.blocks.extend(chapter(part, None, "", warnings)?);
    }
    Ok(result)
}

/// Form a conventional Roman numeral with subtractive pairs, extending thousands as needed.
fn roman(mut n: usize) -> String {
    let mut value = String::new();
    for (base, label) in [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ] {
        while n >= base {
            value.push_str(label);
            n -= base
        }
    }
    value
}

/// Numbering and authored titles are independent choices and leave the original title unchanged.
pub(super) fn heading(layout: &Layout, index: usize, title: &str) -> String {
    let n = layout.start + index;
    let number = match layout.numbering.as_str() {
        "roman" => roman(n),
        "arabic" => n.to_string(),
        _ => String::new(),
    };
    match (number.is_empty(), layout.show_titles) {
        (true, true) => title.to_owned(),
        (true, false) => String::new(),
        (false, true) => format!("{number}. {title}"),
        (false, false) => number,
    }
}

/// Protect literal punctuation from creating new links or raw HTML in generated Markdown.
fn markdown_text(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if matches!(c, '\\' | '[' | ']' | '*' | '_' | '`' | '<' | '>' | '#') {
            out.push('\\')
        }
        out.push(c);
    }
    out
}

/// Generate exact text previews. Rich formats use the same sections with their own layout.
pub(super) fn text(book: &Edition, md: bool) -> String {
    let layout = &book.profile.layout;
    let mut sections = Vec::new();
    for section in &book.sections {
        let mut parts = Vec::new();
        if !section.heading.is_empty() {
            parts.push(if md {
                format!("# {}", markdown_text(&section.heading))
            } else {
                section.heading.clone()
            });
        }
        for block in &section.blocks {
            let mut line = String::new();
            if md && block.heading > 0 {
                line.push_str(&"#".repeat((block.heading as usize + 1).min(6)));
                line.push(' ')
            }
            if !md && layout.indent && block.heading == 0 {
                line.push_str("    ")
            }
            for run in &block.runs {
                if md {
                    let marks = "*".repeat((run.bold as usize) * 2 + run.italic as usize);
                    line.push_str(&marks);
                    line.push_str(&markdown_text(&run.text));
                    line.push_str(&marks);
                } else {
                    line.push_str(&run.text)
                }
            }
            parts.push(line);
        }
        sections.push(parts.join(if layout.spacing >= 18 { "\n\n\n" } else { "\n\n" }));
    }
    sections.join(if layout.chapter_break { "\n\n\n" } else { "\n\n" }) + "\n"
}
