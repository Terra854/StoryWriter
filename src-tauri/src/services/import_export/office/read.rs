//! Bounded DOCX text intake. No member is extracted to disk and no external relationship is opened.
pub(crate) mod comments;
mod visibility;
use crate::services::import_export::Run;
use roxmltree::{Document, Node, ParsingOptions};
use std::collections::HashSet;
use std::io::{Cursor, Read};
use visibility::Styles;
use zip::ZipArchive;

const WORD: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const STRICT: &str = "http://purl.oclc.org/ooxml/wordprocessingml/main";
const TYPES: &str = "http://schemas.openxmlformats.org/package/2006/content-types";
const MAIN: &str =
    "application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml";
const BAD: &str = "The Word file is damaged or has an unsupported document structure.";
const LIMIT: &str = "The Word file exceeds the import limit. Try a smaller document.";
const BODY_LIMIT: u64 = 16 * 1024 * 1024;
const PROPERTIES_LIMIT: u64 = 1024 * 1024;

/// Give one specific notice per lossy feature even in books with thousands of instances.
fn warn(warnings: &mut Vec<String>, message: &str) {
    if !warnings.iter().any(|w| w == message) {
        warnings.push(message.into());
    }
}

/// Check raw member sizes and names before inflating the three parts needed for conversion.
fn inspect(zip: &mut ZipArchive<Cursor<&[u8]>>, warnings: &mut Vec<String>) -> Result<(), String> {
    if zip.len() > 2048 {
        return Err(LIMIT.into());
    }
    let mut total = 0u64;
    for i in 0..zip.len() {
        let file = zip.by_index_raw(i).map_err(|_| BAD)?;
        total = total.checked_add(file.size()).ok_or(LIMIT)?;
        if total > 256 * 1024 * 1024 {
            return Err(LIMIT.into());
        }
        let name = file.name();
        if name.starts_with('/')
            || name.contains(['\\', ':', '\0'])
            || name.split('/').any(|s| s == ".." || s == ".")
            || file.is_symlink()
            || file.encrypted()
        {
            return Err("The Word file contains an unsafe or encrypted member.".into());
        }
        let name = name.to_ascii_lowercase();
        if name.ends_with("vbaproject.bin") || name.starts_with("word/activex/") {
            return Err("Word files with macros or active controls cannot be imported.".into());
        }
        if name.starts_with("word/comments") {
            warn(warnings, "Word comments are omitted.");
        }
        if name == "word/footnotes.xml" || name == "word/endnotes.xml" {
            warn(warnings, "Footnotes and endnotes are omitted.");
        }
        if name.starts_with("word/header") || name.starts_with("word/footer") {
            warn(warnings, "Running headers and footers are omitted.");
        }
        if name.starts_with("word/media/") || name.starts_with("word/embeddings/") {
            warn(warnings, "Images and embedded objects are omitted.");
        }
    }
    Ok(())
}

/// Bound the actual decompressed stream independently of the declared member size.
fn part(zip: &mut ZipArchive<Cursor<&[u8]>>, name: &str, limit: u64) -> Result<String, String> {
    let file = zip.by_name(name).map_err(|_| BAD)?;
    let size = file.size();
    if size > limit {
        return Err(LIMIT.into());
    }
    let mut data = Vec::new();
    file.take(limit + 1).read_to_end(&mut data).map_err(|_| BAD)?;
    if data.len() as u64 > limit {
        return Err(LIMIT.into());
    }
    if data.len() as u64 != size {
        return Err(BAD.into());
    }
    String::from_utf8(data).map_err(|_| "Word XML must use UTF-8 encoding.".into())
}

/// DTDs stay disabled. Refuse pathological node counts before constructing a large tree.
fn parse(xml: &str) -> Result<Document<'_>, String> {
    Document::parse_with_options(
        xml,
        ParsingOptions { nodes_limit: 500_000, ..ParsingOptions::default() },
    )
    .map_err(|e| {
        if matches!(e, roxmltree::Error::NodesLimitReached) {
            LIMIT.into()
        } else {
            BAD.into()
        }
    })
}

/// Accept both OOXML namespaces, including nonstandard namespace prefixes.
fn word_name<'a>(node: Node<'a, '_>) -> &'a str {
    let tag = node.tag_name();
    match tag.namespace() {
        Some(WORD | STRICT) => tag.name(),
        _ => "",
    }
}

/// Locate a direct Word child without accidentally including a drawing or nested table.
fn child<'a, 'b>(node: Node<'a, 'b>, name: &str) -> Option<Node<'a, 'b>> {
    node.children().find(|c| word_name(*c) == name)
}

/// OOXML on/off properties are enabled by presence except for an explicit false value.
fn enabled(node: Node<'_, '_>, name: &str) -> bool {
    child(node, name).is_some_and(|n| !matches!(value(n), "false" | "0" | "off"))
}

/// Word uses a namespace-qualified value even when the document chooses a different prefix.
fn value<'a>(node: Node<'a, '_>) -> &'a str {
    node.attribute((WORD, "val")).or_else(|| node.attribute((STRICT, "val"))).unwrap_or("")
}

/// Preserve heading semantics for named Word headings and explicit outline levels.
fn heading(p: Node<'_, '_>, warnings: &mut Vec<String>) -> usize {
    let Some(props) = child(p, "pPr") else { return 0 };
    if child(props, "numPr").is_some() {
        warn(warnings, "Automatic list numbering is omitted.");
    }
    let style =
        child(props, "pStyle").map(value).unwrap_or("").replace(' ', "").to_ascii_lowercase();
    if style == "title" {
        return 1;
    }
    if let Some(level) = style.strip_prefix("heading").and_then(|s| s.parse::<u8>().ok()) {
        return usize::from(level.min(6));
    }
    if let Some(level) = child(props, "outlineLvl")
        .and_then(|n| value(n).parse::<u8>().ok())
        .filter(|level| *level < 9)
    {
        return usize::from((level + 1).min(6));
    }
    if !matches!(style.as_str(), "" | "normal" | "bodytext") {
        warn(warnings, "Custom paragraph styles are converted to ordinary text.");
    }
    0
}

/// Import the visible run text. Hidden content and field instructions never become manuscript text.
fn run(node: Node<'_, '_>, output: &mut Vec<Run>, warnings: &mut Vec<String>, styles: &Styles) {
    if styles.hidden(node, warnings) {
        return;
    }
    let props = child(node, "rPr");
    let mut text = String::new();
    for n in node.children().filter(Node::is_element) {
        match word_name(n) {
            "t" => text.push_str(n.text().unwrap_or("")),
            "tab" => text.push('\t'),
            "br" | "cr" => text.push('\n'),
            "noBreakHyphen" => text.push('\u{2011}'),
            "softHyphen" => text.push('\u{ad}'),
            "drawing" | "pict" | "object" => {
                warn(warnings, "Images and embedded objects are omitted.")
            }
            "footnoteReference" | "endnoteReference" => {
                warn(warnings, "Footnotes and endnotes are omitted.")
            }
            "commentReference" => warn(warnings, "Word comments are omitted."),
            "instrText" | "fldChar" => {
                warn(warnings, "Fields are converted to their displayed text only.")
            }
            "rPr" | "lastRenderedPageBreak" => {}
            _ => warn(warnings, "Unsupported inline Word content is omitted."),
        }
    }
    let bold = props.is_some_and(|p| enabled(p, "b"));
    let italic = props.is_some_and(|p| enabled(p, "i"));
    if text.is_empty() {
        return;
    }
    // Bookmarks can bisect a word. Merge equivalent spans before adding emphasis delimiters.
    if let Some(previous) = output.last_mut().filter(|r| r.bold == bold && r.italic == italic) {
        previous.text.push_str(&text);
    } else {
        output.push(Run { text, bold, italic, ..Run::default() });
    }
}

/// Emit only one pair of Markdown delimiters per visible span, preserving surrounding spaces.
fn append_span(output: &mut String, run: Run) {
    let text = run.text;
    let marker = match (run.bold, run.italic) {
        (true, true) => "***",
        (true, false) => "**",
        (false, true) => "*",
        _ => "",
    };
    let visible = text.trim();
    if visible.is_empty() || marker.is_empty() {
        output.push_str(&text);
    } else {
        // Markdown emphasis delimiters must hug visible text, with whitespace outside.
        output.push_str(&text[..text.len() - text.trim_start().len()]);
        output.push_str(marker);
        output.push_str(visible);
        output.push_str(marker);
        output.push_str(&text[text.trim_end().len()..]);
    }
}

/// Traverse only understood wrappers, using the final visible version of tracked edits.
fn inline(
    node: Node<'_, '_>,
    output: &mut Vec<Run>,
    warnings: &mut Vec<String>,
    styles: &Styles,
    depth: u8,
) -> Result<(), String> {
    if depth > 32 {
        return Err(LIMIT.into());
    }
    for n in node.children().filter(Node::is_element) {
        match word_name(n) {
            "r" => run(n, output, warnings, styles),
            "ins" | "moveTo" | "del" | "moveFrom" => {
                warn(
                    warnings,
                    "Tracked changes are flattened to the final text. Deleted text is omitted.",
                );
                if matches!(word_name(n), "ins" | "moveTo") {
                    inline(n, output, warnings, styles, depth + 1)?;
                }
            }
            "hyperlink" | "fldSimple" => {
                warn(warnings, "Links and fields are converted to their displayed text only.");
                inline(n, output, warnings, styles, depth + 1)?;
            }
            "pPr" | "proofErr" | "bookmarkStart" | "bookmarkEnd" => {}
            "commentRangeStart" | "commentRangeEnd" => warn(warnings, "Word comments are omitted."),
            _ => warn(warnings, "Unsupported inline Word content is omitted."),
        }
    }
    Ok(())
}

/// Use the same visibility, revision and emphasis rules inside a cell and in ordinary prose.
fn paragraph(
    node: Node<'_, '_>,
    warnings: &mut Vec<String>,
    styles: &Styles,
) -> Result<String, String> {
    let mut runs = Vec::new();
    inline(node, &mut runs, warnings, styles, 0)?;
    let mut text = String::new();
    for span in runs {
        append_span(&mut text, span);
    }
    Ok(text)
}

/// A cell can contain several paragraphs. Keep them on one line so a cell that looks
/// like a chapter heading or scene break cannot split the surrounding manuscript.
fn cell_text(
    cell: Node<'_, '_>,
    warnings: &mut Vec<String>,
    styles: &Styles,
) -> Result<String, String> {
    let mut cell_text = String::new();
    for block in cell.children().filter(Node::is_element) {
        match word_name(block) {
            "p" => {
                // List numbers and heading levels belong to the cell's presentation only.
                if heading(block, warnings) > 0 {
                    warn(warnings, "Table headings are converted to ordinary cell text.");
                }
                let text = paragraph(block, warnings, styles)?;
                if text.trim().is_empty() {
                    continue;
                }
                if !cell_text.is_empty() {
                    cell_text.push_str(" / ");
                }
                for character in text.chars() {
                    match character {
                        '\r' | '\n' | '\t' => cell_text.push(' '),
                        '|' | '\\' => {
                            cell_text.push('\\');
                            cell_text.push(character);
                        }
                        _ => cell_text.push(character),
                    }
                }
            }
            "tcPr" | "bookmarkStart" | "bookmarkEnd" => {}
            "tbl" => warn(warnings, "Nested tables are omitted."),
            _ => warn(warnings, "Unsupported table cell content is omitted."),
        }
    }
    Ok(cell_text)
}

/// Import only direct, visible rows and cells. Never enumerate descendants of a deleted
/// row or a drawing. Merged regions contribute no synthetic cells based on untrusted spans.
fn table_text(
    table: Node<'_, '_>,
    warnings: &mut Vec<String>,
    styles: &Styles,
) -> Result<String, String> {
    warn(warnings, "Tables become text rows with cells separated by | and paragraphs by /. Table layout is omitted.");
    let mut text = String::new();
    for row in table.children().filter(Node::is_element) {
        match word_name(row) {
            "tblPr" | "tblGrid" | "bookmarkStart" | "bookmarkEnd" => continue,
            "tr" => {}
            _ => {
                warn(warnings, "Unsupported table sections are omitted.");
                continue;
            }
        }
        if let Some(props) = child(row, "trPr") {
            if child(props, "del").is_some() {
                warn(warnings, "Tracked changes are flattened. Deleted table rows are omitted.");
                continue;
            }
            if child(props, "ins").is_some() {
                warn(warnings, "Tracked table insertions use their final text.");
            }
        }
        let mut cells = Vec::new();
        for cell in row.children().filter(Node::is_element) {
            match word_name(cell) {
                "trPr" | "tblPrEx" | "bookmarkStart" | "bookmarkEnd" => continue,
                "tc" => {}
                _ => {
                    warn(warnings, "Unsupported table row content is omitted.");
                    continue;
                }
            }
            if let Some(props) = child(cell, "tcPr") {
                if child(props, "cellDel").is_some() {
                    warn(
                        warnings,
                        "Tracked changes are flattened. Deleted table cells are omitted.",
                    );
                    continue;
                }
                if child(props, "cellIns").is_some() {
                    warn(warnings, "Tracked table insertions use their final text.");
                }
                if ["gridSpan", "vMerge", "hMerge", "cellMerge"]
                    .iter()
                    .any(|name| child(props, name).is_some())
                {
                    warn(warnings, "Merged table layout is omitted. Check cell alignment.");
                }
                if ["vMerge", "hMerge"]
                    .iter()
                    .any(|name| child(props, name).is_some_and(|merge| value(merge) != "restart"))
                {
                    // Continuation cells can contain superseded, non-displayed text.
                    cells.push(String::new());
                    continue;
                }
            }
            cells.push(cell_text(cell, warnings, styles)?);
        }
        // Separators alone must never turn a blank or fully hidden document into prose.
        if cells.iter().any(|cell| !cell.is_empty()) {
            if !text.is_empty() {
                text.push('\n');
            }
            text.push_str("| ");
            text.push_str(&cells.join(" | "));
            text.push_str(" |");
            if text.len() as u64 > BODY_LIMIT {
                return Err(LIMIT.into());
            }
        }
    }
    Ok(text)
}

/// Read only the main Word part after checking both the content type and primary relationship.
pub fn read_docx(bytes: &[u8], warnings: &mut Vec<String>) -> Result<String, String> {
    Ok(read_docx_with_headings(bytes, warnings)?.0)
}

/// Inspect the same bounded Word package before reading either prose or reviewer comments.
fn open_word<'a>(
    bytes: &'a [u8],
    warnings: &mut Vec<String>,
) -> Result<(ZipArchive<Cursor<&'a [u8]>>, Styles), String> {
    if bytes.len() > 32 * 1024 * 1024 {
        return Err(LIMIT.into());
    }
    let mut zip = ZipArchive::new(Cursor::new(bytes)).map_err(|_| BAD)?;
    inspect(&mut zip, warnings)?;
    let types = part(&mut zip, "[Content_Types].xml", PROPERTIES_LIMIT)?;
    let rels = part(&mut zip, "_rels/.rels", PROPERTIES_LIMIT)?;
    let is_document = parse(&types)?.root_element().children().any(|n| {
        n.has_tag_name((TYPES, "Override"))
            && n.attribute("PartName") == Some("/word/document.xml")
            && n.attribute("ContentType") == Some(MAIN)
    });
    let main = parse(&rels)?.root_element().children().any(|n| {
        n.has_tag_name((
            "http://schemas.openxmlformats.org/package/2006/relationships",
            "Relationship",
        )) && matches!(
            n.attribute("Type"),
            Some(
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument"
                    | "http://purl.oclc.org/ooxml/officeDocument/relationships/officeDocument"
            )
        ) && matches!(n.attribute("Target"), Some("/word/document.xml" | "word/document.xml"))
            && n.attribute("TargetMode").unwrap_or("Internal") == "Internal"
    });
    if !is_document || !main {
        return Err(BAD.into());
    }
    let styles = if zip.file_names().any(|name| name == "word/styles.xml") {
        Styles::parse(&part(&mut zip, "word/styles.xml", PROPERTIES_LIMIT)?)?
    } else {
        Styles::default()
    };
    Ok((zip, styles))
}

/// Keep byte offsets of genuine Word headings separate from user-authored Markdown-like text.
pub(crate) fn read_docx_with_headings(
    bytes: &[u8],
    warnings: &mut Vec<String>,
) -> Result<(String, HashSet<usize>), String> {
    let (mut zip, styles) = open_word(bytes, warnings)?;
    let xml = part(&mut zip, "word/document.xml", BODY_LIMIT)?;
    let doc = parse(&xml)?;
    let root = doc.root_element();
    if word_name(root) != "document" {
        return Err(BAD.into());
    }
    let body = child(root, "body").ok_or(BAD)?;
    let mut headings = HashSet::new();
    let mut offset = 0;
    let mut paragraphs = Vec::new();
    for node in body.children().filter(Node::is_element) {
        match word_name(node) {
            "p" => {
                let level = heading(node, warnings);
                let mut text = paragraph(node, warnings, &styles)?;
                if level > 0 && !text.trim().is_empty() {
                    headings.insert(offset);
                    text = format!("{} {text}", "#".repeat(level));
                }
                offset += text.len() + 2;
                paragraphs.push(text);
            }
            "tbl" => {
                let text = table_text(node, warnings, &styles)?;
                if !text.is_empty() {
                    offset += text.len() + 2;
                    paragraphs.push(text);
                }
            }
            "sectPr" | "bookmarkStart" | "bookmarkEnd" => {}
            _ => warn(warnings, "Unsupported Word sections and embedded content are omitted."),
        }
    }
    let text = paragraphs.join("\n\n");
    if text.trim().is_empty() {
        return Err("The Word document has no supported, visible paragraph or table text.".into());
    }
    warn(
        warnings,
        "Word import keeps paragraph text, standard headings and direct bold/italic emphasis. \
         Page layout and other formatting are omitted.",
    );
    Ok((text, headings))
}
