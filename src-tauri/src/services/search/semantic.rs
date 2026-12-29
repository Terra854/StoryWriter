//! Local, opt-in static embeddings. Saved passage reuse is isolated in the retrieval layer.
#[cfg(test)]
mod tests;
mod tokenizer;

use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    env, fs,
    io::Read,
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock},
};

/// The installer and reader share an immutable publisher revision and per-file hashes.
const PIN: &str = include_str!("semantic/artifacts.json");
const WIDTH: usize = 256;
const ROWS: usize = 29_528;
const INSTALL: &str = "Install the offline semantic model with node scripts/install-semantic-model.mjs --install or use word search.";
const INVALID: &str = "The offline semantic model failed verification. Check the local installation or use word search.";

/// Only the data files used by the encoder need to be present at runtime.
#[derive(Deserialize)]
struct Inventory {
    revision: String,
    files: HashMap<String, Artifact>,
}

/// Read a bounded payload and verify its digest before interpreting any binary or JSON data.
#[derive(Deserialize)]
struct Artifact {
    bytes: usize,
    sha256: String,
}

impl Artifact {
    /// Refuse a swapped file, Git LFS pointer, partial download or unexpected revision.
    fn read(&self, path: &Path) -> Result<Vec<u8>, String> {
        let meta = fs::symlink_metadata(path).map_err(|_| INSTALL)?;
        if !meta.is_file() || meta.len() != self.bytes as u64 {
            return Err(INVALID.into());
        }
        let mut bytes = Vec::with_capacity(self.bytes);
        fs::File::open(path)
            .and_then(|file| file.take(self.bytes as u64 + 1).read_to_end(&mut bytes))
            .map_err(|_| INVALID)?;
        if bytes.len() != self.bytes || format!("{:x}", Sha256::digest(&bytes)) != self.sha256 {
            return Err(INVALID.into());
        }
        Ok(bytes)
    }
}

/// Match scripts/install-semantic-model.mjs without resolving paths against an open project.
fn directory(revision: &str) -> Result<PathBuf, String> {
    let path = if let Some(custom) = env::var_os("STORYWRITER_SEMANTIC_MODEL_DIR") {
        PathBuf::from(custom)
    } else {
        #[cfg(windows)]
        let base = PathBuf::from(env::var_os("LOCALAPPDATA").ok_or(INSTALL)?);
        #[cfg(not(windows))]
        let base = PathBuf::from(env::var_os("HOME").ok_or(INSTALL)?).join(".local/share");
        base.join("StoryWriter/models/potion-base-8M").join(revision)
    };
    let raw = path.to_string_lossy();
    if !path.is_absolute() || raw.starts_with(r"\\") || raw.starts_with("//") {
        return Err(INSTALL.into());
    }
    Ok(path)
}

/// Parse only the publisher's single, contiguous little-endian F32 matrix. The digest
/// has already been checked. No dynamic model code or general graph runtime is loaded.
fn matrix(bytes: &[u8], rows: usize) -> Result<Vec<f32>, String> {
    let length =
        u64::from_le_bytes(bytes.get(..8).ok_or(INVALID)?.try_into().map_err(|_| INVALID)?);
    if length > 4096 {
        return Err(INVALID.into());
    }
    let offset = 8 + length as usize;
    let header: serde_json::Value =
        serde_json::from_slice(bytes.get(8..offset).ok_or(INVALID)?).map_err(|_| INVALID)?;
    let tensor = &header["embeddings"];
    let data = &bytes[offset..];
    if tensor["dtype"] != "F32"
        || tensor["shape"] != serde_json::json!([rows, WIDTH])
        || tensor["data_offsets"] != serde_json::json!([0, data.len()])
        || data.len() != rows * WIDTH * 4
    {
        return Err(INVALID.into());
    }
    let vectors: Vec<_> =
        data.chunks_exact(4).map(|p| f32::from_le_bytes([p[0], p[1], p[2], p[3]])).collect();
    if vectors.iter().any(|v| !v.is_finite()) {
        return Err(INVALID.into());
    }
    Ok(vectors)
}

/// Rows are in the exact token ID order of the publisher's WordPiece vocabulary.
pub(crate) struct Model {
    vocab: HashMap<String, usize>,
    vectors: Vec<f32>,
}

/// Reuse successful loads while allowing a retry after the operator installs the files.
pub(crate) fn load() -> Result<&'static Model, String> {
    static MODEL: OnceLock<Model> = OnceLock::new();
    static LOADING: Mutex<()> = Mutex::new(());
    if let Some(model) = MODEL.get() {
        return Ok(model);
    }
    // A test runner must never read an installed model without explicit operator opt-in.
    if cfg!(test) && env::var("STORYWRITER_TEST_SEMANTIC_MODEL").as_deref() != Ok("1") {
        return Err(INSTALL.into());
    }
    let _guard = LOADING.lock().map_err(|_| INVALID)?;
    if let Some(model) = MODEL.get() {
        return Ok(model);
    }
    let pin: Inventory = serde_json::from_str(PIN).map_err(|_| INVALID)?;
    let root = directory(&pin.revision)?;
    let read = |name: &str| pin.files.get(name).ok_or(INVALID)?.read(&root.join(name));
    let vocab = tokenizer::vocabulary(&read("tokenizer.json")?, ROWS)?;
    let vectors = matrix(&read("model.safetensors")?, ROWS)?;
    Ok(MODEL.get_or_init(|| Model { vocab, vectors }))
}

impl Model {
    /// Sum recognized token vectors and normalize the mean for cosine search.
    pub(crate) fn encode(&self, text: &str) -> Vec<f32> {
        let mut result = vec![0f32; WIDTH];
        tokenizer::for_each_id(text, &self.vocab, |row| {
            for (value, weight) in result.iter_mut().zip(&self.vectors[row * WIDTH..]) {
                *value += weight;
            }
        });
        // Averaging first would multiply all coordinates by the same positive constant.
        // It cancels during L2 normalization. Unknown-only inputs carry no evidence.
        let norm = result.iter().map(|v| v * v).sum::<f32>().sqrt();
        if !norm.is_finite() || norm == 0.0 {
            return vec![];
        }
        for value in &mut result {
            *value /= norm;
        }
        result
    }
}
