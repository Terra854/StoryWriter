//! Exercise publication against real temporary project files and independently read artifacts.
use serde_json::{json, Value};
use std::{fs, path::Path};
use storytelling_ai_canvas_lib::services::{
    document_store::{
        create_chapters::create_chapter, create_stories::create_story, scenes::Chapter,
    },
    import_export::{compiler, profiles, Job, Layout, Profile},
    project_store::{backup, project_lifecycle as projects},
};

/// Own a single disposable story. The working title must never become an implicit byline.
fn fixture() -> (tempfile::TempDir, Value) {
    let dir = tempfile::tempdir().unwrap();
    let project = projects::create_project(dir.path(), "Private working project").unwrap();
    projects::save_document_with_title_without_revision(&project.path,"story-main","chapter-1",
        "---\nsecret: PRIVATE HEADER\n---\n\nA **bright** morning. <!-- PRIVATE NOTE -->\n\n---\n\nAn evening [map](file:///PRIVATE/location.svg).",Some("Zulu")).unwrap();
    let profile = Profile {
        title: "An edition".into(),
        language: "en".into(),
        byline: "A. Writer".into(),
        layout: Layout { numbering: "roman".into(), ..Default::default() },
        ..Default::default()
    };
    (
        dir,
        json!({"project_path":project.path,"project_id":project.id,"story_id":"story-main","profile":profile,
        "chapters":[{"id":"chapter-1"}],"format":"md"}),
    )
}

/// Run exactly the same request shape as desktop clients.
fn review(req: &Value) -> Result<compiler::Review, String> {
    compiler::review(serde_json::from_value(req.clone()).unwrap(), &Job::default())
}

/// The commit API accepts only a capability and destination, never replacement bytes.
fn publish(
    req: &Value,
    token: &str,
    parent: &Path,
    name: &str,
) -> Result<compiler::Published, String> {
    compiler::publish(
        serde_json::from_value(json!({"token":token,"project_path":req["project_path"],
        "project_id":req["project_id"],"parent":parent,"name":name}))
        .unwrap(),
        &Job::default(),
    )
}

/// Check selectable scenes, privacy and exact bytes despite a conflicting owner in a second book.
#[test]
fn publishes_only_reviewed_prose_in_selected_order() {
    let (dir, mut req) = fixture();
    let root = Path::new(req["project_path"].as_str().unwrap()).to_owned();
    let other=create_story(serde_json::from_value(json!({"project_path":root,"name":"Another","kind":"novel","status":"draft","logline":""})).unwrap()).unwrap();
    projects::save_document_with_title_without_revision(
        &root,
        &other.story.id,
        "chapter-1",
        "PRIVATE OTHER",
        None,
    )
    .unwrap();
    let chapter=create_chapter(serde_json::from_value(json!({"project_path":root,"story_id":"story-main","title":"Alpha","kind":"chapter","status":"draft"})).unwrap()).unwrap();
    projects::save_document_with_title_without_revision(
        &root,
        "story-main",
        &chapter.document.id,
        "First in print.",
        None,
    )
    .unwrap();
    let saved = Chapter::load(&root, "story-main", "chapter-1").unwrap();
    req["chapters"] = json!([{"id":chapter.document.id},{"id":"chapter-1","scenes":[0],"version":saved.version()}]);
    let copy = review(&req).unwrap();
    assert!(!copy.preview.contains("PRIVATE") && !copy.preview.contains("evening"));
    assert!(copy.preview.contains("**bright**") && copy.preview.contains("A. Writer"));
    assert!(copy.preview.find("I. Alpha").unwrap() < copy.preview.find("II. Zulu").unwrap());
    assert!(!copy.warnings.is_empty());
    let file = publish(&req, &copy.token, dir.path(), "novel.md").unwrap();
    assert_eq!(fs::read_to_string(file.path).unwrap(), copy.preview);
    assert!(publish(&req, &copy.token, dir.path(), "again.md").is_err());
    assert_eq!(Chapter::load(&root, "story-main", "chapter-1").unwrap().version(), saved.version());
}

/// Refuse stale chapter pairs, empty selectors, unsafe destinations and prior files.
#[test]
fn stale_review_and_unsafe_publication_leave_no_artifact() {
    let (dir, mut req) = fixture();
    let root = Path::new(req["project_path"].as_str().unwrap()).to_owned();
    req["format"] = json!("txt");
    let copy = review(&req).unwrap();
    assert!(copy.preview.contains("bright") && copy.preview.contains("evening map"));
    assert!(!copy.preview.contains("PRIVATE") && !copy.preview.contains("**"));
    let occupied = dir.path().join("book.txt");
    fs::write(&occupied, "keep").unwrap();
    for (parent, name) in [
        (dir.path(), "book.txt"),
        (&root, "novel.txt"),
        (dir.path(), "../novel.txt"),
        (dir.path(), "novel.pdf"),
        (dir.path(), "CON.txt"),
    ] {
        assert!(publish(&req, &copy.token, parent, name).is_err());
    }
    assert_eq!(fs::read_to_string(&occupied).unwrap(), "keep");
    let body = root.join("stories/story-main/manuscript/chapter-1.md");
    fs::write(&body, "changed").unwrap();
    let error = publish(&req, &copy.token, dir.path(), "novel.txt").unwrap_err();
    assert!(error.contains("Zulu"), "{error}");
    assert!(!dir.path().join("novel.txt").exists());
    for choices in [
        json!([]),
        json!([{"id":"chapter-1","scenes":[]}]),
        json!([{"id":"chapter-1"},{"id":"chapter-1"}]),
        json!([{"id":"chapter-1","scenes":[0],"version":"old"}]),
    ] {
        req["chapters"] = choices;
        assert!(review(&req).is_err());
    }
}

/// Profiles are optional, version guarded, and part of private backup and restore.
#[test]
fn publication_profiles_survive_restore_and_reject_stale_edits() {
    let (dir, req) = fixture();
    let root = Path::new(req["project_path"].as_str().unwrap());
    let mut owner =
        json!({"project_path":root,"project_id":req["project_id"],"story_id":"story-main"});
    let initial = profiles::load(serde_json::from_value(owner.clone()).unwrap()).unwrap();
    let file = root.join("stories/story-main/publication.json");
    assert!(!file.exists());
    let mut change = owner.clone();
    change["profile"] = req["profile"].clone();
    change["version"] = json!(initial.version);
    let saved = profiles::save(serde_json::from_value(change.clone()).unwrap()).unwrap();
    assert!(profiles::save(serde_json::from_value(change).unwrap()).is_err());
    let archive = dir.path().join("backup");
    backup::create_backup(root, &archive).unwrap();
    let restored = dir.path().join("restored");
    backup::restore_backup(&archive, &restored).unwrap();
    owner["project_path"] = json!(restored);
    let after = profiles::load(serde_json::from_value(owner).unwrap()).unwrap();
    assert_eq!(after.version, saved.version);
    assert_eq!(after.profile, saved.profile);
}

/// A comment can begin in an omitted scene. Reader visibility must be decided across its
/// entire original span, including chapter labels and the Word and EPUB document properties.
#[test]
fn private_markup_does_not_reappear_in_selected_scenes_or_book_metadata() {
    use std::io::Read;
    let (dir, mut req) = fixture();
    let root = Path::new(req["project_path"].as_str().unwrap()).to_owned();
    projects::save_document_with_title_without_revision(&root,"story-main","chapter-1",
        "Skip me. <!-- PRIVATE_START\n\n---\n\nPRIVATE_END -->Visible prose. <file:///PRIVATE_LINK>\n", Some("Safe <!-- PRIVATE_HEADING -->")).unwrap();
    let chapter = Chapter::load(&root, "story-main", "chapter-1").unwrap();
    req["chapters"] = json!([{"id":"chapter-1","version":chapter.version(),"scenes":[1]}]);
    req["profile"]["title"] = json!("A title <!-- PRIVATE_TITLE -->");
    req["profile"]["byline"] = json!("[The writer](file:///PRIVATE_PATH)");
    req["profile"]["rights"] = json!("Rights <!-- PRIVATE_RIGHTS -->");
    for format in ["epub", "docx"] {
        req["format"] = json!(format);
        let review = review(&req).unwrap();
        assert!(!review.preview.contains("PRIVATE") && !review.preview.contains("Skip me"));
        assert!(review.preview.contains("Visible prose.") && review.preview.contains("The writer"));
        let output = publish(&req, &review.token, dir.path(), &format!("book.{format}")).unwrap();
        let mut zip = zip::ZipArchive::new(fs::File::open(output.path).unwrap()).unwrap();
        for i in 0..zip.len() {
            let mut member = zip.by_index(i).unwrap();
            let mut content = String::new();
            member.read_to_string(&mut content).unwrap();
            assert!(!content.contains("PRIVATE"), "{}", member.name());
        }
    }
}

/// The body need not change for a review to expire. Both profile and chapter sidecar matter.
#[test]
fn metadata_changes_expire_review_and_cannot_cross_project_boundaries() {
    let (dir, req) = fixture();
    let root = Path::new(req["project_path"].as_str().unwrap());
    let copy = review(&req).unwrap();
    let mut other = req.clone();
    other["project_id"] = json!("a-different-project");
    assert!(publish(&other, &copy.token, dir.path(), "other.md").is_err());
    let path = root.join("stories/story-main/manuscript/chapter-1.json");
    let raw = fs::read_to_string(&path).unwrap();
    fs::write(&path, raw.replace("Zulu", "Else")).unwrap();
    assert!(publish(&req, &copy.token, dir.path(), "stale.md").is_err());
    let second = review(&req).unwrap();
    fs::write(root.join("stories/story-main/publication.json"), req["profile"].to_string())
        .unwrap();
    assert!(publish(&req, &second.token, dir.path(), "changed.md").is_err());
    for file in ["changed.md", "other.md", "stale.md"] {
        assert!(!dir.path().join(file).exists());
    }
}

/// A real book includes separators and mixed file conventions. They must never add words
/// or reveal private YAML, even if the first key follows an opening comment.
#[test]
fn word_count_ignores_dividers_and_private_headers() {
    let (_dir, mut req) = fixture();
    req["profile"]["byline"] = json!("");
    let root = Path::new(req["project_path"].as_str().unwrap());
    let path = root.join("stories/story-main/manuscript/chapter-1.md");
    for newline in ["\r", "\n", "\r\n"] {
        let text =
            ["---", "# Work notes", "secret: PRIVATE", "---", "One **two**.", "---", "Three!"]
                .join(newline);
        fs::write(&path, text).unwrap();
        let copy = review(&req).unwrap();
        assert!(!copy.preview.contains("PRIVATE") && !copy.preview.contains("Work notes"));
        assert_eq!(copy.words, 3, "{}", copy.preview);
        compiler::discard(&copy.token);
    }
}
