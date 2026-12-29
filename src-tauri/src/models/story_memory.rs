//! Source identity and quoted evidence shared by search, disclosure and review.
//! All offsets crossing the editor boundary are half-open UTF-16 code units.
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// A document slug alone cannot disambiguate chapters in different stories.
#[derive(
    Clone, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize, JsonSchema,
)]
pub struct SourceKey {
    pub project_id: String,
    pub kind: String,
    pub story_id: Option<String>,
    pub document_id: String,
}

/// An exact quote and neighborhood in a specific version of one source field.
#[derive(
    Clone, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize, JsonSchema,
)]
pub struct EvidenceAnchor {
    pub source: SourceKey,
    pub version: String,
    pub field: String,
    pub start: usize,
    pub end: usize,
    pub quote: String,
    pub before: String,
    pub after: String,
    pub title: String,
    pub story_name: Option<String>,
}

/// A field that must remain unchanged before an author can act on a finding.
#[derive(
    Clone, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize, JsonSchema,
)]
pub struct SourceDependency {
    pub source: SourceKey,
    pub field: String,
    pub version: String,
    /// An approved fact retains its original time and viewpoint for post-response review.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authority: Option<ScenePolicy>,
}

/// Scene time and viewpoint are explicit and independent of the document's position.
#[derive(
    Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize, JsonSchema,
)]
#[serde(default)]
pub struct ScenePolicy {
    pub mode: String,
    pub cutoff: Option<i32>,
    /// An explicit zero is the first authored position. Absence keeps whole-year behavior.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cutoff_order: Option<i32>,
    pub viewpoint_id: Option<String>,
}

impl ScenePolicy {
    /// Compare a source to its cutoff. An absent position matters only when both dates
    /// fall in the same year and the author requested an ordered cutoff.
    pub(crate) fn compare_time(&self, year: i32, order: Option<i32>) -> Option<std::cmp::Ordering> {
        if self.mode != "scene"
            || self.cutoff_order.is_some_and(|n| n < 0)
            || order.is_some_and(|n| n < 0)
        {
            return None;
        }
        let comparison = year.cmp(&self.cutoff?);
        match self.cutoff_order {
            Some(limit) if comparison.is_eq() => Some(order?.cmp(&limit)),
            _ => Some(comparison),
        }
    }
}

impl Default for ScenePolicy {
    /// Older requests inspect the whole timeline without asserting character knowledge.
    fn default() -> Self {
        Self { mode: "research".into(), cutoff: None, cutoff_order: None, viewpoint_id: None }
    }
}

/// Fingerprint exact source text, including original case, whitespace and line endings.
pub fn source_version(text: &str) -> String {
    format!("{:x}", Sha256::digest(text.as_bytes()))
}

/// Convert an editor offset only if it lies on a Unicode scalar boundary.
fn byte_at(text: &str, offset: usize) -> Option<usize> {
    let mut units = 0;
    for (byte, ch) in text.char_indices() {
        if units == offset {
            return Some(byte);
        }
        units += ch.len_utf16();
        if units > offset {
            return None;
        }
    }
    (units == offset).then_some(text.len())
}

/// Capture enough neighboring text to distinguish common repeated quotations.
pub fn make_anchor(
    source: SourceKey,
    field: &str,
    title: &str,
    story_name: Option<String>,
    text: &str,
    start: usize,
    end: usize,
) -> Option<EvidenceAnchor> {
    if start >= end {
        return None;
    }
    let from = byte_at(text, start)?;
    let to = from + byte_at(&text[from..], end - start)?;
    let left = text[..from].char_indices().rev().nth(23).map_or(0, |(i, _)| i);
    Some(EvidenceAnchor {
        source,
        version: source_version(text),
        field: field.into(),
        start,
        end,
        quote: text[from..to].into(),
        before: text[left..from].into(),
        after: text[to..].chars().take(24).collect(),
        title: title.into(),
        story_name,
    })
}

/// Revalidate before navigation. A relocated quote is safe for reading only.
/// Edits and review decisions must still require unchanged dependencies.
pub fn check_anchor(anchor: &EvidenceAnchor, text: &str) -> Result<EvidenceAnchor, String> {
    if anchor.quote.is_empty()
        || anchor.end.checked_sub(anchor.start) != Some(anchor.quote.encode_utf16().count())
    {
        return Err("changed".into());
    }
    if source_version(text) == anchor.version {
        let from = byte_at(text, anchor.start).ok_or("changed")?;
        if text[from..].starts_with(&anchor.quote)
            && text[..from].ends_with(&anchor.before)
            && text[from + anchor.quote.len()..].starts_with(&anchor.after)
        {
            return Ok(anchor.clone());
        }
        return Err("changed".into());
    }
    // Advance one scalar per candidate so overlapping occurrences count too.
    let mut found = None;
    let mut repeated = false;
    let mut contextual = None;
    for (byte, _) in text.char_indices().filter(|(i, _)| text[*i..].starts_with(&anchor.quote)) {
        repeated |= found.replace(byte).is_some();
        if text[..byte].ends_with(&anchor.before)
            && text[byte + anchor.quote.len()..].starts_with(&anchor.after)
            && contextual.replace(byte).is_some()
        {
            return Err("ambiguous".into());
        }
    }
    let from = if repeated { contextual.ok_or("ambiguous")? } else { found.ok_or("changed")? };
    let start = text[..from].encode_utf16().count();
    make_anchor(
        anchor.source.clone(),
        &anchor.field,
        &anchor.title,
        anchor.story_name.clone(),
        text,
        start,
        start + anchor.quote.encode_utf16().count(),
    )
    .ok_or_else(|| "changed".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Anchor a range using raw editor offsets even when adjacent text expands in lowercase.
    #[test]
    fn exact_original_units_never_split_a_surrogate_pair() {
        let text = "😀İe\u{301} Moon";
        let anchor = make_anchor(SourceKey::default(), "body", "One", None, text, 6, 10).unwrap();
        assert_eq!(anchor.quote, "Moon");
        assert_eq!(check_anchor(&anchor, text), Ok(anchor.clone()));
        for (start, end) in [(0, 1), (1, 2), (2, 2), (6, 20), (8, 4)] {
            assert!(make_anchor(SourceKey::default(), "body", "", None, text, start, end).is_none());
        }
        let mut wrong = anchor;
        wrong.start -= 1;
        assert_eq!(check_anchor(&wrong, text).unwrap_err(), "changed");
    }

    /// A changed version cannot borrow the first matching occurrence or a stale offset.
    #[test]
    fn moved_text_requires_an_unambiguous_quote_or_neighborhood() {
        let text = "The silver key fell.";
        let anchor = make_anchor(SourceKey::default(), "body", "", None, text, 4, 14).unwrap();
        assert_eq!(check_anchor(&anchor, &format!("😀 {text}")).unwrap().start, 7);
        assert_eq!(check_anchor(&anchor, &format!("silver key? {text}")).unwrap().start, 16);
        assert_eq!(check_anchor(&anchor, &format!("{text} {text}")).unwrap_err(), "ambiguous");
        assert_eq!(check_anchor(&anchor, "The iron key fell.").unwrap_err(), "changed");
        let repeated = make_anchor(SourceKey::default(), "body", "", None, "aaa", 0, 2).unwrap();
        assert_eq!(check_anchor(&repeated, "aaaa").unwrap_err(), "ambiguous");
    }

    /// Missing scene controls on old requests must never imply a date or known viewpoint.
    #[test]
    fn defaults_to_research_without_temporal_claims() {
        let policy: ScenePolicy = serde_json::from_str("{}").unwrap();
        assert_eq!(policy, ScenePolicy::default());
        assert_eq!(policy.mode, "research");
        assert!(policy.cutoff.is_none() && policy.viewpoint_id.is_none());
    }
}
