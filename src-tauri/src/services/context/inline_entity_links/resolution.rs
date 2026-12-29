//! Reconcile saved choices as a group. A quotation suitable for jumping to text
//! does not by itself prove the identity of a previously repeated character name.
use super::{identity, legacy_anchor, EvidenceAnchor, ManuscriptDocument, WorldEntry};
use crate::models::story_memory::source_version;
use std::collections::{HashMap, HashSet};

/// Byte and UTF-16 positions of every occurrence, including overlaps. Reuse this list
/// when many different author choices concern the same spelling.
fn occurrences(text: &str, quote: &str) -> Vec<(usize, usize)> {
    let mut units = 0;
    let mut result = Vec::new();
    for (byte, ch) in text.char_indices() {
        if text[byte..].starts_with(quote) {
            result.push((byte, units));
        }
        units += ch.len_utf16();
    }
    result
}

/// Exact versions may use the saved range. After edits, a repeated name must have
/// exactly one matching neighborhood. Keep old evidence intact on any failure.
fn locate(
    anchor: &EvidenceAnchor,
    text: &str,
    version: &str,
    hits: &[(usize, usize)],
    repeated: bool,
) -> Result<EvidenceAnchor, &'static str> {
    let width = anchor.quote.encode_utf16().count();
    if anchor.end.checked_sub(anchor.start) != Some(width) || hits.is_empty() {
        return Err("changed");
    }
    let context = |(byte, _): &(usize, usize)| {
        text[..*byte].ends_with(&anchor.before)
            && text[*byte + anchor.quote.len()..].starts_with(&anchor.after)
    };
    if anchor.version == version {
        let index = hits
            .binary_search_by_key(&anchor.start, |(_, offset)| *offset)
            .map_err(|_| "changed")?;
        return context(&hits[index]).then(|| anchor.clone()).ok_or("changed");
    }
    let (byte, start) = if hits.len() == 1 && !repeated {
        hits[0]
    } else {
        let mut matches = hits.iter().filter(|p| context(p));
        let first = *matches.next().ok_or("ambiguous")?;
        if matches.next().is_some() {
            return Err("ambiguous");
        }
        first
    };
    // Refresh the 24-scalar neighborhood with the same convention as make_anchor.
    let left = text[..byte].char_indices().rev().nth(23).map_or(0, |(i, _)| i);
    Ok(EvidenceAnchor {
        version: version.into(),
        start,
        end: start + width,
        before: text[left..byte].into(),
        after: text[byte + anchor.quote.len()..].chars().take(24).collect(),
        ..anchor.clone()
    })
}

/// Resolve every proposed position before adopting any. Different links that converge
/// on overlapping text need explicit author review, independent of metadata order.
pub(crate) fn resolve_links(
    document: &mut ManuscriptDocument,
    project: &str,
    previous: &str,
    current: &str,
    entries: &[WorldEntry],
) {
    if document.entity_links.is_empty() {
        return;
    }
    let source = identity(project, document);
    let version = source_version(current);
    let baseline = if previous == current { version.clone() } else { source_version(previous) };
    let mut groups = HashMap::<String, Vec<usize>>::new();
    for (index, link) in document.entity_links.iter_mut().enumerate() {
        if link.anchor.is_none() {
            link.anchor = legacy_anchor(link, &source, &document.title, previous);
        }
        if link.document_id != document.id
            || link.text.trim().is_empty()
            || !link
                .anchor
                .as_ref()
                .is_some_and(|a| a.source == source && a.field == "body" && a.quote == link.text)
        {
            link.status = "unresolved".into();
            continue;
        }
        groups.entry(link.text.clone()).or_default().push(index);
    }
    let mut proposals = Vec::new();
    for (quote, indices) in groups {
        let hits = occurrences(current, &quote);
        let repeated = indices.len() > 1 || previous.find(&quote) != previous.rfind(&quote);
        for index in indices {
            let link = &mut document.entity_links[index];
            let Some(anchor) = link.anchor.as_ref() else { continue };
            // Once two identical neighborhoods collapse, even a matching neighborhood is
            // no proof of which copy survived. Only restoring the original version or
            // an explicit author choice can recover a previously ambiguous binding.
            if anchor.version != version {
                let identical = repeated && anchor.version == baseline && {
                    let context = format!("{}{}{}", anchor.before, quote, anchor.after);
                    previous.find(&context) != previous.rfind(&context)
                };
                if link.status == "ambiguous" || identical || (repeated && hits.is_empty()) {
                    link.status = "ambiguous".into();
                    continue;
                }
            }
            // A formerly unique quote may return after being absent entirely. Repeated
            // or ambiguous bindings were retained above and cannot take this shortcut.
            let uncertain = repeated || (anchor.version != baseline && link.status != "changed");
            match locate(anchor, current, &version, &hits, uncertain) {
                Ok(valid) => proposals.push((index, valid)),
                Err(reason) => link.status = reason.into(),
            }
        }
    }
    proposals.sort_by_key(|(_, a)| a.start);
    let mut blocked = HashSet::new();
    let mut farthest: Option<(usize, usize)> = None;
    for (i, anchor) in &proposals {
        if let Some((j, end)) = farthest {
            // Some legacy records contain identical copies of the very same binding.
            if end > anchor.start && document.entity_links[j] != document.entity_links[*i] {
                blocked.insert(j);
                blocked.insert(*i);
            }
            if end >= anchor.end {
                continue;
            }
        }
        farthest = Some((*i, anchor.end));
    }
    for (i, mut valid) in proposals {
        let link = &mut document.entity_links[i];
        if blocked.contains(&i) {
            link.status = "ambiguous".into();
            continue;
        }
        valid.title.clone_from(&document.title);
        link.range_start = valid.start;
        link.range_end = valid.end;
        link.anchor = Some(valid);
        link.status = if entries.iter().any(|e| e.id == link.entry_id && e.project_id == project) {
            "verified"
        } else {
            "missing"
        }
        .into();
    }
}
