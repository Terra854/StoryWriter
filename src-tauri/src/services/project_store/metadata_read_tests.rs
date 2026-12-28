//! Regression checks and an opt-in timing comparison for workspace metadata scans.
use super::*;
use crate::models::{manuscript_document::ManuscriptDocument, world_entry::WorldEntry};
use crate::services::project_store::project_lifecycle::{create_project, read_workspace};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Use equal display names so sorting by label alone cannot hide a nondeterministic tie.
fn entries(folder: &Path, count: usize) {
    for index in (0..count).rev() {
        let id = format!("island-{index:04}");
        let value = WorldEntry {
            id: id.clone(),
            project_id: "project".into(),
            category_id: "places".into(),
            name: "Island".into(),
            aliases: vec!["Isle".into()],
            status: "draft".into(),
            summary: "A patch of rock.".into(),
            notes_path: format!("world/entries/{id}.md"),
            pinned: false,
        };
        fs::write(folder.join(format!("{id}.json")), serde_json::to_vec(&value).unwrap()).unwrap();
        fs::write(folder.join(format!("{id}.md")), "An offline note.").unwrap();
    }
}

/// A slow early record cannot change order, and the scan must keep its old error policy.
#[test]
fn workspace_retains_display_order_and_error_handling() {
    let temp = tempfile::tempdir().unwrap();
    let root = PathBuf::from(create_project(temp.path(), "Island").unwrap().path);
    let folder = root.join("world/entries");
    entries(&folder, 64);
    fs::write(folder.join("corrupt.json"), "{broken").unwrap();
    let workspace = read_workspace(&root).unwrap();
    assert_eq!(workspace.world_entries.len(), 64);
    for (i, entry) in workspace.world_entries.iter().enumerate() {
        assert_eq!(entry.id, format!("island-{i:04}"));
    }
    let chapters = root.join("stories/story-main/manuscript");
    let base: ManuscriptDocument = read_json(chapters.join("chapter-1.json")).unwrap();
    for i in 2..=64 {
        let mut item = base.clone();
        item.id = format!("chapter-{i}");
        item.display_order = i;
        fs::write(chapters.join(format!("{}.json", item.id)), serde_json::to_vec(&item).unwrap())
            .unwrap();
    }
    let loaded = read_workspace(&root).unwrap();
    assert_eq!(loaded.documents.len(), 64);
    assert_eq!(loaded.documents[63].id, "chapter-64");
    fs::write(chapters.join("chapter-2.json"), "{broken").unwrap();
    assert!(read_workspace(&root).is_err());
}

/// No worker can outrun the consumer by more than one record. In particular, an early
/// cancellation must neither drain the whole folder nor leave blocked senders behind.
#[test]
fn cancelled_scan_joins_workers_and_bounds_outstanding_reads() {
    let paths: Vec<_> = (0..100).map(|i| PathBuf::from(i.to_string())).collect();
    let read_count = AtomicUsize::new(0);
    let check = || {
        if read_count.load(Ordering::SeqCst) > 0 {
            Err("stopped".into())
        } else {
            Ok(())
        }
    };
    let result = read_in_order(&paths, &check, |path| {
        read_count.fetch_add(1, Ordering::SeqCst);
        Ok(Some(path.to_path_buf()))
    });
    assert_eq!(result.unwrap_err(), "stopped");
    assert!((1..=READERS + 1).contains(&read_count.load(Ordering::SeqCst)));
}

/// Compare the former serial enumeration with the bounded native scan on fresh, disjoint
/// folders, then reread each one. Report timings without imposing machine-specific thresholds.
#[test]
#[ignore = "local timing probe with 1,000 synthetic JSON and Markdown pairs per trial"]
fn measure_metadata_scans() {
    for parallel in [false, true, true, false, false, true] {
        let temp = tempfile::tempdir().unwrap();
        let folder = temp.path();
        entries(folder, 1000);
        let mut elapsed = Vec::new();
        for _ in 0..4 {
            let start = std::time::Instant::now();
            let mut rows = if parallel {
                read_metadata_folder(folder, &|| Ok(()), |path| {
                    Ok(read_json::<WorldEntry>(path).ok())
                })
                .unwrap()
            } else {
                fs::read_dir(folder)
                    .unwrap()
                    .map(|file| file.unwrap().path())
                    .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
                    .filter_map(|path| read_json::<WorldEntry>(path).ok())
                    .collect()
            };
            elapsed.push(start.elapsed().as_micros());
            rows.sort_by(|a, b| a.id.cmp(&b.id));
            assert_eq!(rows.len(), 1000);
            assert!(rows.iter().enumerate().all(|(i, row)| row.id == format!("island-{i:04}")));
        }
        eprintln!("parallel={parallel}, first then repeats (us): {elapsed:?}");
    }
}
