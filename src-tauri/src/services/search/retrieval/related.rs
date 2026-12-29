//! Optional offline similarity ranking. Saved vectors can be reused, coordinates are always fresh.
//! Search and AI share source identity, exact quotations, cancellation and score ordering.
use super::{bounded_ranges, passage_start, vectors, RankedPassage, RankedSource};
use crate::models::{
    search_result::SearchCoverage,
    story_memory::{source_version, EvidenceAnchor},
};
use crate::services::{ai_harness::operations::checkpoint, search::semantic};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, HashMap, HashSet},
};

/// Suppress weak matches in small projects instead of always returning the nearest sentence.
/// This is cosine similarity, never an estimate of factual certainty.
const MIN_SIMILARITY: f32 = 0.30;
/// Preserve whole typed claims. A prose passage can include two dependent sentence ranges.
const MAX_BYTES: usize = 8192;

/// Byte ranges belong to the exact caller-owned snapshot used to compute the embedding.
#[cfg_attr(test, derive(Clone))]
pub(in crate::services::search) struct Candidate {
    pub(in crate::services::search) index: usize,
    start: usize,
    end: usize,
    utf16: usize,
    similarity: f32,
}

impl Candidate {
    /// Compute a full-field fingerprint and UTF-16 coordinates only for visible evidence.
    pub(in crate::services::search) fn passage(
        &self,
        sources: &[RankedSource],
        versions: &mut HashMap<usize, String>,
    ) -> Result<RankedPassage, String> {
        let field = &sources[self.index];
        let quote = field.text.get(self.start..self.end).ok_or("invalid_semantic_passage")?;
        let prefix = &field.text[..self.start];
        let left = prefix.char_indices().rev().nth(23).map_or(0, |(i, _)| i);
        let anchor = EvidenceAnchor {
            source: field.source.clone(),
            version: versions
                .entry(self.index)
                .or_insert_with(|| source_version(&field.text))
                .clone(),
            field: field.field.clone(),
            title: field.title.clone(),
            story_name: field.story_name.clone(),
            start: self.utf16,
            end: self.utf16 + quote.encode_utf16().count(),
            quote: quote.into(),
            before: prefix[left..].into(),
            after: field.text[self.end..].chars().take(24).collect(),
        };
        Ok(RankedPassage {
            anchor,
            score: (self.similarity * 1000.0).round() as i32,
            reason: format!("Semantic match · cosine {:.2}", self.similarity),
        })
    }
}

/// Re-encode and validate the query even on page hits. Unknown words remain an explicit error.
pub(super) fn query_vector(
    query: &str,
    encode: &dyn Fn(&str) -> Vec<f32>,
    check: &dyn Fn() -> Result<(), String>,
) -> Result<Vec<f32>, String> {
    check()?;
    let intent = encode(query.trim());
    check()?;
    if intent.is_empty() || !intent.iter().all(|v| v.is_finite()) {
        return Err(
            "The local model could not represent this query. Try other words or literal search."
                .into(),
        );
    }
    Ok(intent)
}

/// Compute scores only on already authorized text. The encoder is injectable so automated
/// tests can verify projection and ranking without any installed weights or live endpoint.
pub(super) fn semantic_candidates(
    sources: &[RankedSource],
    intent: &[f32],
    current_story: Option<&str>,
    max_bytes: usize,
    encode: &dyn Fn(&str) -> Vec<f32>,
    check: &dyn Fn() -> Result<(), String>,
    coverage: &mut SearchCoverage,
    keep: usize,
    draft_root: Option<&std::path::Path>,
) -> Result<(Vec<Candidate>, usize), String> {
    // Keep only enough rows to satisfy pagination. Incremental ordering avoids an
    // uninterruptible full-corpus sort at the end of each dense search.
    let mut candidates = BTreeMap::new();
    let mut total = 0;
    for (index, source) in sources.iter().enumerate() {
        check()?;
        // Splitting a typed claim could detach a value from its predicate and validity.
        let ranges = if source.source.kind == "world_fact" {
            if source.text.len() > MAX_BYTES {
                coverage.failed.push(format!("{} (oversized fact)", source.title));
                continue;
            }
            vec![(0, source.text.len())]
        } else {
            bounded_ranges(&source.text, MAX_BYTES / 2, check)?
        };
        let namespace = vectors::namespace(source);
        let draft = vectors::draft_namespace(source, draft_root);
        let (mut cursor, mut utf16) = (0, 0);
        for (i, &(_, end)) in ranges.iter().enumerate() {
            check()?;
            let start = passage_start(source, &ranges, i);
            if end == start || end - start > max_bytes.min(MAX_BYTES) {
                continue;
            }
            let embedding = if let Some(hit) = draft
                .as_ref()
                .and_then(|hash| vectors::lookup(hash, &source.text[start..end], intent.len()))
            {
                coverage.draft_reused += 1;
                hit
            } else {
                vectors::embedding(
                    namespace.as_ref(),
                    &source.text[start..end],
                    intent.len(),
                    encode,
                    check,
                    coverage,
                )?
            };
            if embedding.is_empty() {
                continue;
            }
            if embedding.len() != intent.len() {
                return Err(
                    "Inconsistent local embedding dimensions. Check the installed model.".into()
                );
            }
            // Both vectors are L2 normalized by the encoder. Round-off can put the
            // dot product slightly above one even for two identical inputs.
            let similarity = intent.iter().zip(embedding.iter()).map(|(a, b)| a * b).sum::<f32>();
            if similarity.is_finite() && similarity >= MIN_SIMILARITY {
                // A dependent sentence may share its predecessor's start, never go backwards.
                utf16 += source.text[cursor..start].encode_utf16().count();
                cursor = start;
                let similarity = similarity.min(1.0);
                let same_story =
                    current_story.is_some() && current_story == source.source.story_id.as_deref();
                // Finite positive floats sort in the same order as their unsigned bits.
                let key = (
                    Reverse(similarity.to_bits()),
                    !same_story,
                    &source.source,
                    &source.field,
                    start,
                    end,
                    index,
                );
                candidates.insert(key, Candidate { index, start, end, utf16, similarity });
                total += 1;
                if candidates.len() > keep {
                    candidates.pop_last();
                }
            }
        }
    }
    check()?;
    let mut ranked = Vec::with_capacity(candidates.len());
    for candidate in candidates.into_values() {
        if ranked.len() % 256 == 0 {
            check()?;
        }
        ranked.push(candidate);
    }
    check()?;
    Ok((ranked, total))
}

/// Opt-in AI evidence. Keep one whole passage per field, fit the actual UTF-8 budget,
/// and propagate missing weights and cancellation instead of silently changing modes.
pub fn rank_semantic_passages(
    sources: &[RankedSource],
    query: &str,
    current_story: Option<&str>,
    limit: usize,
    max_bytes: usize,
) -> Result<Vec<RankedPassage>, String> {
    checkpoint()?;
    if limit == 0 || max_bytes == 0 || query.trim().is_empty() {
        return Ok(Vec::new());
    }
    let model = semantic::load()?;
    rank_with(sources, query, current_story, limit, max_bytes, &|s| model.encode(s))
}

/// AI approvals carry a field-level source identity. Search can display multiple hits
/// within one field, while an AI prompt can spend its budget on that field only once.
fn rank_with(
    sources: &[RankedSource],
    query: &str,
    current_story: Option<&str>,
    limit: usize,
    max_bytes: usize,
    encode: &dyn Fn(&str) -> Vec<f32>,
) -> Result<Vec<RankedPassage>, String> {
    let intent = query_vector(query, encode, &checkpoint)?;
    let (candidates, _) = semantic_candidates(
        sources,
        &intent,
        current_story,
        max_bytes,
        encode,
        &checkpoint,
        &mut SearchCoverage::default(),
        usize::MAX,
        None,
    )?;
    let mut versions = HashMap::new();
    let mut used = HashSet::new();
    let mut results = Vec::new();
    let mut remaining = max_bytes;
    for candidate in candidates {
        checkpoint()?;
        if results.len() >= limit || remaining == 0 {
            break;
        }
        let source = &sources[candidate.index];
        let bytes = candidate.end - candidate.start;
        if bytes <= remaining && used.insert((&source.source, &source.field)) {
            results.push(candidate.passage(sources, &mut versions)?);
            remaining -= bytes;
        }
    }
    checkpoint()?;
    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::story_memory::SourceKey;

    /// Use identical chapter IDs to check that ownership survives ranking and selection.
    fn chapter(story: &str, text: &str) -> RankedSource {
        RankedSource {
            saved_root: None,
            source: SourceKey {
                project_id: "project".into(),
                kind: "manuscript".into(),
                story_id: Some(story.into()),
                document_id: "opening".into(),
            },
            field: "body".into(),
            title: "Opening".into(),
            text: text.into(),
            story_name: Some(story.into()),
            aliases: Vec::new(),
        }
    }

    /// Ties prefer the active story. Repeated hits cannot displace another authorized field.
    #[test]
    fn semantic_ai_selection_honors_source_and_utf8_budgets() {
        let sources = [chapter("a", "🚲 Bike. A car."), chapter("z", "🚲 Bike. A van.")];
        let score = |text: &str| {
            if text.contains("Bike") || text == "bicycle" {
                vec![1.0, 0.0]
            } else {
                vec![0.8, 0.6]
            }
        };
        let ranked = rank_with(&sources, "bicycle", Some("z"), 5, 200, &score).unwrap();
        assert_eq!(ranked.len(), 2);
        assert_eq!(ranked[0].anchor.source.story_id.as_deref(), Some("z"));
        assert_eq!(ranked[1].anchor.source.story_id.as_deref(), Some("a"));
        let budget = "🚲 Bike.".len() + "A car.".len();
        let tight = rank_with(&sources, "bicycle", Some("z"), 5, budget, &score).unwrap();
        assert_eq!(tight[0].anchor.quote, "🚲 Bike.");
        assert_eq!(tight[1].anchor.quote, "A car.");
        assert_eq!(tight.iter().map(|s| s.anchor.quote.len()).sum::<usize>(), budget);
        assert!(rank_with(&sources, "bicycle", None, 5, 4, &score).unwrap().is_empty());
        assert_eq!(rank_with(&sources, "bicycle", None, 1, 200, &score).unwrap().len(), 1);
    }

    /// Two authorization passes can share saved content, while restored clones, rights,
    /// dependent context and editor overlays must be considered independently.
    #[test]
    fn semantic_reuse_tracks_project_field_root_and_neighboring_context() {
        let temp = tempfile::tempdir().unwrap();
        let mut source = chapter("s", "A red door. This door opened. A window shut.");
        source.saved_root = Some(temp.path().to_path_buf().into());
        source.source.kind = "world_entry".into();
        source.source.story_id = None;
        let calls = std::cell::RefCell::new(Vec::new());
        let rank = |row: &RankedSource| {
            calls.borrow_mut().clear();
            rank_with(std::slice::from_ref(row), "door", None, 8, 8192, &|text| {
                calls.borrow_mut().push(text.to_string());
                if text == "door" || text.contains("opened") {
                    vec![1.0]
                } else {
                    vec![]
                }
            })
            .unwrap()
            .remove(0)
        };
        let preview = rank(&source);
        assert_eq!(preview.anchor.quote, "A red door. This door opened.");
        assert_eq!(rank(&source).anchor, preview.anchor);
        assert_eq!(*calls.borrow(), ["door"]);
        source.text = source.text.replace("red", "tan");
        assert_eq!(rank(&source).anchor.quote, "A tan door. This door opened.");
        assert_eq!(*calls.borrow(), ["door", "A tan door.", "A tan door. This door opened."]);
        source.saved_root = Some(temp.path().join("restored").into());
        rank(&source);
        assert_eq!(calls.borrow().len(), 4);
        source.source.project_id = "other".into();
        rank(&source);
        assert_eq!(calls.borrow().len(), 4);
        source.source.document_id = "other".into();
        rank(&source);
        assert_eq!(calls.borrow().len(), 4);
        source.field = "summary".into();
        rank(&source);
        assert_eq!(calls.borrow().len(), 4);
        source.saved_root = None;
        for _ in 0..2 {
            rank(&source);
            assert_eq!(calls.borrow().len(), 4);
        }
    }

    /// Optional operator check only. The normal suite never loads locally installed weights.
    #[test]
    #[ignore = "requires an explicitly installed local semantic model"]
    fn installed_semantic_model_retrieves_paraphrase() {
        use crate::{
            models::search_result::{StoryMemoryRequest, ValidateStoryEvidenceRequest},
            services::{
                project_store::project_lifecycle::{create_project, save_document},
                search::memory::{search_story_memory, validate_story_evidence},
            },
        };
        let sources =
            [chapter("negative", "Fresh carrots and onions."), chapter("positive", "A car.")];
        let results = rank_semantic_passages(&sources, "automobile", None, 2, 1024).unwrap();
        for result in &results {
            eprintln!("{}: {}", result.anchor.quote, result.reason);
        }
        assert_eq!(results.first().map(|p| p.anchor.quote.as_str()), Some("A car."));

        // Exercise the desktop request contract and the same navigation revalidation as Find.
        let parent = tempfile::tempdir().unwrap();
        let project = create_project(parent.path(), "Passage review").unwrap();
        let text =
            "🌊 The tide rose.\r\nThe car sped down the highway.\r\nFresh carrots and onions.";
        save_document(&project.path, "story-main", "chapter-1", text).unwrap();
        let mut request: StoryMemoryRequest = serde_json::from_value(serde_json::json!({
            "project_path": project.path, "query": "automobile", "semantic": true,
            "filters": {"storyIds": ["story-main"]}
        }))
        .unwrap();
        let response = search_story_memory(request.clone()).unwrap();
        let top = response.results.first().expect("a related passage");
        eprintln!("On-disk passage {}: {}", top.anchor.quote, top.reason);
        assert_eq!(top.anchor.quote, "The car sped down the highway.");
        assert_eq!(top.anchor.start, "🌊 The tide rose.\r\n".encode_utf16().count());
        let warm = search_story_memory(request.clone()).unwrap();
        assert_eq!(warm.coverage.reindexed, 0);
        assert!(warm.coverage.reused > 0);
        assert_eq!(warm.results[0].anchor, top.anchor);
        let validation = validate_story_evidence(ValidateStoryEvidenceRequest {
            project_path: project.path,
            anchors: vec![top.anchor.clone()],
            ..Default::default()
        })
        .unwrap();
        assert_eq!(validation.results[0].status, "current");
        request.semantic = false;
        assert_eq!(search_story_memory(request).unwrap().total, 0);
    }
}
