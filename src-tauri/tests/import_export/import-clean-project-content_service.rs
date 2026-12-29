// Exercises Import Clean Project Content service behavior below the Tauri command layer.
use std::fs;

use storytelling_ai_canvas_lib::models::import_export::ImportCleanProjectContentRequest;
use storytelling_ai_canvas_lib::models::world_store_edit_world_entries::ReadWorldEntryRequest;
use storytelling_ai_canvas_lib::services::import_export::project_content::import_clean_project_content;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::world_store::edit_world_entries::read_world_entry;

/// Checks that service imports clean markdown as manuscript chapters.
#[test]
fn service_imports_clean_markdown_as_manuscript_chapters() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Import Project").expect("create");
    let source_dir = tempfile::tempdir().expect("source");
    let source_path = source_dir.path().join("glass-bridge.md");
    fs::write(&source_path, "# Glass Bridge\n\nMara crossed the glass bridge before dawn.")
        .expect("write source");

    let result = import_clean_project_content(ImportCleanProjectContentRequest {
        project_path: project.path.clone(),
        source_paths: vec![source_path.to_string_lossy().to_string()],
        import_as: "manuscript".to_string(),
        target_story_id: Some("story-main".to_string()),
        world_category_id: None,
    })
    .expect("import");

    assert_eq!(result.imported_items.len(), 1);
    let imported = &result.imported_items[0];
    assert_eq!(imported.kind, "manuscript");
    assert_eq!(imported.title, "Glass Bridge");
    let document = project_lifecycle::read_document(&project.path, "story-main", &imported.item_id)
        .expect("read imported document");
    assert_eq!(document.title, "Glass Bridge");
    assert_eq!(document.content.trim(), "Mara crossed the glass bridge before dawn.");
}

/// Checks that service imports clean markdown as world entries.
#[test]
fn service_imports_clean_markdown_as_world_entries() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "World Import").expect("create");
    let source_dir = tempfile::tempdir().expect("source");
    let source_path = source_dir.path().join("archive.md");
    fs::write(&source_path, "# Archive Under Glass\n\nA hidden archive below the theatre.")
        .expect("write source");

    let result = import_clean_project_content(ImportCleanProjectContentRequest {
        project_path: project.path.clone(),
        source_paths: vec![source_path.to_string_lossy().to_string()],
        import_as: "world_entry".to_string(),
        target_story_id: None,
        world_category_id: None,
    })
    .expect("import");

    assert_eq!(result.imported_items.len(), 1);
    assert_eq!(result.workspace.world_categories.len(), 1);
    let imported = &result.imported_items[0];
    assert_eq!(imported.kind, "world_entry");
    let details = read_world_entry(ReadWorldEntryRequest {
        project_path: project.path,
        entry_id: imported.item_id.clone(),
    })
    .expect("read entry");
    assert_eq!(details.entry.name, "Archive Under Glass");
    assert_eq!(details.notes.trim(), "A hidden archive below the theatre.");
}

/// Checks that service reports skipped import files without touching workspace.
#[test]
fn service_reports_skipped_import_files_without_touching_workspace() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Skipped Import").expect("create");

    let result = import_clean_project_content(ImportCleanProjectContentRequest {
        project_path: project.path,
        source_paths: vec!["/definitely/missing/file.md".to_string()],
        import_as: "manuscript".to_string(),
        target_story_id: None,
        world_category_id: None,
    })
    .expect("import");

    assert!(result.imported_items.is_empty());
    assert_eq!(result.batch.status, "skipped");
    assert_eq!(result.skipped.len(), 1);
}

use storytelling_ai_canvas_lib::services::import_export::{
    intake::{self, ApplyRequest, Choice, Request},
    Job,
};

/// Build an explicit author selection for a real temporary project and folder.
fn selection(root: &str, folder: &std::path::Path) -> Request {
    Request {
        project_path: root.to_owned(),
        resolved_root: project_lifecycle::read_workspace(root).unwrap().resolved_root,
        project_id: project_lifecycle::read_workspace(root).unwrap().project_id,
        source_paths: vec![folder.to_string_lossy().into_owned()],
        import_as: "manuscript".into(),
        target_story_id: Some("story-main".into()),
        world_category_id: None,
        split: "file".into(),
        level: 1,
        delimiter: String::new(),
    }
}

/// A reviewed copy only selects fresh rows, preserving their proposed order and names.
fn reviewed(source: Request) -> ApplyRequest {
    let preview = intake::review(source.clone(), &Job::default()).unwrap();
    let choices = preview
        .items
        .into_iter()
        .filter(|row| !row.duplicate && !row.committed)
        .map(|row| Choice {
            id: row.id,
            title: row.title,
            merge_previous: false,
            allow_duplicate: false,
        })
        .collect();
    ApplyRequest { source, choices, token: preview.token }
}

/// Literal TXT, editable Markdown and fenced headings require different handling.
#[test]
fn folder_review_is_read_only_and_guards_changes_and_duplicates() {
    let tmp = tempfile::tempdir().unwrap();
    let root = project_lifecycle::create_project(tmp.path(), "Review").unwrap().path;
    let source = tmp.path().join("Source");
    fs::create_dir(&source).unwrap();
    let poem = source.join("poem.MD");
    fs::write(&poem, "\u{feff}# Title\r\n\r\n    Prose  \r\n# Later\r\n").unwrap();
    fs::write(source.join("a.txt"), "# Literal\r\n  verse  \r\n").unwrap();
    fs::write(source.join("binary.txt"), "bad\0text").unwrap();
    fs::write(source.join("bad.md"), [0xff, 0xfe, 65, 0]).unwrap();
    let mut req = selection(&root, &source);
    req.source_paths.push(poem.to_string_lossy().into_owned());
    let preview = intake::review(req.clone(), &Job::default()).unwrap();
    assert_eq!(preview.skipped.len(), 2);
    assert_eq!(preview.items.len(), 3);
    assert_eq!(preview.items[0].body, "# Literal\r\n  verse  \r\n");
    assert_eq!(preview.items[1].body, "    Prose  \r\n# Later\r\n");
    assert!(preview.items[2].duplicate);
    let mut apply = reviewed(req.clone());
    apply.choices.push(Choice {
        id: preview.items[2].id.clone(),
        title: "Copy".into(),
        merge_previous: false,
        allow_duplicate: false,
    });
    assert!(intake::apply(apply, &Job::default()).is_err());
    let apply = reviewed(req);
    fs::write(&poem, "# Title\n\nAnother edition").unwrap();
    assert!(intake::apply(apply, &Job::default()).is_err());
    assert_eq!(project_lifecycle::read_workspace(&root).unwrap().documents.len(), 1);
}

/// Retrying a previously committed selection must not replace later author edits or steal focus.
#[test]
fn reviewed_merge_and_retry_preserve_work_and_support_an_intentional_copy() {
    let tmp = tempfile::tempdir().unwrap();
    let root = project_lifecycle::create_project(tmp.path(), "Merged").unwrap().path;
    let path = tmp.path().join("novel.md");
    fs::write(&path, "# First\n\nA\n~~~\n# hidden\n~~~\n# Second\n\nB").unwrap();
    let mut req = selection(&root, &path);
    req.split = "heading".into();
    let mut apply = reviewed(req.clone());
    assert_eq!(apply.choices.len(), 2);
    apply.choices[0].title = "Together".into();
    apply.choices[1].merge_previous = true;
    let result = intake::apply(apply.clone(), &Job::default()).unwrap();
    assert_eq!(result.workspace.active_document_id.as_deref(), Some("chapter-1"));
    assert_eq!(result.imported_items.len(), 1);
    let id = &result.imported_items[0].item_id;
    let body = std::path::Path::new(&root).join(format!("stories/story-main/manuscript/{id}.md"));
    assert!(fs::read_to_string(&body).unwrap().contains("# Second"));
    fs::write(&body, "Newer work").unwrap();
    assert!(intake::apply(apply, &Job::default()).is_err());
    let preview = intake::review(req.clone(), &Job::default()).unwrap();
    assert!(preview.items.iter().all(|row| row.committed));
    let copy = ApplyRequest {
        source: req,
        token: preview.token,
        choices: vec![Choice {
            id: preview.items[1].id.clone(),
            title: "Second copy".into(),
            merge_previous: false,
            allow_duplicate: true,
        }],
    };
    assert_eq!(intake::apply(copy, &Job::default()).unwrap().workspace.documents.len(), 3);
    assert_eq!(fs::read_to_string(&body).unwrap(), "Newer work");
}

/// An editable package carries title, summary and author bytes independently.
#[test]
fn package_keeps_authored_headings_and_summary_separate() {
    let temp = tempfile::tempdir().unwrap();
    let root = project_lifecycle::create_project(temp.path(), "Package").unwrap().path;
    let dir = temp.path().join("Inbound");
    fs::create_dir(&dir).unwrap();
    let original = "# B\r\n\r\n    Text  \r\n";
    fs::write(dir.join("body.md"), original).unwrap();
    let file = dir.join("manifest.json");
    let mut manifest = serde_json::json!({"format":"storywriter-editable","version":1,"files":[
        {"path":"body.md","kind":"world_entry","item_id":"n","story_id":null,"title":"A","summary":"Opening","order":1}
    ]});
    fs::write(&file, manifest.to_string()).unwrap();
    let mut req = selection(&root, &dir);
    req.import_as = "world_entry".into();
    req.target_story_id = None;
    let out = intake::apply(reviewed(req.clone()), &Job::default()).unwrap();
    let entry = &out.workspace.world_entries[0];
    assert_eq!((&entry.name, &entry.summary), (&"A".into(), &"Opening".into()));
    assert_eq!(
        fs::read_to_string(std::path::Path::new(&root).join(&entry.notes_path)).unwrap(),
        original
    );
    manifest["files"][0]["path"] = "../body.md".into();
    fs::write(file, manifest.to_string()).unwrap();
    let invalid = intake::review(req, &Job::default()).unwrap();
    assert!(invalid.items.is_empty() && !invalid.skipped.is_empty());
}

/// Exercise actual exported inventories twice, including a prose heading that disagrees with
/// metadata, and ensure no world summary is accidentally promoted to the next edition's notes.
#[test]
fn two_editable_cycles_preserve_bodies_titles_and_separate_summaries() -> Result<(), String> {
    use std::path::Path;
    use storytelling_ai_canvas_lib::services::import_export::editable;
    let temp = tempfile::tempdir().unwrap();
    let job = Job::default();
    let mut root = project_lifecycle::create_project(temp.path(), "Original")?.path;
    let original = "# B\r\n\r\n    星辰 ✍  \r\n\n";
    project_lifecycle::save_document_with_title_without_revision(
        &root,
        "story-main",
        "chapter-1",
        original,
        Some("A"),
    )?;
    let note = temp.path().join("Notes.md");
    let expected = "Private harbor clue. More details.\n\n  Indent.  \n";
    fs::write(&note, format!("# Harbor\n\n{expected}")).unwrap();
    let mut enter = selection(&root, &note);
    enter.import_as = "world_entry".into();
    enter.target_story_id = None;
    let added = intake::apply(reviewed(enter), &job)?;
    let mut world = added.imported_items[0].item_id.clone();
    let mut chapter = "chapter-1".to_owned();
    for n in 1..=2 {
        let selection_for_export = editable::Request {
            project_path: root.clone(),
            project_id: project_lifecycle::read_workspace(&root)?.project_id,
            parent: temp.path().to_string_lossy().into_owned(),
            name: format!("Package {n}"),
            chapters: vec![editable::ChapterId {
                story_id: "story-main".into(),
                id: chapter.clone(),
            }],
            world_entry_ids: vec![world.clone()],
            include_world_entries: true,
        };
        let before = editable::review(selection_for_export.clone(), &job)?;
        let package = editable::apply(
            editable::ApplyRequest { selection: selection_for_export, token: before.token },
            &job,
        )?;
        let dir = Path::new(&package.package.target_path);
        root = project_lifecycle::create_project(temp.path(), &format!("Round {n}"))?.path;
        let import = selection(&root, dir);
        let out = intake::apply(reviewed(import.clone()), &job)?;
        chapter = out.imported_items[0].item_id.clone();
        let got = project_lifecycle::read_document(&root, "story-main", &chapter)?;
        assert_eq!(got.title, "A");
        assert_eq!(got.content, original);
        let mut entries = import;
        entries.target_story_id = None;
        entries.import_as = "world_entry".into();
        let out = intake::apply(reviewed(entries), &job)?;
        let got = &out.workspace.world_entries[0];
        assert_eq!(got.name, "Harbor");
        assert_eq!(got.summary, "Private harbor clue");
        assert_eq!(fs::read_to_string(Path::new(&root).join(&got.notes_path)).unwrap(), expected);
        world = got.id.clone();
    }
    Ok(())
}

/// Nested headings and separators in examples must remain prose, independently of line endings.
#[test]
fn split_review_handles_numbered_chapters_and_custom_lines() -> Result<(), String> {
    let temp = tempfile::tempdir().unwrap();
    let root = project_lifecycle::create_project(temp.path(), "Splits")?.path;
    let path = temp.path().join("full.txt");
    fs::write(
        &path,
        "Chapter IX — Late\r\n🙂\r\n~~~\r\nChapter 2\r\n###\r\n~~~\r\n2. Later\r\n###\r\nAfter",
    )
    .unwrap();
    let mut req = selection(&root, &path);
    req.split = "numbered".into();
    let job = Job::default();
    let answer = intake::review(req.clone(), &job)?;
    assert_eq!(answer.items.len(), 2);
    assert_eq!(answer.items[1].title, "2. Later");
    assert!(answer.items[0].body.contains("Chapter 2"));
    req.split = "custom".into();
    req.delimiter = "###".into();
    let answer = intake::review(req.clone(), &job)?;
    assert_eq!(answer.items.len(), 2);
    assert_eq!(answer.items[1].body, "After");
    req.delimiter.clear();
    assert!(intake::review(req, &job).is_err());
    Ok(())
}

/// Platform-specific device names and very long titles must stay readable in author metadata.
#[test]
fn portable_storage_names_keep_the_original_heading() -> Result<(), String> {
    let temp = tempfile::tempdir().unwrap();
    let root = project_lifecycle::create_project(temp.path(), "Names")?.path;
    let sources = temp.path().join("Text");
    fs::create_dir(&sources).unwrap();
    let long = "A".repeat(272);
    for (index, heading) in ["CON", "LPT1", &long].iter().enumerate() {
        fs::write(sources.join(format!("{index}.md")), format!("# {heading}\n\nText.")).unwrap();
    }
    let out = intake::apply(reviewed(selection(&root, &sources)), &Job::default())?;
    assert_eq!(out.batch.status, "complete", "{:?}", out.skipped);
    let added = &out.imported_items;
    assert_eq!(added[0].title, "CON");
    assert_eq!(added[1].title, "LPT1");
    assert_eq!(added[2].title, long);
    assert_eq!(added[0].item_id, "chapter-con");
    assert!(added[2].item_id.len() < 100);
    Ok(())
}

/// Review fixtures exercise retry, provenance and owner checks against real temporary projects.
#[path = "review-recovery.rs"]
mod recovery;
