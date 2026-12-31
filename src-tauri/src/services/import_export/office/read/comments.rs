//! Read classic Word comments and their visible quotation ranges without importing manuscript prose.
use super::{
    child, inline, open_word, parse, part, run, warn, word_name, Node, Styles, BAD, BODY_LIMIT,
    LIMIT, PROPERTIES_LIMIT, STRICT, TYPES, WORD,
};
use std::collections::{HashMap, HashSet};

/// Plain text only. Links, authors' addresses and document properties are not followed or copied.
pub(crate) struct WordComment {
    pub(crate) reviewer: Option<String>,
    pub(crate) date: Option<String>,
    pub(crate) quote: Option<String>,
    pub(crate) note: String,
}

/// Read a namespaced Word attribute under either supported OOXML dialect.
fn attribute<'a>(node: Node<'a, '_>, key: &str) -> Option<&'a str> {
    node.attribute((WORD, key)).or_else(|| node.attribute((STRICT, key)))
}

/// Compare decimal comment identifiers independent of harmless leading zeros.
fn id(node: Node<'_, '_>) -> Result<u32, String> {
    attribute(node, "id").and_then(|s| s.parse().ok()).ok_or_else(|| BAD.into())
}

/// A single monotonically growing stream avoids duplicating the manuscript for overlapping ranges.
#[derive(Default)]
struct Ranges {
    text: String,
    starts: HashMap<u32, usize>,
    ends: HashMap<u32, usize>,
}

impl Ranges {
    /// Only visible paragraph content can supply evidence. Never guess through an unparsed block.
    fn scan(
        &mut self,
        node: Node<'_, '_>,
        styles: &Styles,
        warnings: &mut Vec<String>,
        depth: u8,
    ) -> Result<(), String> {
        if depth > 32 {
            return Err(LIMIT.into());
        }
        for n in node.children().filter(Node::is_element) {
            match word_name(n) {
                "r" => {
                    let mut runs = vec![];
                    run(n, &mut runs, warnings, styles);
                    for span in runs {
                        self.text.push_str(&span.text);
                    }
                }
                "commentRangeStart" | "commentRangeEnd" => {
                    let slots = if word_name(n) == "commentRangeStart" {
                        &mut self.starts
                    } else {
                        &mut self.ends
                    };
                    if slots.len() >= 1000 || slots.insert(id(n)?, self.text.len()).is_some() {
                        return Err("Invalid or repeated Word comment range.".into());
                    }
                }
                "ins" | "moveTo" | "hyperlink" | "fldSimple" => {
                    self.scan(n, styles, warnings, depth + 1)?
                }
                "pPr" | "bookmarkStart" | "bookmarkEnd" | "proofErr" | "del" | "moveFrom" => {}
                _ => self.interrupt(warnings),
            }
        }
        Ok(())
    }

    /// Ranges spanning unsupported objects must remain unanchored, even if the joined text matches.
    fn interrupt(&mut self, warnings: &mut Vec<String>) {
        self.starts.retain(|key, _| self.ends.contains_key(key));
        warn(warnings, "Some Word objects or layouts have no supported quotation range.");
    }

    /// Missing and point comments remain chapter notes. Crossed or oversized ranges are not clipped.
    fn quote(&self, key: u32) -> Result<Option<String>, String> {
        let (Some(&from), Some(&to)) = (self.starts.get(&key), self.ends.get(&key)) else {
            return Ok(None);
        };
        let text = self.text.get(from..to).ok_or(BAD)?;
        if text.encode_utf16().count() > 4000 {
            return Err("A Word quotation exceeds 4,000 characters.".into());
        }
        Ok((!text.trim().is_empty()).then(|| text.to_owned()))
    }
}

/// Validate the package declarations before reading the fixed local comments member. Relationships
/// elsewhere in the archive can never redirect a read to disk, a network address or another part.
pub(crate) fn read_word_comments(
    bytes: &[u8],
    warnings: &mut Vec<String>,
) -> Result<Vec<WordComment>, String> {
    let (mut zip, styles) = open_word(bytes, warnings)?;
    let missing = "No supported Word comments were found. Choose a DOCX with reader comments.";
    if !zip.file_names().any(|n| n == "word/comments.xml") {
        return Err(missing.into());
    }
    let types = part(&mut zip, "[Content_Types].xml", PROPERTIES_LIMIT)?;
    if !parse(&types)?.root_element().children().any(|node| {
        node.has_tag_name((TYPES, "Override"))
            && node.attribute("PartName") == Some("/word/comments.xml")
            && node.attribute("ContentType")
                == Some(
                    "application/vnd.openxmlformats-officedocument.wordprocessingml.comments+xml",
                )
    }) {
        return Err(BAD.into());
    }
    let rels = part(&mut zip, "word/_rels/document.xml.rels", PROPERTIES_LIMIT)?;
    let links = parse(&rels)?;
    let mut comments = links.root_element().children().filter(|n| {
        n.has_tag_name((
            "http://schemas.openxmlformats.org/package/2006/relationships",
            "Relationship",
        )) && matches!(
            n.attribute("Type"),
            Some(
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/comments"
                    | "http://purl.oclc.org/ooxml/officeDocument/relationships/comments"
            )
        )
    });
    let link = comments.next().ok_or(BAD)?;
    if comments.next().is_some()
        || link.attribute("TargetMode").unwrap_or("Internal") != "Internal"
        || !matches!(link.attribute("Target"), Some("comments.xml" | "/word/comments.xml"))
    {
        return Err(BAD.into());
    }

    let xml = part(&mut zip, "word/document.xml", BODY_LIMIT)?;
    let doc = parse(&xml)?;
    let root = doc.root_element();
    if word_name(root) != "document" {
        return Err(BAD.into());
    }
    let body = child(root, "body").ok_or(BAD)?;
    let mut ranges = Ranges::default();
    for block in body.children().filter(Node::is_element) {
        match word_name(block) {
            "p" => {
                ranges.scan(block, &styles, warnings, 0)?;
                ranges.text.push_str("\n\n");
            }
            "sectPr" | "bookmarkStart" | "bookmarkEnd" => {}
            _ => ranges.interrupt(warnings),
        }
    }

    let xml = part(&mut zip, "word/comments.xml", 4 * PROPERTIES_LIMIT)?;
    let doc = parse(&xml)?;
    let root = doc.root_element();
    if word_name(root) != "comments" {
        return Err(BAD.into());
    }
    let mut entries = vec![];
    let mut seen = HashSet::new();
    for comment in root.children().filter(|n| word_name(*n) == "comment") {
        let key = id(comment)?;
        if !seen.insert(key) {
            return Err("A Word comment ID occurs twice.".into());
        }
        if seen.len() > 100 {
            return Err("Choose a Word file with at most 100 comments.".into());
        }
        let mut paragraphs = vec![];
        for paragraph in comment.children().filter(|n| word_name(*n) == "p") {
            let mut spans = vec![];
            inline(paragraph, &mut spans, warnings, &styles, 0)?;
            paragraphs.push(spans.into_iter().map(|span| span.text).collect::<String>());
        }
        let note = paragraphs.join("\n\n");
        if note.trim().is_empty() {
            warn(warnings, "A blank or unsupported Word comment was omitted.");
            continue;
        }
        let quote = ranges.quote(key)?;
        if quote.is_none() {
            warn(
                warnings,
                "Comments without a visible text range can only be added as chapter notes.",
            );
        }
        entries.push(WordComment {
            reviewer: attribute(comment, "author").map(str::to_owned),
            date: attribute(comment, "date").map(str::to_owned),
            quote,
            note,
        });
    }
    // Normal manuscript intake emits this notice for the very comments we just requested.
    warnings.retain(|warning| warning != "Word comments are omitted.");
    warn(warnings,"Word comments use visible paragraph text. Deleted text, thread status, formatting and embedded objects are excluded.");
    Ok(entries)
}
