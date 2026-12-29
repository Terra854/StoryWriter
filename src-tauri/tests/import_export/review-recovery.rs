//! Verify the reviewed import contract against disposable projects and real file exchanges.
use super::*;
use serde_json::json;
use std::{io::Write, path::Path};
use storytelling_ai_canvas_lib::services::import_export::editable;

/// Force an actual transaction boundary, then insert, edit and repeat sections without
/// letting a retry make extra copies or reuse incoming prose over later author changes.
#[test]
fn partial_split_retry_matches_content_across_edits_and_insertions() -> Result<(), String> {
    let temp = tempfile::tempdir().unwrap();
    let root = project_lifecycle::create_project(temp.path(), "Partial")?.path;
    let folder = Path::new(&root).join("stories/story-main/manuscript");
    let meta = folder.join("chapter-1.json");
    let mut data: serde_json::Value = serde_json::from_slice(&fs::read(&meta).unwrap()).unwrap();
    data["display_order"] = json!(i32::MAX - 16);
    fs::write(&meta, data.to_string()).unwrap();
    let source = temp.path().join("book.md");
    let text = (1..=17).map(|n| format!("# Ch {n}\n\nLine {n}\n\n")).collect::<String>();
    fs::write(&source, &text).unwrap();
    let mut req = selection(&root, &source);
    req.split = "heading".into();
    let job = Job::default();
    let result = intake::apply(reviewed(req.clone()), &job)?;
    assert_eq!(result.batch.status, "partial");
    assert_eq!(result.imported_items.len(), 16);
    let saved = folder.join(format!("{}.md", result.imported_items[0].item_id));
    fs::write(&saved, "Author edit").unwrap();
    let stale = reviewed(req.clone());
    assert_eq!(stale.choices.len(), 1);
    let changed = text.replace("Line 17", "Pending edit");
    fs::write(&source, &changed).unwrap();
    assert!(intake::apply(stale, &job).is_err());
    let pending = reviewed(req.clone());
    assert_eq!(pending.choices.len(), 1);
    assert_eq!(pending.choices[0].title, "Ch 17");
    let revised = changed.replace("Line 3\n", "Changed passage\n");
    fs::write(&source, format!("# New\n\nNew introduction\n\n# Ch 2\n\nLine 2\n\n{revised}"))
        .unwrap();
    let preview = intake::review(req.clone(), &job)?;
    assert!(preview.items[2].committed);
    assert!(preview.items[1].duplicate && preview.items[3].duplicate);
    assert!(!preview.items[1].committed && !preview.items[3].committed);
    assert!(preview.items[4].changed && preview.items[4].duplicate);
    let mut next = reviewed(req);
    assert_eq!(next.choices.iter().map(|c| c.title.as_str()).collect::<Vec<_>>(), ["New", "Ch 17"]);
    next.choices.push(Choice {
        id: preview.items[4].id.clone(),
        title: "Attempt".into(),
        merge_previous: false,
        allow_duplicate: false,
    });
    assert!(intake::apply(next, &job).is_err());
    assert_eq!(fs::read_to_string(saved).unwrap(), "Author edit");
    Ok(())
}

/// Missing unselected notes must not prevent reviewed prose from importing. Invalid paths
/// remain invalid even when the unsafe item belongs to the other import mode.
#[test]
fn mixed_modes_are_independent_and_safe() -> Result<(), String> {
    let temp = tempfile::tempdir().unwrap();
    let root = project_lifecycle::create_project(temp.path(), "Mixed")?.path;
    let package = temp.path().join("Package");
    fs::create_dir(&package).unwrap();
    let manifest = package.join("manifest.json");
    let mut data = json!({"format":"storywriter-editable","version":1,"files":[
        {"path":"a.md","kind":"manuscript","item_id":"a","title":"Chapter","story_id":"story-main","order":1},
        {"path":"b.md","kind":"world_entry","item_id":"b","title":"Place","summary":"Note","order":2}
    ]});
    fs::write(&manifest, data.to_string()).unwrap();
    fs::write(package.join("a.md"), "Prose").unwrap();
    let req = selection(&root, &package);
    let job = Job::default();
    let preview = intake::review(req.clone(), &job)?;
    assert_eq!((preview.items.len(), preview.other_mode, preview.skipped.len()), (1, 1, 0));
    assert_eq!(intake::apply(reviewed(req.clone()), &job)?.batch.status, "complete");
    let mut world = req.clone();
    world.import_as = "world_entry".into();
    let unavailable = intake::review(world.clone(), &job)?;
    assert!(unavailable.items.is_empty());
    assert_eq!(unavailable.skipped.len(), 1);
    fs::write(package.join("b.md"), "World notes").unwrap();
    assert_eq!(intake::apply(reviewed(world), &job)?.batch.status, "complete");
    data["files"][1]["path"] = json!("../b.md");
    fs::write(manifest, data.to_string()).unwrap();
    let denied = intake::review(req, &job)?;
    assert!(denied.items.is_empty() && denied.skipped[0].reason.contains("inside"));
    Ok(())
}

/// A malformed heading accounts for precisely its own section. A mismatched canonical
/// root cannot authorize an otherwise valid confirmation against a replacement workspace.
#[test]
fn invalid_middle_heading_preserves_neighbors_and_requires_the_opened_root() -> Result<(), String> {
    let temp = tempfile::tempdir().unwrap();
    let root = project_lifecycle::create_project(temp.path(), "Validation")?.path;
    let file = temp.path().join("sections.md");
    fs::write(&file, format!("# A\n\nFirst\n\n# {}\n\nBad\n\n# C\n\nLast", "x".repeat(16_385)))
        .unwrap();
    let mut req = selection(&root, &file);
    req.split = "heading".into();
    let job = Job::default();
    let review = intake::review(req.clone(), &job)?;
    assert_eq!(review.items.iter().map(|i| i.title.as_str()).collect::<Vec<_>>(), ["A", "C"]);
    assert_eq!(review.skipped.len(), 1);
    assert!(review.skipped[0].reason.contains("Section 2"));
    let mut apply = reviewed(req);
    apply.source.resolved_root = temp.path().to_string_lossy().into_owned();
    assert!(intake::apply(apply, &job).is_err());
    assert!(!Path::new(&root).join("revisions/imports.json").exists());
    Ok(())
}

/// Exercise ordinary, inherited and explicitly overridden visibility in both paragraphs
/// and tables. Hash-prefixed prose must not gain Word heading provenance during conversion.
#[test]
fn word_styles_and_literal_hashes_are_respected_in_file_and_heading_modes() -> Result<(), String> {
    let temp = tempfile::tempdir().unwrap();
    let root = project_lifecycle::create_project(temp.path(), "Word")?.path;
    let path = temp.path().join("novel.docx");
    let mut zip = zip::ZipWriter::new(fs::File::create(&path).unwrap());
    for (name, data) in [
        (
            "[Content_Types].xml",
            r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#,
        ),
        (
            "_rels/.rels",
            r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#,
        ),
        (
            "word/styles.xml",
            r#"<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
          <w:style w:type="character" w:styleId="Hidden"><w:rPr><w:vanish/></w:rPr></w:style>
          <w:style w:type="character" w:styleId="Derived"><w:basedOn w:val="Hidden"/></w:style>
          <w:style w:type="paragraph" w:styleId="Private"><w:rPr><w:webHidden/></w:rPr></w:style>
          <w:style w:type="table" w:styleId="Secret"><w:rPr><w:vanish/></w:rPr></w:style>
          <w:style w:type="character" w:styleId="Cycle"><w:basedOn w:val="Cycle"/></w:style>
        </w:styles>"#,
        ),
        (
            "word/document.xml",
            r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>
          <w:p><w:r><w:t># literal hash</w:t></w:r></w:p>
          <w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>Real title</w:t></w:r></w:p>
          <w:p><w:r><w:rPr><w:rStyle w:val="Derived"/></w:rPr><w:t>PRIVATE CHAR</w:t></w:r>
            <w:r><w:rPr><w:rStyle w:val="Derived"/><w:vanish w:val="0"/></w:rPr><w:t>Visible</w:t></w:r>
            <w:r><w:rPr><w:rStyle w:val="Cycle"/></w:rPr><w:t>PRIVATE LOOP</w:t></w:r></w:p>
          <w:p><w:pPr><w:pStyle w:val="Private"/></w:pPr><w:r><w:t>PRIVATE PARAGRAPH</w:t></w:r></w:p>
          <w:tbl><w:tblPr><w:tblStyle w:val="Secret"/></w:tblPr><w:tr><w:tc><w:p><w:r><w:t>PRIVATE TABLE</w:t></w:r></w:p></w:tc></w:tr></w:tbl>
          <w:p><w:r><w:t># ordinary</w:t></w:r></w:p>
        </w:body></w:document>"#,
        ),
    ] {
        zip.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(data.as_bytes()).unwrap();
    }
    drop(zip.finish().unwrap());
    let mut req = selection(&root, &path);
    let job = Job::default();
    let file = intake::review(req.clone(), &job)?;
    let item = &file.items[0];
    assert_eq!(item.title, "novel");
    assert!(item.body.starts_with("# literal hash") && !item.body.contains("PRIVATE"));
    assert!(item.body.contains("Visible"));
    assert!(item.warnings.iter().any(|w| w.contains("unresolved")));
    req.split = "heading".into();
    let split = intake::review(req, &job)?;
    assert_eq!(split.items.len(), 2);
    assert_eq!(split.items[1].title, "Real title");
    assert!(split.items[1].body.ends_with("# ordinary"));
    Ok(())
}

/// Reassembly is atomic and independently checks each member and the combined body.
#[test]
fn oversized_chapter_reassembles_and_rejects_missing_or_changed_chunks() -> Result<(), String> {
    let temp = tempfile::tempdir().unwrap();
    let root = project_lifecycle::create_project(temp.path(), "Chunks")?.path;
    let body = format!("{}\r\n🌊", "a".repeat(16 * 1024 * 1024 - 1));
    fs::write(Path::new(&root).join("stories/story-main/manuscript/chapter-1.md"), &body).unwrap();
    let job = Job::default();
    let export = editable::Request {
        project_path: root.clone(),
        project_id: project_lifecycle::read_workspace(&root)?.project_id,
        parent: temp.path().to_string_lossy().into_owned(),
        name: "Copy".into(),
        chapters: vec![editable::ChapterId {
            story_id: "story-main".into(),
            id: "chapter-1".into(),
        }],
        world_entry_ids: vec![],
        include_world_entries: false,
    };
    let before = editable::review(export.clone(), &job)?;
    let pieces = &before.files[0].chunks.as_ref().unwrap().files;
    assert_eq!(pieces.len(), 2);
    assert_eq!(pieces[0].bytes, 16 * 1024 * 1024 - 1);
    editable::apply(editable::ApplyRequest { selection: export, token: before.token }, &job)?;
    let folder = temp.path().join("Copy");
    let req = selection(&root, &folder);
    let preview = intake::review(req.clone(), &job)?;
    assert_eq!(preview.items.len(), 1);
    assert_eq!(preview.items[0].body, body);
    let last = folder.join(&pieces[1].path);
    fs::write(&last, "\r\n🌟").unwrap();
    assert!(intake::review(req.clone(), &job)?.items.is_empty());
    fs::remove_file(&last).unwrap();
    let missing = intake::review(req, &job)?;
    assert!(missing.items.is_empty() && missing.skipped[0].reason.contains("chunk"));
    Ok(())
}

/// A pending save appearing after review belongs to project recovery, never the importer.
#[test]
fn approval_never_replays_a_pending_journal() -> Result<(), String> {
    let temp = tempfile::tempdir().unwrap();
    let root = project_lifecycle::create_project(temp.path(), "Pending")?.path;
    let file = temp.path().join("new.md");
    fs::write(&file, "Pending text").unwrap();
    let request = reviewed(selection(&root, &file));
    let revisions = Path::new(&root).join("revisions");
    fs::create_dir_all(&revisions).unwrap();
    let journal = revisions.join(".pending-editor-save");
    fs::write(&journal, "untouched").unwrap();
    let result = intake::apply(request, &Job::default())?;
    assert_eq!(result.batch.status, "failed");
    assert!(result.skipped[0].reason.contains("Reopen the project"));
    assert_eq!(fs::read_to_string(journal).unwrap(), "untouched");
    assert!(!revisions.join("imports.json").exists());
    assert_eq!(result.workspace.documents.len(), 1);
    Ok(())
}
