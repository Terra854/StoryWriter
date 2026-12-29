//! Transform verified prose fragments, keeping source identity until all quote offsets
//! have been reconstructed. No write occurs while building these candidate files.
use super::{
    scene_boundaries::ranges,
    scene_records::{metadata, Collection, Record},
    scenes::Chapter,
    structural::pretty,
    word_and_scene_counts::{scene_count, word_count},
};
use crate::models::{
    entity_link::EntityLink,
    manuscript_document::ManuscriptDocument,
    project_workspace::ProjectWorkspace,
    story_memory::{make_anchor, SourceKey},
};
use serde_json::{json, Value};
use std::ops::Range;

/// Source location of a contiguous piece of prose, in raw UTF-16 units.
struct Fragment {
    owner: usize,
    start: usize,
    end: usize,
    offset: usize,
}

/// The first component of a merge retains its ID. The complete second plan remains in history.
struct Piece {
    text: String,
    record: Record,
    fragments: Vec<Fragment>,
}

/// Chapter boundaries retain indentation, outer whitespace and authored separator style.
struct Layout {
    raw: Value,
    data: Collection,
    pieces: Vec<Piece>,
    gaps: Vec<String>,
    prefix: String,
    suffix: String,
    newline: &'static str,
}

const POSITION: &str = "The scene position changed. Refresh the outline.";
const LINK: &str =
    "A linked quote crosses this boundary or needs review. Resolve the link before moving text.";

/// Reject non-integer and out-of-range positions at the command boundary.
fn number(value: &Value) -> Result<usize, String> {
    value.as_u64().and_then(|n| usize::try_from(n).ok()).ok_or_else(|| POSITION.into())
}

/// Count units once per source fragment to avoid rescanning long chapter prefixes.
fn units(text: &str) -> usize {
    text.encode_utf16().count()
}

impl Layout {
    /// Partition each source into movable prose and untouched gaps, preserving original bytes.
    fn new(c: &Chapter, owner: usize, seed: &str) -> Result<Self, String> {
        let raw = metadata(c)?;
        let mut data = Collection::read(&raw, &c.body)?;
        let spans = ranges(&c.body);
        let mut records = std::collections::HashMap::new();
        data.records.retain(|r| {
            if let Some(i) = r.index {
                records.insert(i, r.clone());
                false
            } else {
                true
            }
        });
        let mut pieces = Vec::new();
        let mut gaps = Vec::new();
        let mut cursor = 0;
        let mut base = 0;
        for (i, span) in spans.iter().enumerate() {
            let gap = &c.body[cursor..span.start];
            base += units(gap);
            if i > 0 {
                gaps.push(gap.to_string());
            }
            let text = &c.body[span.clone()];
            let end = base + units(text);
            let record = records
                .remove(&i)
                .unwrap_or_else(|| Record::new(&format!("{seed}-{owner}-{i}"), i, json!({})));
            pieces.push(Piece {
                text: text.into(),
                record,
                fragments: vec![Fragment { owner, start: base, end, offset: 0 }],
            });
            cursor = span.end;
            base = end;
        }
        let prefix = c.body[..spans.first().map_or(c.body.len(), |s| s.start)].to_owned();
        let suffix = spans.last().map_or(String::new(), |s| c.body[s.end..].to_owned());
        let newline = if c.body.contains("\r\n") {
            "\r\n"
        } else if c.body.contains('\r') && !c.body.contains('\n') {
            "\r"
        } else {
            "\n"
        };
        Ok(Self { raw, data, pieces, gaps, prefix, suffix, newline })
    }

    /// Replace only the selected boundary. Refuse to split inside a surrogate or fenced example.
    fn split(&mut self, index: usize, at: usize, seed: &str) -> Result<(), String> {
        let piece = self.pieces.get_mut(index).ok_or(POSITION)?;
        let original = &mut piece.fragments[0];
        let offset = at.checked_sub(original.start).ok_or(POSITION)?;
        let mut n = 0;
        let cut = piece
            .text
            .char_indices()
            .find_map(|(b, ch)| {
                let here = n;
                n += ch.len_utf16();
                (here == offset).then_some(b)
            })
            .ok_or(POSITION)?;
        let (left, right) = piece.text.split_at(cut);
        let left = left.trim_end_matches(['\r', '\n']);
        let right = right.trim_start_matches(['\r', '\n']);
        if left.trim().is_empty() || right.trim().is_empty() {
            return Err("Split between two non-empty passages.".into());
        }
        let other = Piece {
            text: right.into(),
            record: Record::new(&format!("{seed}-split"), index + 1, json!({})),
            fragments: vec![Fragment {
                owner: 0,
                start: original.end - units(right),
                end: original.end,
                offset: 0,
            }],
        };
        original.end = original.start + units(left);
        piece.text.truncate(left.len());
        self.gaps.insert(index, self.separator());
        self.pieces.insert(index + 1, other);
        Ok(())
    }

    /// A new boundary belongs to this chapter's line-ending convention.
    fn separator(&self) -> String {
        format!("{0}{0}---{0}{0}", self.newline)
    }

    /// Remove one boundary adjacent to the departing scene, retaining every surviving pair.
    fn take(&mut self, index: usize) -> (Piece, Option<String>) {
        let piece = self.pieces.remove(index);
        let gap = (!self.gaps.is_empty()).then(|| self.gaps.remove(index.min(self.gaps.len() - 1)));
        (piece, gap)
    }

    /// A local reorder can reuse the removed gap. Transfers use the destination's convention.
    fn place(&mut self, index: usize, piece: Piece, gap: Option<String>) {
        if !self.pieces.is_empty() {
            let gap = gap.unwrap_or_else(|| self.separator());
            self.gaps.insert(index.min(self.gaps.len()), gap);
        }
        self.pieces.insert(index, piece);
    }

    /// Remove the selected separator without flattening the two neighboring paragraphs.
    fn merge(&mut self, index: usize) -> Result<(), String> {
        if index >= self.pieces.len().saturating_sub(1) {
            return Err(POSITION.into());
        }
        let next = self.pieces.remove(index + 1);
        let first = &mut self.pieces[index];
        first.text.push_str(&self.newline.repeat(2));
        let offset = units(&first.text);
        first.text.push_str(&next.text);
        first.fragments.extend(
            next.fragments.into_iter().map(|f| Fragment { offset: f.offset + offset, ..f }),
        );
        self.gaps.remove(index);
        Ok(())
    }

    /// Build output and a precise source-to-destination map. Verify that a new neighbor did
    /// not reinterpret a boundary, for example after moving an unclosed Markdown fence.
    fn render(
        &mut self,
        c: &mut Chapter,
        links: &mut [Vec<(EntityLink, Value)>],
        project: &str,
        story: &str,
    ) -> Result<(), String> {
        let mut body = self.prefix.clone();
        if !self.pieces.is_empty() && !body.is_empty() && !body.ends_with(['\r', '\n']) {
            body.push_str(self.newline);
        }
        let mut offset = units(&body);
        let mut relocated = Vec::new();
        let mut expected: Vec<Range<usize>> = Vec::new();
        let separator = self.separator();
        for (i, piece) in self.pieces.iter_mut().enumerate() {
            if i > 0 {
                let gap = self.gaps.get(i - 1).unwrap_or(&separator);
                body.push_str(gap);
                offset += units(gap);
            }
            for f in &piece.fragments {
                for (link, raw) in &mut links[f.owner] {
                    if link.range_start >= f.start
                        && link.range_end <= f.end
                        && link.range_start < link.range_end
                    {
                        let mut copy = link.clone();
                        copy.document_id = c.id.clone();
                        copy.range_start = offset + f.offset + (link.range_start - f.start);
                        copy.range_end = offset + f.offset + (link.range_end - f.start);
                        relocated.push((copy, raw.clone()));
                        // Mark the original consumed, so an overlapping or orphaned choice fails below.
                        link.range_end = 0;
                    }
                }
            }
            expected.push(body.len()..body.len() + piece.text.len());
            body.push_str(&piece.text);
            offset += units(&piece.text);
            piece.record.index = Some(i);
            self.data.records.push(piece.record.clone());
        }
        body.push_str(&self.suffix);
        if ranges(&body) != expected {
            return Err("The edit changes other scene boundaries. Check blank lines, front matter and code fences.".into());
        }
        let mut updated = Vec::new();
        for (link, raw) in &mut relocated {
            let key = SourceKey {
                project_id: project.into(),
                story_id: Some(story.into()),
                document_id: c.id.clone(),
                kind: "manuscript".into(),
            };
            let anchor = make_anchor(
                key,
                "body",
                self.raw["title"].as_str().unwrap_or(""),
                None,
                &body,
                link.range_start,
                link.range_end,
            )
            .ok_or(LINK)?;
            if anchor.quote != link.text {
                return Err(LINK.into());
            }
            link.anchor = Some(anchor);
            // Carry extensions from the source owner, even on a cross-chapter transfer.
            updated.push(crate::services::context::inline_entity_links::patch_link(raw, link)?);
        }
        self.raw["entity_links"] = Value::Array(updated);
        self.raw["word_count"] = json!(word_count(&body));
        self.raw["scene_count"] = json!(scene_count(&body));
        self.data.store(&mut self.raw, &body)?;
        c.body = body;
        c.raw = pretty(&self.raw)?;
        Ok(())
    }
}

/// Confirm the original links against both body and owner before using their positions.
pub(super) fn transform(
    chapters: &mut [Chapter],
    action: &Value,
    seed: &str,
    workspace: &ProjectWorkspace,
    story: &str,
) -> Result<(), String> {
    let mut layouts = Vec::new();
    let mut links = Vec::new();
    for (i, c) in chapters.iter().enumerate() {
        let mut doc: ManuscriptDocument = serde_json::from_str(&c.raw).map_err(|_| POSITION)?;
        crate::services::context::inline_entity_links::resolve_links(
            &mut doc,
            &workspace.project_id,
            &c.body,
            &c.body,
            &workspace.world_entries,
        );
        if doc.entity_links.iter().any(|l| {
            !matches!(l.status.as_str(), "verified" | "missing") || l.range_end <= l.range_start
        }) {
            return Err(LINK.into());
        }
        let layout = Layout::new(c, i, seed)?;
        let original = layout.raw["entity_links"].as_array().map(Vec::as_slice).unwrap_or_default();
        if original.len() != doc.entity_links.len() {
            return Err(LINK.into());
        }
        links.push(doc.entity_links.into_iter().zip(original.iter().cloned()).collect());
        layouts.push(layout);
    }
    let index = || number(&action["index"]);
    match action["kind"].as_str() {
        Some("create") if layouts.len() == 1 => {
            let text =
                action["text"].as_str().ok_or("Enter scene text.")?.trim_matches(['\n', '\r']);
            if text.trim().is_empty() {
                return Err("Enter the opening prose of this scene.".into());
            }
            let layout = &mut layouts[0];
            layout.pieces.push(Piece {
                text: text.into(),
                record: Record::new(&format!("{seed}-new"), layout.pieces.len(), json!({})),
                fragments: vec![],
            });
        }
        Some("split") if layouts.len() == 1 => {
            layouts[0].split(index()?, number(&action["at"])?, seed)?
        }
        Some("merge") if layouts.len() == 1 => layouts[0].merge(index()?)?,
        Some("move") => {
            let source = index()?;
            let to = number(&action["to"])?;
            let destination = layouts.len() - 1;
            if source >= layouts[0].pieces.len() || (destination == 0 && to == source) {
                return Err(POSITION.into());
            }
            let (piece, gap) = layouts[0].take(source);
            if to > layouts[destination].pieces.len() {
                return Err(POSITION.into());
            }
            layouts[destination].place(to, piece, if destination == 0 { gap } else { None });
        }
        _ => return Err("Unsupported scene operation.".into()),
    }
    for (layout, c) in layouts.iter_mut().zip(chapters) {
        layout.render(c, &mut links, &workspace.project_id, story)?;
    }
    if links.iter().flatten().any(|(link, _)| link.range_end != 0) {
        return Err(LINK.into());
    }
    Ok(())
}
