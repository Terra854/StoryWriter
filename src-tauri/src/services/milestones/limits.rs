//! Work budgets apply to each locked operation. Page history independently of manuscript size
//! and keep inspection possible even when the line diff would need too many tokens.
use super::{Chapter, Request};
use serde::{de, Serialize};
use std::{
    fmt, fs,
    io::{self, Read, Write},
    path::Path,
};

pub(super) const STORY_BYTES: u64 = 32 * 1024 * 1024;
pub(super) const CHAPTER_BYTES: u64 = 4 * 1024 * 1024;
pub(super) const DESCRIPTOR_BYTES: u64 = 1024 * 1024;
pub(super) const FILE_BYTES: u64 = 64 * 1024 * 1024;
pub(super) const MAX_CHAPTERS: usize = 10_000;
pub(super) const DIRECTORY_ENTRIES: usize = 32_768;
pub(super) const PAGE_FILES: usize = 128;
pub(super) const STORY_LIMIT: &str = "Milestones support 10,000 chapters and 32 MiB of saved chapter text and metadata per story, with 4 MiB per chapter text and 1 MiB per descriptor.";
pub(super) const FILE_LIMIT: &str = "The encoded milestone exceeds the 64 MiB file limit.";
pub(super) const DIRECTORY_LIMIT: &str = "The milestone or manuscript folder exceeds the limit of 32,768 entries. No files were changed.";

/// Use only internally constructed relative paths. Check the size before allocation and prevent
/// a concurrent writer from expanding an already-open input past its approved size.
pub(super) fn bounded_text(
    request: &Request,
    relative: &str,
    limit: u64,
    message: &str,
) -> Result<String, String> {
    let path = request.project_path.join(relative);
    if path.canonicalize().ok() != Some(request.resolved_root.join(relative)) {
        return Err("Cannot verify milestone source path.".into());
    }
    let metadata = fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
    if !metadata.is_file() || metadata.len() > limit {
        return Err(message.into());
    }
    let mut text = String::new();
    fs::File::open(path)
        .and_then(|file| file.take(metadata.len() + 1).read_to_string(&mut text))
        .map_err(|e| e.to_string())?;
    if text.len() as u64 != metadata.len() {
        return Err(super::STALE.into());
    }
    Ok(text)
}

/// Escaping some control characters expands plain Markdown sixfold. Stop while encoding, before
/// publishing an unreadable snapshot or allocating its entire expanded representation.
pub(super) fn encode(value: &impl Serialize) -> Result<Vec<u8>, String> {
    struct Buffer(Vec<u8>);
    impl Write for Buffer {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if self.0.len() + bytes.len() > FILE_BYTES as usize {
                return Err(io::Error::other(FILE_LIMIT));
            }
            self.0.extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let mut writer = Buffer(Vec::new());
    serde_json::to_writer(&mut writer, value).map_err(|e| e.to_string())?;
    Ok(writer.0)
}

/// Enforce the count during decoding so a file of tiny chapter records cannot allocate an
/// unbounded vector before the integrity check. Read one extra element only to reject overflow.
pub(super) fn chapters<'de, D: de::Deserializer<'de>>(d: D) -> Result<Vec<Chapter>, D::Error> {
    struct Chapters;
    impl<'de> de::Visitor<'de> for Chapters {
        type Value = Vec<Chapter>;
        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("saved chapters")
        }
        fn visit_seq<A: de::SeqAccess<'de>>(self, mut seq: A) -> Result<Vec<Chapter>, A::Error> {
            let mut chapters = Vec::new();
            while let Some(c) = seq.next_element::<Chapter>()? {
                if chapters.len() == MAX_CHAPTERS || c.content.len() as u64 > CHAPTER_BYTES {
                    return Err(de::Error::custom(STORY_LIMIT));
                }
                chapters.push(c);
            }
            Ok(chapters)
        }
    }
    d.deserialize_seq(Chapters)
}

/// Cap both raw bytes and line tokens. Newline-only inputs have tiny lines but large token arrays.
pub(super) fn allow_diff(before: &str, after: &str) -> bool {
    before.len() + after.len() <= 2 * 1024 * 1024
        && before.lines().chain(after.lines()).take(50_001).count() <= 50_000
}

/// A new checkpoint must leave the directory enumerable on the next list, even at the limit.
pub(super) fn room_for_capture(folder: &Path) -> Result<(), String> {
    if fs::read_dir(folder).map_err(|e| e.to_string())?.take(DIRECTORY_ENTRIES).count()
        == DIRECTORY_ENTRIES
    {
        return Err(DIRECTORY_LIMIT.into());
    }
    Ok(())
}
