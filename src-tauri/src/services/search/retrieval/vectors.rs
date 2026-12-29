//! Bounded, process-local reuse of saved vectors. Retain no text, paths, queries or permissions.
use super::RankedSource;
use crate::models::search_result::SearchCoverage;
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, VecDeque},
    sync::{Arc, LazyLock, Mutex},
};

/// At most 16 MiB of 256-wide floats plus fixed-size digests and container overhead.
const CAPACITY: usize = 16_384;
type Key = [u8; 32];

/// Both model and tokenizer hashes are pinned by the artifact manifest. Bump the
/// algorithm revision when tokenization, pooling or passage segmentation changes.
static REVISION: LazyLock<Sha256> = LazyLock::new(|| {
    Sha256::new()
        .chain_update(b"storywriter:wordpiece-mean:bounded-sentences:v1")
        .chain_update(include_bytes!("../semantic/artifacts.json"))
});

/// A field namespace is ephemeral. Only the final passage digest enters the cache.
pub(super) fn namespace(source: &RankedSource) -> Option<Sha256> {
    let path = source.saved_root.as_ref()?.as_os_str().as_encoded_bytes();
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

/// Immutable vectors can be scored after dropping the lock. FIFO keeps eviction
/// constant-time and bounds the queue even when many requests reuse a hot passage.
#[derive(Default)]
struct Store {
    order: VecDeque<Key>,
    rows: HashMap<Key, Arc<[f32]>>,
}

static STORE: LazyLock<Mutex<Store>> = LazyLock::new(Mutex::default);

impl Store {
    /// Concurrent misses may compute the same embedding. Never queue duplicate slots.
    fn put(&mut self, key: Key, vector: Arc<[f32]>) {
        if self.rows.insert(key, vector).is_none() {
            self.order.push_back(key);
            if self.order.len() > CAPACITY {
                if let Some(oldest) = self.order.pop_front() {
                    self.rows.remove(&oldest);
                }
            }
        }
    }
}

/// Encode outside the lock. Empty vectors are valid for unrecognized passages.
/// Private overlays bypass even the lookup, including when equal to saved content.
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
    check()?;
    if let Some(key) = key {
        coverage.reindexed += 1;
        if (vector.is_empty() || vector.len() == width)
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
        assert_eq!(store.order.len(), CAPACITY);
        assert!(!store.rows.contains_key(&Key::from(Sha256::digest(0usize.to_le_bytes()))));
    }
}
