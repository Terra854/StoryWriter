//! Offline retrieval over a caller-authorized snapshot. No provider, global corpus, or hidden history.
mod pages;
mod related;
mod vectors;
use crate::models::{
    context_automatic_suggestions::AutomaticContextSuggestion,
    story_memory::{make_anchor, EvidenceAnchor, SourceKey},
    world_entry::WorldEntry,
};
use crate::services::context::automatic_suggestions_projection::project_automatic_context_entries;
use crate::services::project_store::path_safety::join_project_path;
pub use crate::services::world_store::fact_policy::fact_text;
pub use related::rank_semantic_passages;
pub(super) use pages::semantic_page;
use std::{
    collections::{BTreeSet, HashMap, HashSet},
    fs,
    path::Path,
};

/// One permitted field. Open buffers must replace their saved versions before admission.
#[derive(Debug, Clone)]
pub struct RankedSource {
    /// Set only for bytes read from canonical storage. Open buffers always use None.
    pub saved_root: Option<std::sync::Arc<std::path::PathBuf>>,
    pub source: SourceKey,
    pub field: String,
    pub title: String,
    pub story_name: Option<String>,
    pub text: String,
    pub aliases: Vec<String>,
}

/// The quote is exactly the excerpt eligible for the final rendered prompt budget.
#[derive(Debug, Clone)]
pub struct RankedPassage {
    pub anchor: EvidenceAnchor,
    pub reason: String,
    pub score: i32,
}

/// Metadata paths come from the loaded workspace. Reject redirects through links as well as traversal.
pub fn read_source_text(root: &Path, relative: &str) -> Result<String, String> {
    let path = join_project_path(root, relative).map_err(|_| "invalid_source_path")?;
    let expected =
        join_project_path(fs::canonicalize(root).map_err(|_| "missing_project")?, relative)?;
    if fs::canonicalize(&path).map_err(|_| "missing_source")? != expected {
        return Err("invalid_source_path".into());
    }
    fs::read_to_string(path).map_err(|_| "unreadable_source".into())
}

/// An in-project redirect still violates scope if a chapter points at its sibling's Markdown.
/// Check the metadata path against the format specification, then open only the supplied path.
pub fn read_owned_text(
    root: &Path,
    relative: &str,
    story_id: &str,
    document_id: &str,
) -> Result<String, String> {
    if [story_id, document_id]
        .iter()
        .any(|s| s.is_empty() || matches!(*s, "." | "..") || s.contains(['/', '\\', ':']))
    {
        return Err("invalid_source_owner".into());
    }
    let expected = if story_id == "world-entry" {
        format!("world/entries/{document_id}.md")
    } else {
        format!("stories/{story_id}/manuscript/{document_id}.md")
    };
    if Path::new(relative) != Path::new(&expected) {
        return Err("invalid_source_owner".into());
    }
    read_source_text(root, relative)
}

/// Fold per original scalar so expansions can always be mapped back to their original owner.
pub(super) fn fold(text: &str) -> String {
    if text.is_ascii() {
        text.to_ascii_lowercase()
    } else {
        text.chars().flat_map(char::to_lowercase).collect()
    }
}

/// Match all overlapping occurrences in original UTF-8 byte coordinates.
pub fn matches_original(text: &str, query: &str) -> Vec<(usize, usize)> {
    matches_folded(text, &fold(text), &fold(query))
}

/// Build the expansion map only when there are actual hits in a non-ASCII field.
pub(super) fn matches_folded(text: &str, folded: &str, needle: &str) -> Vec<(usize, usize)> {
    if needle.is_empty() || !folded.contains(needle) {
        return vec![];
    }
    let mut index = Vec::new();
    if !text.is_ascii() {
        let mut at = 0;
        for (byte, c) in text.char_indices() {
            for lower in c.to_lowercase() {
                index.push((at, byte, byte + c.len_utf8()));
                at += lower.len_utf8();
            }
        }
    }
    let mut hits = Vec::new();
    let mut pos = 0;
    while let Some(i) = folded[pos..].find(needle) {
        let start = pos + i;
        let end = start + needle.len();
        let range = if index.is_empty() {
            (start, end)
        } else {
            let Some(first) = index.get(index.partition_point(|&(p, _, _)| p < start)) else {
                break;
            };
            let Some(last) =
                index.get(index.partition_point(|&(p, _, _)| p < end).saturating_sub(1))
            else {
                break;
            };
            (first.1, last.2)
        };
        if hits.last() != Some(&range) {
            hits.push(range);
        }
        pos = start + folded[start..].chars().next().unwrap().len_utf8();
    }
    hits
}

/// Split on complete sentence or line boundaries, leaving oversized indivisible passages for omission.
pub(super) fn passage_ranges(text: &str) -> Vec<(usize, usize)> {
    bounded_ranges(text, usize::MAX, &|| Ok(())).expect("infallible range collection")
}

/// Bound semantic encoder calls even for a chapter without punctuation. Lexical callers
/// keep complete sentences. All boundaries are original UTF-8 scalar boundaries.
fn bounded_ranges(
    text: &str,
    max_bytes: usize,
    check: &dyn Fn() -> Result<(), String>,
) -> Result<Vec<(usize, usize)>, String> {
    let mut ranges = vec![];
    let mut start = 0;
    let mut next_check = 0;
    let mut space = 0;
    let mut iter = text.char_indices().peekable();
    while let Some((byte, ch)) = iter.next() {
        if byte >= next_check {
            check()?;
            next_check = byte.saturating_add(4096);
        }
        let end = byte + ch.len_utf8();
        if end - start > max_bytes {
            let cut = if space > start + max_bytes / 2 { space } else { byte };
            let part = &text[start..cut];
            let trimmed = part.trim();
            if !trimmed.is_empty() {
                let a = start + part.len() - part.trim_start().len();
                ranges.push((a, a + trimmed.len()));
            }
            start = cut;
        }
        if ch.is_whitespace() {
            space = end;
        }
        if ch == '\n'
            || (matches!(ch, '.' | '?' | '!' | '。' | '！' | '？')
                && iter.peek().is_none_or(|(_, next)| next.is_whitespace()))
            || end == text.len()
        {
            let part = &text[start..end];
            let trimmed = part.trim();
            if !trimmed.is_empty() {
                let a = start + part.len() - part.trim_start().len();
                ranges.push((a, a + trimmed.len()));
            }
            start = end;
        }
    }
    Ok(ranges)
}

/// Keep only useful lexical clues. Exact phrase matching remains available for short queries.
fn clues(text: &str) -> BTreeSet<&str> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|t| {
            t.chars().count() >= 3
                && !matches!(
                    *t,
                    "the"
                        | "and"
                        | "for"
                        | "where"
                        | "why"
                        | "who"
                        | "what"
                        | "was"
                        | "were"
                        | "from"
                        | "when"
                        | "how"
                        | "that"
                        | "this"
                        | "did"
                        | "does"
                        | "about"
                        | "with"
                        | "are"
                        | "have"
                        | "has"
                        | "you"
                        | "can"
                        | "our"
                        | "into"
                        | "she"
                        | "his"
                        | "her"
                        | "they"
                        | "which"
                        | "its"
                        | "there"
                        | "please"
                        | "tell"
                )
        })
        .collect()
}

/// Resolve a record and all its typed fact fields as one named owner. The shared resolver
/// applies whole-word boundaries, longest label precedence and collision handling.
fn world_mentions<'a>(
    sources: impl IntoIterator<Item = &'a RankedSource>,
    query: &str,
) -> Vec<AutomaticContextSuggestion> {
    let mut entries = vec![];
    let mut seen = HashSet::new();
    for source in sources
        .into_iter()
        .filter(|s| matches!(s.source.kind.as_str(), "world_entry" | "world_fact"))
    {
        if !source
            .aliases
            .iter()
            .chain(std::iter::once(&source.title))
            .any(|label| !label.trim().is_empty() && query.contains(&fold(label.trim())))
            || !seen.insert(&source.source.document_id)
        {
            continue;
        }
        entries.push(WorldEntry {
            id: source.source.document_id.clone(),
            project_id: source.source.project_id.clone(),
            name: source.title.clone(),
            aliases: source.aliases.clone(),
            category_id: String::new(),
            notes_path: String::new(),
            summary: String::new(),
            status: String::new(),
            pinned: false,
        });
    }
    project_automatic_context_entries(&entries, "", "", query, &HashSet::new(), &HashSet::new())
}

/// Query labels are resolved against only the caller's approved catalog. Expand a name
/// to other author-supplied labels of the same owner, never to guessed synonyms. Long
/// requests with many named entities fall back to the original lexical ranking.
fn alternate_labels<'a>(
    sources: &'a [RankedSource],
    query: &str,
    named: &HashSet<String>,
) -> (BTreeSet<String>, Vec<&'a RankedSource>) {
    let mut labels = BTreeSet::new();
    if named.is_empty() {
        return (labels, Vec::new());
    }
    for record in sources {
        if record.source.project_id != sources[0].source.project_id {
            // Do not use one project's alias dictionary to infer a match in another.
            return Default::default();
        }
        if !matches!(record.source.kind.as_str(), "world_entry" | "world_fact")
            || !named.contains(&record.source.document_id)
        {
            continue;
        }
        for raw in std::iter::once(&record.title).chain(&record.aliases) {
            let label = fold(raw.trim());
            if label.len() <= 128
                && label.chars().filter(|c| c.is_alphanumeric()).count() >= 3
                && !query.contains(&label)
            {
                labels.insert(label);
                if labels.len() > 24 {
                    return Default::default();
                }
            }
        }
    }
    if labels.is_empty() {
        return Default::default();
    }
    // Ordinary whole-word competitors share at least one word. Keep all possible rivals
    // for punctuation-edged names, where even a non-word overlap could change ownership.
    let punctuation_edge = labels.iter().any(|label| {
        !label.starts_with(char::is_alphanumeric) || !label.ends_with(char::is_alphanumeric)
    });
    let words: HashSet<_> = labels
        .iter()
        .flat_map(|s| s.split(|c: char| !c.is_alphanumeric()))
        .filter(|s| !s.is_empty())
        .collect();
    let competitors = sources
        .iter()
        .filter(|s| matches!(s.source.kind.as_str(), "world_entry" | "world_fact"))
        .filter(|s| {
            punctuation_edge
                || std::iter::once(&s.title).chain(&s.aliases).any(|label| {
                    fold(label)
                        .split(|c: char| !c.is_alphanumeric())
                        .any(|word| words.contains(word))
                })
        })
        .collect();
    (labels, competitors)
}

/// Keep a dependent sentence with its preceding assertion, but never cross a paragraph.
/// Both lexical and optional semantic ranking charge the entire quote to the budget.
fn passage_start(source: &RankedSource, ranges: &[(usize, usize)], i: usize) -> usize {
    let (start, end) = ranges[i];
    if i > 0 && source.source.kind == "world_entry" && source.field == "body" {
        let (previous, boundary) = ranges[i - 1];
        if !source.text[boundary..start].contains(['\n', '\r'])
            && source.text[start..end].split_whitespace().next().is_some_and(|word| {
                matches!(
                    fold(word).as_str(),
                    "this" | "these" | "that" | "those" | "it" | "its" | "they" | "their" | "such"
                )
            })
        {
            return previous;
        }
    }
    start
}

/// Rank authorized excerpts by literal phrase, distinct words, then unambiguous labels.
/// Never shorten an excerpt to fit. The workflow still owns mandatory pins and final prompt validation.
pub fn rank_passages(
    sources: &[RankedSource],
    query: &str,
    current_story: Option<&str>,
    limit: usize,
    max_bytes: usize,
) -> Vec<RankedPassage> {
    let query = fold(query.trim());
    if query.is_empty() || limit == 0 || max_bytes == 0 {
        return vec![];
    }
    let terms = clues(&query);
    let named_world = world_mentions(sources, &query).into_iter().map(|m| m.candidate.id).collect();
    let (alternates, competitors) = alternate_labels(sources, &query, &named_world);
    let mut owners: HashMap<String, BTreeSet<&SourceKey>> = HashMap::new();
    for source in sources {
        if matches!(source.source.kind.as_str(), "world_entry" | "world_fact") {
            continue;
        }
        for label in source.aliases.iter().chain(std::iter::once(&source.title)) {
            let label = fold(label.trim());
            if !label.is_empty() && query.contains(&label) {
                owners.entry(label).or_default().insert(&source.source);
            }
        }
    }
    let mut candidates = vec![];
    for source in sources {
        if crate::services::ai_harness::operations::checkpoint().is_err() {
            return vec![];
        }
        let named = if matches!(source.source.kind.as_str(), "world_entry" | "world_fact") {
            named_world.contains(&source.source.document_id)
        } else {
            owners.values().any(|set| set.len() == 1 && set.contains(&source.source))
        };
        let can_expand = source.source.kind == "manuscript" && !alternates.is_empty();
        // Most approved chapters are unrelated. Reject them before allocating sentence indexes.
        if !named {
            let whole = fold(&source.text);
            if !whole.contains(&query)
                && !terms.iter().any(|term| whole.contains(*term))
                && !(can_expand && alternates.iter().any(|label| whole.contains(label)))
            {
                continue;
            }
        }
        let ranges = passage_ranges(&source.text);
        for (i, &(start, end)) in ranges.iter().enumerate() {
            // A frequent alias can trigger ownership resolution in many consecutive lines.
            if can_expand
                && i % 128 == 0
                && crate::services::ai_harness::operations::checkpoint().is_err()
            {
                return vec![];
            }
            if end - start > max_bytes {
                continue;
            }
            let folded = fold(&source.text[start..end]);
            let phrase = folded.contains(&query);
            let overlap = if terms.is_empty() {
                0
            } else {
                clues(&folded).intersection(&terms).count().min(32) as i32
            };
            let alias = named && i == 0;
            // Re-resolve the passage against *all* eligible owners. Query uniqueness alone
            // cannot disambiguate a shared nickname or a longer, competing place name.
            let alternate = can_expand
                && !phrase
                && alternates.iter().any(|label| folded.contains(label))
                && world_mentions(competitors.iter().copied(), &folded).iter().any(|m| {
                    named_world.contains(&m.candidate.id)
                        && m.matched_labels.iter().any(|label| alternates.contains(&fold(label)))
                });
            if !phrase && overlap == 0 && !alias && !alternate {
                continue;
            }
            let same_story =
                current_story.is_some() && current_story == source.source.story_id.as_deref();
            let score = 1000 * i32::from(phrase)
                + 20 * overlap
                + 16 * i32::from(alternate)
                + 10 * i32::from(same_story)
                + 15 * i32::from(alias);
            let reason = if phrase {
                "exact phrase"
            } else if alternate {
                "alternate world name or alias"
            } else if overlap > 0 {
                "matching words"
            } else {
                "unique source name or alias"
            };
            let from = passage_start(source, &ranges, i);
            candidates.push((score, source, from, end, reason));
        }
    }
    candidates.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| a.1.source.cmp(&b.1.source))
            .then_with(|| a.1.field.cmp(&b.1.field))
            .then_with(|| a.2.cmp(&b.2))
    });
    let mut remaining = max_bytes;
    let mut results = vec![];
    let mut used = HashSet::new();
    for (score, source, start, end, reason) in candidates {
        if results.len() >= limit {
            break;
        }
        // The disclosure layer admits one excerpt per field. Do not spend its
        // remaining budget on lower-ranked repeats of a source already selected.
        if end - start > remaining || !used.insert((&source.source, &source.field)) {
            continue;
        }
        let from = source.text[..start].encode_utf16().count();
        let to = from + source.text[start..end].encode_utf16().count();
        if let Some(anchor) = make_anchor(
            source.source.clone(),
            &source.field,
            &source.title,
            source.story_name.clone(),
            &source.text,
            from,
            to,
        ) {
            remaining -= end - start;
            results.push(RankedPassage { anchor, reason: reason.into(), score });
        }
    }
    results
}
