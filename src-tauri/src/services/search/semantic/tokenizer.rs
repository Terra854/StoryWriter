//! The pinned BERT normalizer and greedy WordPiece tokenizer, without generated CLS/SEP
//! tokens. Unknown words are dropped as a whole, including any matching initial pieces.
use super::INVALID;
use regex::Regex;
use serde::Deserialize;
use std::{collections::HashMap, sync::LazyLock};
use unicode_normalization::UnicodeNormalization;

/// Read just the publisher's token-to-row mapping and checked segmentation settings.
#[derive(Deserialize)]
struct Tokenizer {
    model: WordPiece,
}

/// The compiler pins the full JSON checksum, including the BERT normalization flags.
#[derive(Deserialize)]
struct WordPiece {
    vocab: HashMap<String, usize>,
    max_input_chars_per_word: usize,
    continuing_subword_prefix: String,
}

/// Every row index must be in range before the table can be shared with search workers.
pub(super) fn vocabulary(bytes: &[u8], rows: usize) -> Result<HashMap<String, usize>, String> {
    let Tokenizer { model } = serde_json::from_slice(bytes).map_err(|_| INVALID)?;
    let mut used = vec![false; rows];
    if model.max_input_chars_per_word != 100
        || model.continuing_subword_prefix != "##"
        || model.vocab.len() != rows
        || model.vocab.get("[UNK]") != Some(&1)
        || model.vocab.values().any(|&i| i >= rows || std::mem::replace(&mut used[i], true))
    {
        return Err(INVALID.into());
    }
    Ok(model.vocab)
}

/// Find the longest known prefix at each Unicode character boundary. A token containing
/// even one unknown suffix contributes no partial word to the sentence vector.
fn pieces(word: &str, vocab: &HashMap<String, usize>, emit: &mut impl FnMut(usize)) {
    if word.is_empty() || word.chars().take(101).count() > 100 {
        return;
    }
    if let Some(&id) = vocab.get(word) {
        emit(id);
        return;
    }
    let mut ids = [0; 100];
    let mut count = 0;
    let mut rest = word;
    let mut continuation = String::with_capacity(word.len() + 2);
    while !rest.is_empty() {
        let prefix = if count == 0 { "" } else { "##" };
        continuation.clear();
        continuation.push_str(prefix);
        continuation.push_str(rest);
        let mut candidate = continuation.as_str();
        loop {
            if candidate.len() <= prefix.len() {
                return;
            }
            if let Some(&id) = vocab.get(candidate) {
                ids[count] = id;
                count += 1;
                rest = &rest[candidate.len() - prefix.len()..];
                break;
            }
            let Some((boundary, _)) = candidate.char_indices().next_back() else { return };
            candidate = &candidate[..boundary];
        }
    }
    for &id in &ids[..count] {
        emit(id);
    }
}

/// BERT separates ideographs and punctuation. Unicode control and nonspacing marks
/// are removed during cleaning and accent stripping, except ordinary line whitespace.
fn tokenize_chunk(text: &str, vocab: &HashMap<String, usize>, emit: &mut impl FnMut(usize)) {
    static STRIP: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\p{C}\p{Mn}]").unwrap());
    static PUNCT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\p{P}").unwrap());
    let mut word = String::new();
    for ch in text.nfd() {
        let mut bytes = [0u8; 4];
        let current = ch.encode_utf8(&mut bytes);
        let control = if ch.is_ascii() { ch.is_control() } else { STRIP.is_match(current) };
        if ch == '\u{fffd}' || (control && !matches!(ch, '\t' | '\r' | '\n')) {
            continue;
        }
        let separate = ch.is_ascii_punctuation()
            || (!ch.is_ascii()
                && (PUNCT.is_match(current)
                    || matches!(ch as u32,
            0x4e00..=0x9fff | 0x3400..=0x4dbf | 0x20000..=0x2a6df |
            0x2a700..=0x2b73f | 0x2b740..=0x2b81f | 0x2b920..=0x2ceaf |
            0xf900..=0xfaff | 0x2f800..=0x2fa1f)));
        if ch.is_whitespace() || separate {
            pieces(&word, vocab, emit);
            word.clear();
            if separate {
                pieces(current, vocab, emit);
            }
        } else if word.len() <= 400 {
            // Retain enough of a very long run to reject it as one unknown word.
            word.extend(ch.to_lowercase());
        }
    }
    pieces(&word, vocab, emit);
}

/// Honor literal special tokens before normalization. Do not insert any boundary tokens.
pub(super) fn for_each_id(text: &str, vocab: &HashMap<String, usize>, mut emit: impl FnMut(usize)) {
    static SPECIAL: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\[(?:UNK|PAD|CLS|SEP|MASK)\]").unwrap());
    let mut start = 0;
    for marker in SPECIAL.find_iter(text) {
        tokenize_chunk(&text[start..marker.start()], vocab, &mut emit);
        if let Some(&id) = vocab.get(marker.as_str()).filter(|&&id| id != 1) {
            emit(id);
        }
        start = marker.end();
    }
    tokenize_chunk(&text[start..], vocab, &mut emit);
}
