//! Project permitted scene windows into retrieval without joining unrelated passages.
use crate::models::story_memory::{source_version, EvidenceAnchor};
use std::{ops::Range, sync::Arc};

/// Full document identity remains necessary to navigate a clipped quotation.
pub(crate) struct SceneOrigin {
    start: usize,
    end: usize,
    version: Arc<str>,
}

impl SceneOrigin {
    /// Restore offsets after deriving the snippet and its context inside one scene.
    pub(crate) fn restore(&self, anchor: &mut EvidenceAnchor) {
        anchor.start += self.start;
        anchor.end += self.start;
        anchor.version = self.version.to_string();
    }

    /// A subsequent review must still be able to read this exact range.
    pub(crate) fn contains(&self, anchor: &EvidenceAnchor) -> bool {
        self.start <= anchor.start
            && anchor.end <= self.end
            && anchor.version == self.version.as_ref()
    }
}

/// Scan disjoint byte spans in document order so offset conversion stays linear.
/// The skipped text contributes to offsets but never enters a search or prompt.
pub(crate) fn windows(
    text: &str,
    mut spans: Vec<Range<usize>>,
) -> impl Iterator<Item = (&str, SceneOrigin)> {
    spans.sort_unstable_by_key(|span| span.start);
    let version: Arc<str> = source_version(text).into();
    let (mut cursor, mut units) = (0, 0);
    spans.into_iter().map(move |span| {
        let excerpt = &text[span.clone()];
        let start = units + text[cursor..span.start].encode_utf16().count();
        units = start + excerpt.encode_utf16().count();
        cursor = span.end;
        (excerpt, SceneOrigin { start, end: units, version: version.clone() })
    })
}
