//! Convert authored Markdown into public, source-independent paragraphs without opening links.
use super::{Block, Edition, Layout, Run, Section};
use crate::services::document_store::scene_boundaries;
use pulldown_cmark::{BrokenLink, Event, LinkType, Options, Parser, RefDefs, Tag, TagEnd};
use std::collections::BTreeSet;
use std::sync::LazyLock;

mod markdown;

/// A quoted path can contain apostrophes, and an enclosing pair of parentheses can contain
/// a second pair in a real folder name such as “Program Files (x86)”.
fn path_boundary(path: &str, opening: Option<char>) -> Option<usize> {
    let closing = match opening? {
        '"' => '"',
        '\'' => '\'',
        '<' => '>',
        '(' => ')',
        '\u{60}' => '\u{60}',
        '“' => '”',
        '‘' => '’',
        _ => return None,
    };
    let mut depth = 0;
    for (at, ch) in path.char_indices() {
        if matches!(ch, '\r' | '\n') {
            break;
        }
        if closing == ')' && ch == '(' {
            depth += 1;
        } else if ch == closing {
            if depth > 0 {
                depth -= 1;
            } else if !matches!(ch, '\'' | '’')
                || !path[at + ch.len_utf8()..].starts_with(char::is_alphanumeric)
            {
                return Some(at);
            }
        }
    }
    None
}

/// Detect local paths before CommonMark consumes UNC escapes or divides a path between
/// emphasis runs. Quoted paths have an exact boundary. For an unquoted path with no obvious
/// ending, omit the remainder of the line and require review instead of publishing a suffix.
fn public_text(text: &str, warnings: &mut BTreeSet<&'static str>) -> String {
    static START: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(
            r"(?i)\bfile:[\\/]+|\b[a-z]:[\\/]|\\\\[^\s\\/]+[\\/]|/(?:home|users|private|var|tmp)/",
        )
        .expect("valid local reference pattern")
    });
    static END: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(r"(\.[a-zA-Z0-9]{1,12})[.,;!?]?(?:\s|$)").expect("valid file ending")
    });
    let mut result = String::new();
    let mut copied = 0;
    for found in START.find_iter(text) {
        let start = found.start();
        if start < copied {
            continue;
        }
        let before = &text[..start];
        let previous = before.chars().next_back();
        // Never rewrite a URL merely because its path contains a directory named "home".
        if found.as_str().starts_with('/')
            && previous.is_some_and(|ch| {
                !ch.is_whitespace() && !matches!(ch, '"' | '\'' | '(' | '<' | '[' | '=' | '\u{60}')
            })
        {
            continue;
        }
        let raw = &text[start..];
        let explicit = path_boundary(raw, previous);
        let end = explicit.unwrap_or_else(|| {
            let limit = raw.find(['\r', '\n', '<', '>', '"', '|']).unwrap_or(raw.len());
            let candidate = &raw[..limit];
            // Do not stop at “draft.v2” in “draft.v2 Private.docx”. If the remaining text
            // still contains a separator, hide the entire ambiguous range for review.
            if let Some(extension) = END.captures_iter(candidate).last() {
                let end = extension.get(1).unwrap().end();
                if !candidate[end..].contains(['/', '\\']) {
                    return end;
                }
            }
            if candidate.contains(char::is_whitespace) {
                warnings
                    .insert("A local path had no clear end. Check for missing words on that line.");
            }
            limit
        });
        result.push_str(&text[copied..start]);
        // Keep inline links parseable so only their author-supplied label survives.
        let destination = before.ends_with("](")
            || before.trim_end().ends_with("]:")
            || before.ends_with("](<")
            || before.ends_with("]: <");
        if previous == Some('<') && !destination && explicit.is_some() {
            result.pop();
            result.push_str("[local file omitted]");
            copied = start + end + 1;
        } else {
            result.push_str(if destination { "omitted" } else { "[local file omitted]" });
            copied = start + end;
        }
        warnings.insert("A local file path was removed. Check the reading copy.");
    }
    result.push_str(&text[copied..]);
    result
}

/// Titles and catalog fields are used by book metadata as well as the visible page.
/// Project markup to a single label once so both destinations contain the same text.
pub(super) fn label(input: &str, warnings: &mut BTreeSet<&'static str>) -> String {
    let masked = mask_comments(input);
    if masked != input {
        warnings.insert("Private HTML comments are excluded.");
    }
    let clean = public_text(&masked.replace('\0', ""), warnings);
    if clean.contains("](") || clean.contains("][") || clean.contains('<') {
        let result = blocks(&clean, &RefDefs::default(), warnings)
            .into_iter()
            .map(|block| block.runs.into_iter().map(|run| run.text).collect::<String>())
            .collect::<Vec<_>>()
            .join(" ")
            .replace('\n', " ");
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
fn blocks(
    source: &str,
    definitions: &RefDefs<'_>,
    warnings: &mut BTreeSet<&'static str>,
) -> Vec<Block> {
    let mut out = Vec::new();
    let mut block = Block::default();
    let (mut bold, mut italic, mut strike) = (0usize, 0usize, 0usize);
    let flush = |block: &mut Block, out: &mut Vec<Block>| {
        if block.runs.iter().any(|r| !r.text.trim().is_empty()) {
            out.push(std::mem::take(block));
        } else {
            *block = Block::default();
        }
    };
    // A reference can be defined in an omitted scene. Only resolve whether it exists,
    // never copy its destination into the publication or open the referenced resource.
    let mut unresolved = false;
    let resolve = |link: BrokenLink<'_>| {
        if definitions.get(&link.reference).is_none() {
            if matches!(link.link_type, LinkType::Shortcut | LinkType::ShortcutUnknown) {
                return None; // Ordinary bracketed prose is not a reference.
            }
            unresolved = true;
        }
        Some(("".into(), "".into()))
    };
    for event in
        Parser::new_with_broken_link_callback(source, Options::ENABLE_STRIKETHROUGH, Some(resolve))
    {
        let code = matches!(event, Event::Code(_));
        let hard_break = matches!(event, Event::HardBreak);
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
            Event::Start(Tag::Strikethrough) => {
                strike += 1;
                continue;
            }
            Event::End(TagEnd::Strikethrough) => {
                strike = strike.saturating_sub(1);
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
                // Tight nested lists have no paragraph end between a parent and its child.
                flush(&mut block, &mut out);
                warnings.insert("Code blocks, quotations and lists use plain paragraph styling.");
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
        if let Some(last) = block.runs.last_mut().filter(|r| {
            r.bold == (bold > 0)
                && r.italic == (italic > 0)
                && r.strike == (strike > 0)
                && !code
                && !r.code
                && !hard_break
                && !r.hard_break
        }) {
            last.text.push_str(&text);
        } else {
            block.runs.push(Run {
                text,
                bold: bold > 0,
                italic: italic > 0,
                strike: strike > 0,
                code,
                hard_break,
            })
        }
    }
    flush(&mut block, &mut out);
    if unresolved {
        warnings.insert("A reference link has no definition. Only its visible label is included.");
    }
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
    use scene_boundaries::OpeningHeader;
    let header = match scene_boundaries::opening_header(source) {
        OpeningHeader::Closed(end) => {
            warnings.insert("Opening metadata is excluded from the reading copy.");
            end
        }
        OpeningHeader::Unclosed => {
            return Err("Close the opening metadata block before compiling.".into())
        }
        OpeningHeader::Ambiguous => {
            warnings.insert("An opening divider may contain metadata. Check the first passage for private text.");
            0
        }
        OpeningHeader::None => 0,
    };
    let references = masked[header..].replace('\0', "");
    let chapter = Parser::new(&references);
    let mut result = Vec::new();
    for (i, range) in spans.into_iter().enumerate() {
        if selection.is_some_and(|set| set.binary_search(&i).is_err()) || range.end <= header {
            continue;
        }
        let selected = &masked[range.start.max(header)..range.end];
        let clean = public_text(&selected.replace('\0', ""), warnings);
        let mut prose = blocks(&clean, chapter.reference_definitions(), warnings);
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

/// Exact UTF-16 ranges let a paged WebView style reviewed public text without parsing HTML.
/// The proof is optional at extreme scale, while all actual output styles stay intact.
#[derive(serde::Serialize, Debug)]
pub struct ProofSpan {
    start: usize,
    end: usize,
    heading: u8,
    bold: bool,
    italic: bool,
    strike: bool,
    code: bool,
}

/// Produce an exact Markdown/text copy or a reader-independent proof of DOCX and EPUB.
pub(super) fn text(
    book: &Edition,
    format: &str,
    warnings: &mut Vec<String>,
) -> (String, Vec<ProofSpan>) {
    let layout = &book.profile.layout;
    let md = format == "md";
    let mut rich = matches!(format, "docx" | "epub");
    let mut out = String::new();
    let mut spans = Vec::new();
    let mut offset = 0;
    let mut inline_loss = false;
    let mut heading_loss = false;
    let gap = if layout.spacing >= 18 { "\n\n\n" } else { "\n\n" };
    for (i, section) in book.sections.iter().enumerate() {
        if i > 0 {
            let separator = if layout.chapter_break { "\n\n\n" } else { "\n\n" };
            out.push_str(separator);
            offset += separator.len();
        }
        let titled = !section.heading.is_empty();
        if titled {
            if md {
                out.push_str("# ");
                out.push_str(&markdown::literal(&section.heading));
            } else {
                out.push_str(&section.heading);
                if rich {
                    let end = offset + section.heading.encode_utf16().count();
                    spans.push(ProofSpan {
                        start: offset,
                        end,
                        heading: 1,
                        bold: true,
                        italic: false,
                        strike: false,
                        code: false,
                    });
                    offset = end;
                }
            }
        }
        for (index, block) in section.blocks.iter().enumerate() {
            if titled || index > 0 {
                out.push_str(gap);
                offset += gap.len();
            }
            let heading = section.heading_level(block);
            heading_loss |= titled && block.heading >= 6;
            if md {
                if heading > 0 {
                    out.push_str(&"#".repeat(heading as usize));
                    out.push(' ');
                }
                markdown::paragraph(&mut out, &block.runs);
                continue;
            }
            if layout.indent && heading == 0 {
                out.push_str("    ");
                offset += 4;
            }
            for run in &block.runs {
                out.push_str(&run.text);
                inline_loss |= run.code || run.strike;
                if !rich {
                    continue;
                }
                let end = offset + run.text.encode_utf16().count();
                if heading > 0 || run.bold || run.italic || run.strike || run.code {
                    spans.push(ProofSpan {
                        start: offset,
                        end,
                        heading,
                        bold: run.bold,
                        italic: run.italic,
                        strike: run.strike,
                        code: run.code,
                    });
                }
                offset = end;
                if spans.len() > 50_000 {
                    rich = false;
                    spans.clear();
                    warnings.push(
                        "This edition has many styled passages. The preview shows plain text only."
                            .into(),
                    );
                }
            }
        }
    }
    if inline_loss && matches!(format, "txt" | "pdf") {
        warnings.push("Inline code and struck-through text appear as ordinary text. Check the intended wording.".into());
    }
    if heading_loss && matches!(format, "md" | "docx" | "epub") {
        warnings.push("The deepest subheadings share level six with their parent heading.".into());
    }
    out.push('\n');
    (out, spans)
}
