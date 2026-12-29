//! Keep large editable exports in ordered, independently importable groups without changing
//! the text or file names of individual chapters. The enclosing directory publishes atomically.
use super::{
    stage_bodies, stage_file, verify_members, Chunk, Chunks, Entry, Job, Manifest, Review,
};
use crate::services::import_export::intake::{PartsIndex, MAX_FILE, MAX_FILES, MAX_TOTAL};
use sha2::{Digest, Sha256};
use std::{collections::HashSet, fs, ops::Range, path::Path};

/// Keep numeric order when an ordinary file browser sorts names alphabetically.
fn folder(index: usize) -> String {
    format!("Part {:05}", index + 1)
}

/// Split only on Unicode boundaries and never between the two bytes of a CRLF.
fn chunks(path: &str, body: &str, job: &Job) -> Result<Chunks, String> {
    let mut files = Vec::new();
    let mut start = 0;
    let mut total = Sha256::new();
    while start < body.len() {
        job.check()?;
        let mut end = body.len().min(start + MAX_FILE);
        while !body.is_char_boundary(end)
            || body.as_bytes()[end - 1] == b'\r' && body.as_bytes().get(end) == Some(&b'\n')
        {
            end -= 1;
        }
        let bytes = &body.as_bytes()[start..end];
        total.update(bytes);
        let path = if files.is_empty() {
            path.into()
        } else {
            format!("{path}.chunk-{:04}.md", files.len() + 1)
        };
        files.push(Chunk {
            path,
            bytes: bytes.len(),
            sha256: format!("{:x}", Sha256::digest(bytes)),
        });
        start = end;
    }
    Ok(Chunks { sha256: format!("{:x}", total.finalize()), files })
}

/// Write, sync and verify each physical member before the complete logical item is reported.
pub(super) fn write_body(stage: &Path, entry: &Entry, body: &str, job: &Job) -> Result<(), String> {
    let Some(chunks) = &entry.chunks else {
        return stage_file(&stage.join(&entry.path), body.as_bytes());
    };
    let mut offset = 0;
    for file in &chunks.files {
        job.check()?;
        let end = offset + file.bytes;
        stage_file(&stage.join(&file.path), &body.as_bytes()[offset..end])?;
        offset = end;
    }
    job.check()
}

/// Count the package itself as one visit. Include inventory indentation, review warnings
/// and the displayed source path in the budget so valid packages leave room for review.
pub(super) fn plan(
    review: &mut Review,
    bodies: &[String],
    job: &Job,
) -> Result<Vec<Range<usize>>, String> {
    let mut groups = Vec::new();
    let mut start = 0;
    let mut manifest = 256;
    let mut total = 256;
    for (i, (entry, body)) in review.files.iter_mut().zip(bodies).enumerate() {
        job.check()?;
        // An entry gains four spaces per line in a pretty-printed manifest. Renumbering
        // within a part can only shorten the original global order field.
        if body.len() > MAX_FILE && body.len() < MAX_TOTAL {
            entry.chunks = Some(chunks(&entry.path, body, job)?);
        }
        let metadata = serde_json::to_vec_pretty(&*entry).map_err(|e| e.to_string())?.len() + 64;
        let cost = metadata + body.len() + review.target_path.len() + entry.path.len() + 512;
        let oversized = metadata + 256 > MAX_FILE || cost + 256 > MAX_TOTAL;
        let standalone = oversized || body.len() > MAX_FILE;
        if i > start
            && (i - start >= MAX_FILES - 1
                || manifest + metadata > MAX_FILE
                || total + cost > MAX_TOTAL
                || standalone)
        {
            groups.push(start..i);
            start = i;
            manifest = 256;
            total = 256;
        }
        manifest += metadata;
        total += cost;
        if standalone {
            if oversized {
                entry.chunks = None;
                review.warnings.push(format!("{} exceeds the total import budget. The copy preserves it intact. Split the source or reduce its metadata before reimport.", entry.title));
            } else {
                review.warnings.push(format!("{} exceeds 16 MiB. Its ordered Markdown chunks reassemble as one item when you import the package. Keep the chunks together and unchanged.", entry.title));
            }
            groups.push(start..i + 1);
            start = i + 1;
            manifest = 256;
            total = 256;
        }
    }
    if start < bodies.len() {
        groups.push(start..bodies.len());
    }
    if groups.len() > 1 {
        review.warnings.insert(0, format!("This export contains {} numbered folders. Import one Part folder at a time, in order.", groups.len()));
        for (index, range) in groups.iter().enumerate() {
            let prefix = folder(index);
            for entry in &mut review.files[range.clone()] {
                entry.path = format!("{prefix}/{}", entry.path);
                if let Some(chunks) = &mut entry.chunks {
                    for file in &mut chunks.files {
                        file.path = format!("{prefix}/{}", file.path);
                    }
                }
            }
        }
    }
    Ok(groups)
}

/// The preview uses paths relative to the export root. Each manifest uses its own folder
/// as the root and starts numbering at one, preserving the existing single-package format.
pub(super) fn write(
    stage: &Path,
    files: &[Entry],
    bodies: &[String],
    groups: &[Range<usize>],
    job: &Job,
) -> Result<(), String> {
    let multipart = groups.len() > 1;
    let mut expected = HashSet::new();
    for (index, range) in groups.iter().enumerate() {
        job.check()?;
        let dir = if multipart {
            let dir = stage.join(folder(index));
            fs::create_dir(&dir).map_err(|_| "Cannot create an editable part folder.")?;
            expected.insert(dir.clone());
            dir
        } else {
            stage.to_path_buf()
        };
        let manifest = part_manifest(files, range, index, multipart)?;
        let inventory = serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?;
        stage_bodies(&dir, &manifest.files, &bodies[range.clone()], job)?;
        stage_file(&dir.join("manifest.json"), &inventory)?;
        verify_members(&dir, &manifest, job)?;
    }
    if multipart {
        // The root marker prevents a folder import from processing only the first parts.
        let marker = PartsIndex {
            format: "storywriter-editable-parts".into(),
            version: 1,
            parts: groups.len(),
        };
        let path = stage.join("manifest.json");
        stage_file(&path, &serde_json::to_vec_pretty(&marker).map_err(|e| e.to_string())?)?;
        expected.insert(path);
        for file in fs::read_dir(stage).map_err(|_| "Cannot check the export folder.")? {
            let file = file.map_err(|_| "Cannot check an exported part.")?;
            if !expected.remove(&file.path()) {
                return Err("Unexpected item in the export folder.".into());
            }
            super::regular(&file.path(), file.file_name() != "manifest.json")?;
        }
        if !expected.is_empty() {
            return Err("Incomplete editable export.".into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::{
        import_export::intake, project_store::project_lifecycle::create_project,
    };

    /// Global sequence numbers belong to the preview, local sequence numbers to each manifest.
    fn inventory(count: usize) -> Review {
        Review {
            token: String::new(),
            warnings: vec![],
            target_path: "/export".into(),
            files: (1..=count)
                .map(|i| Entry {
                    chunks: None,
                    path: format!("manuscripts/{i}.md"),
                    kind: "manuscript".into(),
                    title: format!("Chapter {i}"),
                    item_id: i.to_string(),
                    story_id: Some("story-main".into()),
                    summary: None,
                    order: i,
                })
                .collect(),
        }
    }

    /// Account for the manifest visit, even when every manuscript file is very small.
    #[test]
    fn cap_and_oversize_members_are_isolated() {
        let mut review = inventory(MAX_FILES);
        let job = Job::default();
        let groups = plan(&mut review, &vec![String::new(); MAX_FILES], &job).unwrap();
        assert_eq!(groups, [0..1999, 1999..2000]);
        assert_eq!(review.files[1999].path, "Part 00002/manuscripts/2000.md");
        let mut review = inventory(3);
        let bodies = vec!["one".into(), "x".repeat(MAX_FILE + 1), "three".into()];
        assert_eq!(plan(&mut review, &bodies, &job).unwrap(), [0..1, 1..2, 2..3]);
        assert!(review.warnings.iter().any(|warning| warning.contains("Chapter 2 exceeds")));
        assert_eq!(bodies[1].len(), MAX_FILE + 1);
        let pieces = &review.files[1].chunks.as_ref().unwrap().files;
        assert_eq!(pieces.iter().map(|f| f.bytes).collect::<Vec<_>>(), [MAX_FILE, 1]);
        assert!(pieces.iter().all(|p| p.path.starts_with("Part 00002/")));
    }

    /// A multibyte scalar may span the nominal boundary. Cancellation must prevent
    /// the first physical write, even when the inventory has already been prepared.
    #[test]
    fn chunk_boundaries_preserve_scalars_and_respect_cancellation() {
        let mut review = inventory(1);
        let job = Job::default();
        let bodies = [format!("{}🌊", "x".repeat(MAX_FILE - 2))];
        plan(&mut review, &bodies, &job).unwrap();
        let entry = &review.files[0];
        let pieces = &entry.chunks.as_ref().unwrap().files;
        assert_eq!(pieces[0].bytes, MAX_FILE - 2);
        assert_eq!(pieces[1].bytes, 4);
        let temp = tempfile::tempdir().unwrap();
        fs::create_dir(temp.path().join("manuscripts")).unwrap();
        job.stopped.store(true, std::sync::atomic::Ordering::Release);
        let error = write_body(temp.path(), entry, &bodies[0], &job).unwrap_err();
        assert!(error.contains("cancelled"));
        assert!(!temp.path().join(&entry.path).exists());
    }

    /// A multipart root cannot accidentally yield a partial import. Each numbered folder
    /// must work in the normal intake path with exact headings, whitespace and Unicode.
    #[test]
    fn independent_manifests_round_trip_in_order() -> Result<(), String> {
        let parent = tempfile::tempdir().unwrap();
        let target = create_project(parent.path(), "Reader")?;
        let stage = parent.path().join("export");
        fs::create_dir(&stage).unwrap();
        let job = Job::default();
        let mut review = inventory(3);
        let mut bodies = vec!["a".repeat(MAX_FILE), "b".repeat(MAX_FILE), "c".repeat(MAX_FILE)];
        let groups = plan(&mut review, &bodies, &job)?;
        assert_eq!(groups, [0..2, 2..3]);
        assert!(review.files.iter().all(|entry| entry.chunks.is_none()));
        // Exercise the same layout without flushing 48 MiB to disk on each test run.
        bodies = vec!["# Text\r\n".into(), "Second 😀  ".into(), "Third\n".into()];
        write(&stage, &review.files, &bodies, &groups, &job)?;
        let inspect = |path: &Path| {
            intake::review(
                intake::Request {
                    project_path: target.path.clone(),
                    project_id: target.id.to_string(),
                    resolved_root: fs::canonicalize(&target.path)
                        .unwrap()
                        .to_string_lossy()
                        .into_owned(),
                    source_paths: vec![path.to_string_lossy().into_owned()],
                    import_as: "manuscript".into(),
                    target_story_id: Some("story-main".into()),
                    world_category_id: None,
                    split: "file".into(),
                    level: 1,
                    delimiter: String::new(),
                },
                &job,
            )
        };
        let root = inspect(&stage)?;
        assert!(root.items.is_empty());
        assert!(root.skipped[0].reason.contains("one numbered Part"));
        for (index, range) in groups.into_iter().enumerate() {
            let part = inspect(&stage.join(folder(index)))?;
            assert!(part.skipped.is_empty());
            assert_eq!(part.items.len(), range.len());
            for (item, i) in part.items.iter().zip(range) {
                assert_eq!(item.title, review.files[i].title);
                assert_eq!(item.body, bodies[i]);
                assert!(stage.join(&review.files[i].path).is_file());
            }
        }
        Ok(())
    }
}

/// Both publication and crash recovery use precisely the same relative names and manifest bytes.
fn part_manifest(
    files: &[Entry],
    range: &Range<usize>,
    index: usize,
    multipart: bool,
) -> Result<Manifest, String> {
    let mut entries = files[range.clone()].to_vec();
    if multipart {
        let name = folder(index);
        let prefix = format!("{name}/");
        for (i, entry) in entries.iter_mut().enumerate() {
            entry.path = entry.path.strip_prefix(&prefix).ok_or("Inconsistent part path.")?.into();
            if let Some(chunks) = &mut entry.chunks {
                for file in &mut chunks.files {
                    file.path =
                        file.path.strip_prefix(&prefix).ok_or("Inconsistent chunk path.")?.into();
                }
            }
            entry.order = i + 1;
        }
    }
    let version = if entries.iter().any(|entry| entry.chunks.is_some()) { 2 } else { 1 };
    let manifest = Manifest { format: "storywriter-editable".into(), version, files: entries };
    Ok(manifest)
}

/// Only allow removal of the byte-for-byte files intended for this private stage.
pub(super) fn fingerprints(
    files: &[Entry],
    bodies: &[String],
    groups: &[Range<usize>],
    job: &Job,
) -> Result<std::collections::BTreeMap<std::path::PathBuf, String>, String> {
    let mut hashes = std::collections::BTreeMap::new();
    for (file, body) in files.iter().zip(bodies) {
        job.check()?;
        if let Some(chunks) = &file.chunks {
            for chunk in &chunks.files {
                hashes.insert(chunk.path.clone().into(), chunk.sha256.clone());
            }
        } else {
            hashes
                .insert(file.path.clone().into(), format!("{:x}", Sha256::digest(body.as_bytes())));
        }
    }
    let multi = groups.len() > 1;
    for (index, range) in groups.iter().enumerate() {
        let manifest = part_manifest(files, range, index, multi)?;
        let path =
            if multi { format!("{}/manifest.json", folder(index)) } else { "manifest.json".into() };
        hashes.insert(
            path.into(),
            format!(
                "{:x}",
                Sha256::digest(serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?)
            ),
        );
    }
    if multi {
        let marker = PartsIndex {
            format: "storywriter-editable-parts".into(),
            version: 1,
            parts: groups.len(),
        };
        hashes.insert(
            "manifest.json".into(),
            format!(
                "{:x}",
                Sha256::digest(serde_json::to_vec_pretty(&marker).map_err(|e| e.to_string())?)
            ),
        );
    }
    Ok(hashes)
}
