//! Synthetic preflight fixtures exercise the same qualified command snapshot as the desktop.
use super::*;
use crate::services::{
    project_store::project_lifecycle::create_project,
    revisions::revision_history::{manuscript_target, record_revision},
};

/// Create only local temporary project files and use a real resolved root.
fn fixture() -> (tempfile::TempDir, MetricsRequest) {
    let tmp = tempfile::tempdir().unwrap();
    let project = create_project(tmp.path(), "Readiness").unwrap();
    let resolved_root = fs::canonicalize(&project.path).unwrap().to_string_lossy().into_owned();
    let request = MetricsRequest {
        project_path: project.path,
        resolved_root,
        project_id: project.id.to_string(),
        story_id: "story-main".into(),
        saved_only: false,
        chapters: vec![Choice { id: "chapter-1".into(), draft: None, omit: false }],
    };
    (tmp, request)
}

/// A deliberate blank draft must replace saved prose. Only visible placeholders are warnings.
#[test]
fn empty_drafts_and_private_comments_do_not_become_public_prose() {
    let (_tmp, mut request) = fixture();
    let root = Path::new(&request.project_path);
    let saved = "A bell rang. [TODO] <!-- TODO HIDDEN -->";
    fs::write(root.join("stories/story-main/manuscript/chapter-1.md"), saved).unwrap();
    request.chapters[0].draft = Some(String::new());
    let row = &metrics(request).unwrap()["rows"][0];
    assert_eq!(row["words"], 0);
    assert_eq!(row["visible"], false);
    assert_eq!(row["changed"], true);
    let choice = Choice { id: "chapter-1".into(), draft: None, omit: false };
    let public = summarize(&choice, Ok(Saved { status: "draft".into(), text: saved.into() }));
    assert_eq!(public["markers"], 1);
    assert_eq!(public["visible"], true);
    assert!(!public.to_string().contains("HIDDEN"));
    let private =
        summarize(&choice, Ok(Saved { status: "draft".into(), text: "<!-- TODO -->".into() }));
    assert_eq!(private["visible"], false);
    assert_eq!(private["markers"], 0);
}

/// A missing chapter and an oversized chapter remain explicit omissions, never zero-word successes.
#[test]
fn omissions_preserve_order_and_coverage() {
    let (_tmp, mut request) = fixture();
    request.chapters.push(Choice { id: "absent".into(), draft: None, omit: false });
    let path = Path::new(&request.project_path).join("stories/story-main/manuscript/chapter-1.md");
    fs::File::create(path).unwrap().set_len(MAX_CHAPTER as u64 + 1).unwrap();
    let result = metrics(request).unwrap();
    let rows = result["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["id"], "chapter-1");
    assert!(rows[0]["omission"].as_str().unwrap().contains("limit"));
    assert_eq!(rows[1]["id"], "absent");
    assert!(rows[1]["omission"].is_string());
    assert!(rows.iter().all(|r| r.get("words").is_none()));
}

/// A revision count represents the selected story only. Duplicate IDs are damaged globally.
#[test]
fn history_is_scoped_and_duplicate_and_broken_rows_are_disclosed() {
    let (_tmp, request) = fixture();
    let root = Path::new(&request.project_path);
    for (story, source) in
        [("story-main", "manual"), ("story-main", "autosave"), ("unrelated", "manual")]
    {
        record_revision(
            root,
            manuscript_target(story, "chapter-1", "One"),
            source,
            "Private note",
            "Old text",
        )
        .unwrap();
    }
    let path = root.join("revisions/manifest.jsonl");
    let mut raw = fs::read_to_string(&path).unwrap();
    let duplicate = raw.lines().next().unwrap().to_string();
    raw.push_str(&format!("{duplicate}\ninvalid\n"));
    fs::write(path, raw).unwrap();
    let result = metrics(request).unwrap();
    let report = &result["activity"];
    assert_eq!(report["total"], 1);
    assert_eq!(report["autosave"], 1);
    assert_eq!(report["damaged"], 3);
    assert!(!result.to_string().contains("Private note"));
}

/// A stale project and a draft smuggled into publication scope both fail before projection.
#[test]
fn bind_owner_and_keep_publication_saved_only() {
    let (_tmp, mut request) = fixture();
    request.project_id = "other".into();
    assert!(metrics(request).is_err());
    let (_tmp, mut request) = fixture();
    request.saved_only = true;
    request.chapters[0].draft = Some("not the saved text".into());
    assert!(metrics(request).is_err());
}
