//! Deterministic synthetic encoder checks and an explicitly ignored local installation probe.
use super::*;

/// Encode a tiny vocabulary without requiring the publisher's model or a network.
fn fixture() -> Model {
    let words = ["[PAD]", "[UNK]", "cafe", "walk", "##ing", "!", "中", "##s", "walks", "##er"];
    let vocab = words.iter().enumerate().map(|(i, w)| (w.to_string(), i)).collect();
    let mut vectors = vec![0.0; WIDTH * words.len()];
    for i in 0..words.len() {
        vectors[WIDTH * i + i] = 1.0;
    }
    Model { vocab, vectors }
}

/// Preserve greedy segmentation while ignoring unknown words and implicit boundary tokens.
#[test]
fn wordpiece_and_bert_normalization() {
    let model = fixture();
    let mut ids = Vec::new();
    tokenizer::for_each_id(
        "CAFÉ\twalking!中walks walk💬 ca\u{0000}fe [UNK] walker",
        &model.vocab,
        |i| ids.push(i),
    );
    assert_eq!(ids, [2, 3, 4, 5, 6, 8, 2, 3, 9]);
    assert!(model.encode("💬 [UNK] unknown").is_empty());
    assert!(model.encode(&format!("walk{}", "s".repeat(97))).is_empty());
    let result = model.encode("walk WALK cafe");
    assert_eq!(result.len(), WIDTH);
    assert!((result[3] - 2.0 * result[2]).abs() < 1e-6);
    assert!((result.iter().map(|v| v * v).sum::<f32>() - 1.0).abs() < 1e-6);
}

/// Reject malformed dimensions, truncated tensors, duplicate rows and invalid numeric values.
#[test]
fn invalid_matrix_or_token_indices_cannot_reach_lookup() {
    let header = serde_json::json!({"embeddings":{"dtype":"F32","shape":[1,WIDTH],"data_offsets":[0,WIDTH * 4]}}).to_string();
    let mut bytes = (header.len() as u64).to_le_bytes().to_vec();
    bytes.extend(header.as_bytes());
    assert!(matrix(&bytes, 1).is_err());
    bytes.extend([0; WIDTH * 4]);
    assert_eq!(matrix(&bytes, 1).unwrap().len(), WIDTH);
    assert!(matrix(&bytes, 2).is_err());
    let offset = bytes.len() - 4;
    bytes[offset..].copy_from_slice(&f32::NAN.to_le_bytes());
    assert!(matrix(&bytes, 1).is_err());
    let bad = serde_json::json!({"model":{"vocab":{"[UNK]":1,"a":1},"max_input_chars_per_word":100,"continuing_subword_prefix":"##"}});
    assert!(tokenizer::vocabulary(&serde_json::to_vec(&bad).unwrap(), 2).is_err());
}

/// Equal-length changes, partial downloads and absent files have distinct, safe failure paths.
#[test]
fn checked_file_never_accepts_a_damaged_payload() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("test");
    let artifact = Artifact { bytes: 3, sha256: format!("{:x}", Sha256::digest(b"abc")) };
    assert_eq!(artifact.read(&path).unwrap_err(), INSTALL);
    for data in ["ab", "abd", "abcd"] {
        fs::write(&path, data).unwrap();
        assert_eq!(artifact.read(&path).unwrap_err(), INVALID);
    }
    fs::write(&path, b"abc").unwrap();
    assert_eq!(artifact.read(&path).unwrap(), b"abc");
}

/// Opt-in operator check using only synthetic examples and locally installed, verified weights.
#[test]
#[ignore = "requires STORYWRITER_TEST_SEMANTIC_MODEL=1 and the separate local model installation"]
fn installed_model_probe() {
    let model = load().unwrap();
    assert!(std::ptr::eq(model, load().unwrap()));
    for (query, match_text, unrelated) in [
        (
            "doctor treating a patient",
            "A physician cared for the sick woman in hospital.",
            "The baker prepared bread for the village.",
        ),
        (
            "a sinking ship",
            "The boat disappeared beneath the waves.",
            "A painter mixed colors in her studio.",
        ),
        ("the queen's death", "The monarch died in the palace.", "A child played with a puppy."),
    ] {
        let embedding = model.encode(query);
        assert_eq!(embedding.len(), WIDTH);
        let score =
            |text| model.encode(text).iter().zip(&embedding).map(|(x, y)| x * y).sum::<f32>();
        let related = score(match_text);
        let other = score(unrelated);
        eprintln!("{query}: related {related:.3}, unrelated {other:.3}");
        assert!(related > other);
    }
}
