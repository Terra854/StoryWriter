//! Bounded, process-local reuse of saved vectors. Retain no text, paths, queries or permissions.
use super::RankedSource;
use crate::models::search_result::SearchCoverage;
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    sync::{Arc, LazyLock, Mutex},
};

/// At most 48 MiB of 256-wide floats plus fixed-size digests and container overhead.
const CAPACITY: usize = 49_152;
type Key = [u8; 32];

/// Both model and tokenizer hashes are pinned by the artifact manifest. Bump the
/// algorithm revision when tokenization, pooling or passage segmentation changes.
pub(super) static REVISION: LazyLock<Sha256> = LazyLock::new(|| {
    Sha256::new()
        .chain_update(b"storywriter:wordpiece-mean:bounded-sentences:v1")
        .chain_update(include_bytes!("../semantic/artifacts.json"))
});

/// A field namespace is ephemeral. Only the final passage digest enters the cache.
pub(super) fn namespace(source: &RankedSource) -> Option<Sha256> {
    namespace_at(source, source.saved_root.as_ref()?)
}

/// The root identifies an existing saved cache. Only canonical sources may insert.
fn namespace_at(source: &RankedSource, root: &std::path::Path) -> Option<Sha256> {
    let path = root.as_os_str().as_encoded_bytes();
    let owner = serde_json::to_vec(&(&source.source, &source.field)).ok()?;
    Some(
        REVISION
            .clone()
            .chain_update(path.len().to_le_bytes())
            .chain_update(path)
            .chain_update(owner.len().to_le_bytes())
            .chain_update(owner),
    )
}

/// Evict a permutation of the current slots, one step per miss. An ordered scan
/// just above capacity must not evict exactly the next passage on every lookup.
/// Slots before `cursor` have already been replaced in this sweep.
#[derive(Default)]
struct Store {
    slots: Vec<Key>,
    cursor: usize,
    rows: HashMap<Key, Arc<[f32]>>,
}

static STORE: LazyLock<Mutex<Store>> = LazyLock::new(Mutex::default);

impl Store {
    /// A lazy Fisher-Yates step uses the already mixed passage digest. No random
    /// state or per-request inventory is retained. Every old slot is replaceable
    /// in one full sweep, even after the author switches to another project.
    fn put(&mut self, key: Key, vector: Arc<[f32]>) {
        if let Some(existing) = self.rows.get_mut(&key) {
            *existing = vector;
            return;
        }
        if self.slots.len() < CAPACITY {
            self.slots.push(key);
        } else {
            let hash = u32::from_le_bytes([key[0], key[1], key[2], key[3]]) as usize;
            let victim = self.cursor + hash % (CAPACITY - self.cursor);
            self.slots.swap(self.cursor, victim);
            self.rows.remove(&self.slots[self.cursor]);
            self.slots[self.cursor] = key;
            self.cursor = (self.cursor + 1) % CAPACITY;
        }
        self.rows.insert(key, vector);
    }
}

/// Count hits as well as misses toward the admission window. A long ordered scan may read
/// every resident vector, but its tail cannot evict the prefix needed by the next query.
/// Each new query starts a fresh window, so a different project can still replace every slot.
fn admit(visited: usize) -> bool {
    visited <= CAPACITY
}

/// A verified owner may borrow an exact previously saved passage. The key covers
/// all encoder input bytes including any preceding sentence. Never store a miss.
pub(super) fn draft_namespace(
    source: &RankedSource,
    root: Option<&std::path::Path>,
) -> Option<Sha256> {
    if source.saved_root.is_some() || source.source.kind != "manuscript" || source.field != "body" {
        return None;
    }
    namespace_at(source, root?)
}

/// Return only model-compatible vectors. All navigation data comes from the current request.
pub(super) fn lookup(hash: &Sha256, text: &str, width: usize) -> Option<Arc<[f32]>> {
    let key = Key::from(hash.clone().chain_update(text.as_bytes()).finalize());
    STORE
        .lock()
        .ok()?
        .rows
        .get(&key)
        .cloned()
        .filter(|v| v.is_empty() || (v.len() == width && v.iter().all(|n| n.is_finite())))
}

/// Encode outside the lock. Empty vectors are valid for unrecognized passages.
/// With no namespace, encoding a miss is strictly transient.
pub(super) fn embedding(
    namespace: Option<&Sha256>,
    text: &str,
    width: usize,
    encode: &dyn Fn(&str) -> Vec<f32>,
    check: &dyn Fn() -> Result<(), String>,
    coverage: &mut SearchCoverage,
) -> Result<Arc<[f32]>, String> {
    let key =
        namespace.map(|hash| Key::from(hash.clone().chain_update(text.as_bytes()).finalize()));
    if let Some(key) = key {
        let cached = STORE.lock().ok().and_then(|store| store.rows.get(&key).cloned());
        if let Some(vector) =
            cached.filter(|v| v.is_empty() || (v.len() == width && v.iter().all(|n| n.is_finite())))
        {
            coverage.reused += 1;
            return Ok(vector);
        }
    }
    let vector: Arc<[f32]> = encode(text).into();
    if key.is_none() {
        coverage.draft_encoded += 1;
    }
    check()?;
    if let Some(key) = key {
        coverage.reindexed += 1;
        if admit(coverage.reused + coverage.reindexed)
            && (vector.is_empty() || vector.len() == width)
            && vector.len() <= 256
            && vector.iter().all(|n| n.is_finite())
        {
            if let Ok(mut store) = STORE.lock() {
                store.put(key, vector.clone());
            }
        }
    }
    Ok(vector)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A bad cached dimension or nonfinite value must be replaced from current source bytes.
    #[test]
    fn invalid_vector_is_recomputed_and_cancelled_encoding_is_not_retained() {
        let scope = Sha256::new().chain_update(b"corrupt-vector-fixture");
        let key = Key::from(scope.clone().chain_update(b"passage").finalize());
        let mut counts = SearchCoverage::default();
        for corrupt in [vec![1.0, 0.0], vec![f32::NAN]] {
            STORE.lock().unwrap().put(key, corrupt.into());
            let current =
                embedding(Some(&scope), "passage", 1, &|_| vec![1.0], &|| Ok(()), &mut counts)
                    .unwrap();
            assert_eq!(&*current, &[1.0]);
        }
        assert_eq!((counts.reindexed, counts.reused), (2, 0));
        assert!(embedding(
            Some(&scope),
            "cancelled",
            1,
            &|_| vec![1.0],
            &|| Err("cancelled".into()),
            &mut counts
        )
        .is_err());
        embedding(Some(&scope), "cancelled", 1, &|_| vec![1.0], &|| Ok(()), &mut counts).unwrap();
        assert_eq!((counts.reindexed, counts.reused), (3, 0));
    }

    /// Duplicate writers cannot grow the eviction queue or evict a newer vector early.
    #[test]
    fn cache_has_a_fixed_upper_bound() {
        let mut store = Store::default();
        for index in 0..=CAPACITY {
            let key = Key::from(Sha256::digest(index.to_le_bytes()));
            store.put(key, vec![1.0].into());
            store.put(key, vec![1.0].into());
        }
        assert_eq!(store.rows.len(), CAPACITY);
        assert_eq!(store.slots.len(), CAPACITY);
        assert_eq!(store.cursor, 1);
        assert!(store.slots.iter().all(|key| store.rows.contains_key(key)));
    }

    /// Reproduce repeated forward and backward requests over an unchanged ordered corpus.
    /// A local store avoids evicting entries in unrelated parallel integration tests.
    #[test]
    fn repeated_scans_above_capacity_keep_saved_vectors() {
        for count in
            [16_384, 20_001, 40_001, CAPACITY - 1, CAPACITY, CAPACITY + 1, 2 * CAPACITY + 1]
        {
            let keys: Vec<_> =
                (0..count).map(|i| Key::from(Sha256::digest(i.to_le_bytes()))).collect();
            let mut store = Store::default();
            for page in [1, 2, 1, 2, 3].into_iter().enumerate() {
                let mut hits = 0;
                for (position, &key) in keys.iter().enumerate() {
                    if store.rows.contains_key(&key) {
                        hits += 1;
                    } else if admit(position + 1) {
                        store.put(key, vec![1.0].into());
                    }
                }
                assert_eq!(store.rows.len(), count.min(CAPACITY));
                if page.0 > 0 {
                    let minimum = match count {
                        n if n <= CAPACITY => count,
                        n if n == CAPACITY + 1 => CAPACITY - 20,
                        _ => CAPACITY * 2 / 3,
                    };
                    assert!(hits >= minimum, "{count} passages, page {page:?}, {hits} hits");
                    assert_eq!(hits, count.min(CAPACITY));
                }
            }
        }
    }
}
