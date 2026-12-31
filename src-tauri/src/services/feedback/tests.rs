//! Verify that feedback can only create reviewed editorial records for an unchanged chapter.
use super::*;
use crate::services::project_store::project_lifecycle::{create_project, save_document};
use serde_json::json;

/// Cross the same serialized boundary as the panel, including native project and source guards.
fn fixture(temp: &Path, text: &str) -> Result<Request, String> {
    let project = create_project(temp, "Feedback")?;
    let root = Path::new(&project.path);
    save_document(root, "story-main", "chapter-1", "😀 One. aaa.")?;
    let path = temp.join("comments.json");
    fs::write(&path, text).unwrap();
    Ok(serde_json::from_value(json!({
      "project_path":root, "project_id":project.id,"resolved_root":fs::canonicalize(root).unwrap(),
      "source":{"path":path,"reviewer":"Beta","story_id":"story-main","document_id":"chapter-1",
      "disk_version":Chapter::load(root,"story-main","chapter-1")?.version()}
    }))
    .unwrap())
}

/// Repeated quotes include overlapping matches. Unmatched evidence never borrows an anchor.
#[test]
fn import_selected_rows_without_rewriting_or_guessing_locations() -> Result<(), String> {
    let temp = tempfile::tempdir().unwrap();
    let req = fixture(
        temp.path(),
        r#"{"notes":[{"reviewer":"Lee","quote":"One","note":"Opening"},{"quote":"aa","note":"Echo"},{"quote":"Elsewhere","note":"Missing"},{"note":"General"},{"note":"General"}]}"#,
    )?;
    let reviewed = preview(req.clone())?;
    let rows = reviewed.rows;
    assert_eq!(rows[0].location, "exact");
    assert_eq!(rows[1].location, "ambiguous");
    assert_eq!(rows[2].location, "missing");
    assert_eq!(rows[3].location, "chapter");
    assert!(rows[4].duplicate);
    let import = Import {
        source: req.source.clone(),
        token: reviewed.token,
        ids: vec![rows[0].id.clone(), rows[1].id.clone()],
    };
    let mut items = vec![];
    apply(&req.project_path, &req.project_id, &mut items, import.clone())?;
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].reviewer, "Lee");
    assert_eq!(items[0].anchor.as_ref().unwrap().start, 3);
    assert_eq!(items[1].reviewer, "Beta");
    assert!(items[1].anchor.is_none());
    assert_eq!(items[1].source_quote, "aa");
    assert!(items[1].provenance.contains("ambiguous"));
    assert!(!items[1].provenance.contains(&temp.path().to_string_lossy().to_string()));
    assert!(apply(&req.project_path, &req.project_id, &mut items, import).is_err());
    // Copying the same notes to a new path cannot bypass duplicate protection.
    let mut copy = req.clone();
    copy.source.path = temp.path().join("renamed.json");
    fs::copy(&req.source.path, &copy.source.path).unwrap();
    let reviewed_copy = preview(copy.clone())?;
    let repeated = Import {
        source: copy.source,
        token: reviewed_copy.token,
        ids: vec![reviewed_copy.rows[0].id.clone()],
    };
    assert!(apply(&req.project_path, &req.project_id, &mut items, repeated).is_err());
    assert_eq!(items.len(), 2);
    assert_eq!(
        Chapter::load(&req.project_path, "story-main", "chapter-1")?.version(),
        req.source.disk_version
    );
    Ok(())
}

/// Same-length external edits, changed destination and forged IDs cannot commit even a prefix.
#[test]
fn stale_feedback_or_chapter_rejects_the_whole_batch() -> Result<(), String> {
    let temp = tempfile::tempdir().unwrap();
    let data = r#"{"notes":[{"note":"First"},{"note":"Other"}]}"#;
    let req = fixture(temp.path(), data)?;
    let reviewed = preview(req.clone())?;
    let mut import = Import {
        source: req.source.clone(),
        token: reviewed.token,
        ids: vec![reviewed.rows[0].id.clone(), "forged".into()],
    };
    let mut items = vec![];
    assert!(apply(&req.project_path, &req.project_id, &mut items, import.clone()).is_err());
    assert!(items.is_empty());
    import.ids[1] = reviewed.rows[1].id.clone();
    fs::write(&req.source.path, data.replace("Other", "Third")).unwrap();
    assert!(apply(&req.project_path, &req.project_id, &mut items, import.clone()).is_err());
    fs::write(&req.source.path, data).unwrap();
    save_document(&req.project_path, "story-main", "chapter-1", "Different")?;
    assert!(apply(&req.project_path, &req.project_id, &mut items, import).is_err());
    assert!(items.is_empty());
    Ok(())
}

/// A text file remains one chapter note; structured files fail closed on unknown fields.
#[test]
fn feedback_schema_limits_and_owner_are_checked() -> Result<(), String> {
    let temp = tempfile::tempdir().unwrap();
    let mut req = fixture(temp.path(), r#"{"notes":[{"note":"Hi","action":"replace"}]}"#)?;
    assert!(preview(req.clone()).is_err());
    req.source.path.set_extension("txt");
    fs::write(&req.source.path, "\u{feff}A note.\r\n\r\nA second paragraph.").unwrap();
    let reviewed = preview(req.clone())?;
    assert_eq!(reviewed.rows[0].note, "A note.\r\n\r\nA second paragraph.");
    fs::write(&req.source.path, "x".repeat(16_001)).unwrap();
    assert!(preview(req.clone()).is_err());
    req.project_id = "different".into();
    fs::write(&req.source.path, "A note").unwrap();
    assert!(preview(req).is_err());
    Ok(())
}

/// An independent, minimal OOXML producer. No local Word installation or sample manuscript needed.
fn word(target: &str, extra: Option<(&str, &str)>) -> Vec<u8> {
    use std::io::{Cursor, Write};
    use zip::{write::SimpleFileOptions, ZipWriter};
    let mut zip = ZipWriter::new(Cursor::new(Vec::<u8>::new()));
    let rel = format!(
        r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/comments" Target="{target}"/></Relationships>"#
    );
    for (name,content) in [
        ("[Content_Types].xml",r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
        <Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
        <Override PartName="/word/comments.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.comments+xml"/></Types>"#),
        ("_rels/.rels",r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#),
        ("word/_rels/document.xml.rels",rel.as_str()),
        ("word/document.xml",r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p>
          <w:r><w:t>Private neighbor</w:t></w:r><w:commentRangeStart w:id="0"/>
          <w:r><w:t>O</w:t></w:r><w:del><w:r><w:t>Gone</w:t></w:r></w:del>
          <w:r><w:rPr><w:vanish/></w:rPr><w:t>Hidden</w:t></w:r>
          <w:ins><w:r><w:t>ne</w:t></w:r></w:ins><w:commentRangeEnd w:id="0"/>
          <w:r><w:commentReference w:id="0"/></w:r></w:p></w:body></w:document>"#),
        ("word/comments.xml",r#"<x:comments xmlns:x="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
          <x:comment x:id="0" x:author="Reader A" x:date="2026-01-01T12:00:00Z">
            <x:p><x:r><x:t>Clear &amp; </x:t><x:instrText>private path</x:instrText></x:r>
            <x:r><x:rPr><x:rStyle x:val="Invisible"/></x:rPr><x:t>Secret</x:t></x:r>
            <x:r><x:t>concise.</x:t></x:r></x:p></x:comment>
          <x:comment x:id="1"><x:p><x:r><x:t>Unanchored note</x:t></x:r></x:p></x:comment></x:comments>"#),
        ("word/styles.xml",r#"<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:style w:styleId="Invisible"><w:rPr><w:vanish/></w:rPr></w:style></w:styles>"#),
    ].into_iter().chain(extra) {
        zip.start_file(name, SimpleFileOptions::default()).unwrap();
        zip.write_all(content.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

/// Persist a selected comment through the real editorial command, then reopen and retry.
#[test]
fn word_feedback_reopens_with_exact_quote_and_no_private_neighbors() -> Result<(), String> {
    use crate::services::editorial;
    let temp = tempfile::tempdir().unwrap();
    let mut req = fixture(temp.path(), "")?;
    req.source.path.set_extension("docx");
    fs::write(&req.source.path, word("comments.xml", None)).unwrap();
    let reviewed = preview(req.clone())?;
    assert_eq!(reviewed.rows.len(), 2);
    assert_eq!(reviewed.rows[0].quote, "One");
    assert_eq!(reviewed.rows[0].note, "Clear & concise.");
    assert_eq!(reviewed.rows[0].reviewer, "Reader A");
    assert_eq!(reviewed.rows[1].location, "chapter");
    assert!(!reviewed.warnings.iter().any(|warning| warning.contains("comments are omitted")));
    let owner = json!({"project_path":req.project_path,"project_id":req.project_id,"resolved_root":req.resolved_root});
    let read = || {
        serde_json::to_value(
            editorial::load(serde_json::from_value(owner.clone()).unwrap()).unwrap(),
        )
        .unwrap()
    };
    let save = || {
        editorial::update(
            serde_json::from_value(json!({"owner":owner,"version":read()["version"],
        "change":{"action":"import_feedback","import":{"source":req.source,"token":reviewed.token,
        "ids":[reviewed.rows[0].id]}}}))
            .unwrap(),
        )
    };
    save()?;
    let reopened = read();
    let items = reopened["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["source_date"], "2026-01-01T12:00:00Z");
    assert_eq!(items[0]["anchor"]["quote"], "One");
    assert_eq!(items[0]["body"], "Clear & concise.");
    assert!(!reopened.to_string().contains("Private neighbor"));
    assert!(save().is_err());
    assert_eq!(
        Chapter::load(&req.project_path, "story-main", "chapter-1")?.version(),
        req.source.disk_version
    );
    Ok(())
}

/// Only the fixed, declared local comments part can be read; macro-enabled input is rejected.
#[test]
fn reject_external_comment_parts_macros_and_oversized_input() -> Result<(), String> {
    let temp = tempfile::tempdir().unwrap();
    let mut req = fixture(temp.path(), "")?;
    req.source.path.set_extension("docx");
    for bytes in [
        word("https://example.invalid/comments.xml", None),
        word("comments.xml", Some(("word/vbaProject.bin", "opaque"))),
        word("comments.xml", Some(("../escaped.xml", "opaque"))),
    ] {
        fs::write(&req.source.path, bytes).unwrap();
        assert!(preview(req.clone()).is_err());
    }
    fs::File::create(&req.source.path).unwrap().set_len(16 * 1024 * 1024 + 1).unwrap();
    assert!(preview(req).is_err());
    Ok(())
}
