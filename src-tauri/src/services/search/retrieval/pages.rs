//! Process-local semantic Find prefixes. Cache only numbers and digests after the caller has
//! recollected every authorized source. An editor overlay bypasses the entire ranking cache.
use super::{
    related::{query_vector, semantic_candidates, Candidate},
    vectors, RankedSource,
};
use crate::models::search_result::{SearchCoverage, StoryMemoryRequest};
use sha2::Digest;
use std::{
    collections::VecDeque,
    sync::{Arc, LazyLock, Mutex},
};

/// Up to eight queries and 65,536 candidates total, about 2.5 MiB on 64-bit desktops.
/// Deep requests grow their prefix geometrically. Larger one-off pages remain uncached.
const MAX_QUERIES: usize = 8;
const MAX_ROWS: usize = 65_536;
const INITIAL_ROWS: usize = 1_024;
type Key = [u8; 32];

#[cfg(test)]
mod tests;

/// Hash length-delimited, ordered inputs. Page and page size only slice the ranked result.
/// No query, story text, file name, access list or scene policy is retained in the store.
fn snapshot(
    sources: &[RankedSource],
    request: &StoryMemoryRequest,
    intent: &[f32],
    check: &dyn Fn() -> Result<(), String>,
) -> Result<Option<Key>, String> {
    if sources.is_empty() || sources.iter().any(|source| source.saved_root.is_none()) {
        return Ok(None);
    }
    let mut digest = vectors::REVISION.clone();
    let scope = serde_json::to_vec(&(
        &request.query,
        &request.current_story_id,
        &request.filters,
        &request.temporal,
        request.strict_scene,
        &request.allowed_sources,
    ))
    .map_err(|_| "invalid_semantic_scope")?;
    digest.update(scope.len().to_le_bytes());
    digest.update(scope);
    digest.update(intent.len().to_le_bytes());
    for value in intent {
        digest.update(value.to_le_bytes());
    }
    for source in sources {
        check()?;
        // A chapter can contribute multiple disjoint scenes with identical field names.
        // Digest each exact projection in encounter order, never just its owner's version.
        let Some(mut field) = vectors::namespace(source) else { return Ok(None) };
        let labels = serde_json::to_vec(&(&source.title, &source.story_name, &source.aliases))
            .map_err(|_| "invalid_semantic_source")?;
        field.update(labels.len().to_le_bytes());
        field.update(labels);
        for chunk in source.text.as_bytes().chunks(64 * 1024) {
            check()?;
            field.update(chunk);
        }
        digest.update(field.finalize());
    }
    check()?;
    Ok(Some(digest.finalize().into()))
}

/// The result count includes all matches even when only an initial prefix was retained.
#[derive(Clone)]
struct Ranking {
    key: Key,
    rows: Arc<Vec<Candidate>>,
    total: usize,
    evaluated: usize,
}

/// Cloning an Arc under the lock keeps validation, ranking, and anchor materialization outside it.
#[derive(Default)]
struct Rankings(VecDeque<Ranking>);
static PAGES: LazyLock<Mutex<Rankings>> = LazyLock::new(Mutex::default);

impl Rankings {
    /// Promote the matching query only when its prefix fully covers the requested page.
    fn find(&mut self, key: &Key, need: usize) -> Option<Ranking> {
        let index =
            self.0.iter().position(|r| &r.key == key && r.rows.len() >= need.min(r.total))?;
        let hit = self.0.remove(index)?;
        self.0.push_back(hit.clone());
        Some(hit)
    }

    /// A concurrent shorter review must not evict an already completed longer prefix.
    fn insert(&mut self, entry: Ranking) {
        if entry.rows.len() > MAX_ROWS || self.find(&entry.key, entry.rows.len()).is_some() {
            return;
        }
        self.0.retain(|r| r.key != entry.key);
        self.0.push_back(entry);
        while self.0.len() > MAX_QUERIES
            || self.0.iter().map(|r| r.rows.len()).sum::<usize>() > MAX_ROWS
        {
            self.0.pop_front();
        }
    }
}

/// Share only saved, complete rankings. A failed or cancelled scan cannot publish a prefix.
/// SearchCoverage counts the passage computations avoided by both layers of reuse.
pub(in crate::services::search) fn semantic_page(
    sources: &[RankedSource],
    request: &StoryMemoryRequest,
    encode: &dyn Fn(&str) -> Vec<f32>,
    check: &dyn Fn() -> Result<(), String>,
    coverage: &mut SearchCoverage,
    need: usize,
) -> Result<(Arc<Vec<Candidate>>, usize), String> {
    check()?;
    if request.query.trim().is_empty() {
        return Ok((Arc::default(), 0));
    }
    let intent = query_vector(&request.query, encode, check)?;
    let key =
        if coverage.failed.is_empty() { snapshot(sources, request, &intent, check)? } else { None };
    if let Some(hit) = key.and_then(|key| PAGES.lock().ok()?.find(&key, need)) {
        check()?;
        coverage.reused += hit.evaluated;
        return Ok((hit.rows, hit.total));
    }

    let keep = if key.is_some() && need <= MAX_ROWS {
        need.max(INITIAL_ROWS).next_power_of_two()
    } else {
        need
    };
    // Unsaved rows must not acquire a ranked cache key, even if every vector is a hit.
    let root = if request.verify_open_chapters && sources.iter().any(|s| s.saved_root.is_none()) {
        std::path::Path::new(&request.project_path).canonicalize().ok()
    } else {
        None
    };
    let (rows, total) = semantic_candidates(
        sources,
        &intent,
        request.current_story_id.as_deref(),
        usize::MAX,
        encode,
        check,
        coverage,
        keep,
        root.as_deref(),
    )?;
    let rows = Arc::new(rows);
    check()?;
    if let Some(key) = key.filter(|_| coverage.failed.is_empty()) {
        if let Ok(mut pages) = PAGES.lock() {
            pages.insert(Ranking {
                key,
                rows: rows.clone(),
                total,
                evaluated: coverage.reused + coverage.reindexed,
            });
        }
    }
    Ok((rows, total))
}
