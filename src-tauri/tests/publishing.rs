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

/// Inspect every archive part and selectable PDF text independently of the text proof.
/// lopdf's CMap reader does not support Krilla's WMode/CMapVersion metadata lines.
fn published_text(path: &str, format: &str) -> String {
    use std::io::Read;
    if matches!(format, "docx" | "epub") {
        let mut archive = zip::ZipArchive::new(fs::File::open(path).unwrap()).unwrap();
        let mut result = String::new();
        for index in 0..archive.len() {
            archive.by_index(index).unwrap().read_to_string(&mut result).unwrap();
        }
        return result;
    }
    if format != "pdf" {
        return fs::read_to_string(path).unwrap();
    }
    let mut pdf = lopdf::Document::load(path).unwrap();
    for object in pdf.objects.values_mut() {
        if let Ok(stream) = object.as_stream_mut() {
            let bytes = stream.get_plain_content().unwrap();
            if bytes.starts_with(b"%!PS-Adobe-3.0 Resource-CMap") {
                let cmap = String::from_utf8(bytes)
                    .unwrap()
                    .replace("/CMapVersion 1 def\n", "")
                    .replace("/WMode 0 def\n", "");
                stream.set_plain_content(cmap.into_bytes());
            }
        }
    }
    pdf.extract_text(&pdf.get_pages().into_keys().collect::<Vec<_>>()).unwrap()
}

/// No private path suffix, hidden title, reference key or opening field may reach any adapter.
#[test]
fn reading_copies_remove_local_references_across_markup_and_scene_boundaries() {
    let (dir, mut req) = fixture();
    let root = Path::new(req["project_path"].as_str().unwrap());
    let source = concat!(
        "\u{feff}<!-- intro -->\r\n---\n# header\rsecret: PRIVATE_HEADER\r\n...\n",
        "See [map][PRIVATE_KEY] or [public site](https://example.org/home/label).\n\n",
        r#"See \\desk\writers\PRIVATE_UNC\draft.docx"#,
        "\n\n",
        r#"Read C:\Users\Adele Smith\PRIVATE_NAME\book.txt today."#,
        "\n\n",
        r#""C:\Work in progress\PRIVATE_QUOTED\manuscript" then continue."#,
        "\n\n",
        r#"Open (C:\Program Files (x86)\PRIVATE_PAREN\book.txt) after lunch."#,
        "\n\n",
        r#"From 'C:\O'Brien\PRIVATE_QUOTE\notes.docx' earlier."#,
        "\n\n",
        r#"Send C:\Drafts\Book.v2 PRIVATE_SUFFIX.docx tomorrow."#,
        "\n\n",
        "See <file:///PRIVATE_URI/draft.md>.\n\n---\n\n",
        "[PRIVATE_KEY]: file:///PRIVATE_TARGET/map.pdf\n\nClosing."
    );
    projects::save_document_with_title_without_revision(
        root,
        "story-main",
        "chapter-1",
        source,
        None,
    )
    .unwrap();
    let chapter = Chapter::load(root, "story-main", "chapter-1").unwrap();
    req["profile"]["title"] = json!("[Harbor](file:///PRIVATE/name.md) <!--PRIVATE_TITLE-->");
    for format in ["md", "txt", "epub", "docx", "pdf"] {
        req["format"] = json!(format);
        let copy = review(&req).unwrap();
        assert_eq!(copy.public_title, "Harbor");
        assert!(!copy.preview.contains("PRIVATE"), "{}", copy.preview);
        assert!(copy.warnings.iter().any(|s| s.contains("local file path")));
        assert!(!copy.warnings.iter().any(|s| s.contains("no definition")));
        let path = publish(&req, &copy.token, dir.path(), &format!("book.{format}")).unwrap().path;
        let text = published_text(&path, format);
        assert!(!text.contains("PRIVATE"), "{format}: {text}");
        for word in
            ["map", "public", "today", "continue", "lunch", "earlier", "tomorrow", "Closing"]
        {
            assert!(text.contains(word), "{format} missing {word}: {text}");
        }
    }
    req["format"] = json!("txt");
    for index in 0..=1 {
        req["chapters"] = json!([{"id":"chapter-1","version":chapter.version(),"scenes":[index]}]);
        let copy = review(&req).unwrap();
        assert_eq!(copy.preview.contains("map"), index == 0);
        assert_eq!(copy.preview.contains("Closing"), index == 1);
        assert!(!copy.preview.contains("PRIVATE"));
        assert!(!copy.warnings.iter().any(|s| s.contains("no definition")));
        compiler::discard(&copy.token);
    }
}

/// Ambiguous prose stays visible with an explicit warning. Unknown reference keys stay private.
#[test]
fn opening_clock_time_and_unresolved_link_get_reviewed_without_exposing_the_key() {
    let (_dir, mut req) = fixture();
    req["format"] = json!("txt");
    let root = Path::new(req["project_path"].as_str().unwrap());
    let path = root.join("stories/story-main/manuscript/chapter-1.md");
    fs::write(
        &path,
        "---\nAt 8:30, they met.\n---\nSee [map][PRIVATE_KEY] or https://example.org/home/news.",
    )
    .unwrap();
    let copy = review(&req).unwrap();
    assert!(copy.preview.contains("At 8:30, they met."));
    assert!(copy.preview.contains("See map or https://example.org/home/news."));
    assert!(!copy.preview.contains("PRIVATE_KEY"));
    assert!(copy.warnings.iter().any(|w| w.contains("no definition")));
    assert!(copy.warnings.iter().any(|w| w.contains("opening divider")));
    compiler::discard(&copy.token);
}

/// Compare semantic spans, not the exact Markdown punctuation chosen for each delimiter.
#[test]
fn reading_markdown_preserves_nested_emphasis_literal_code_and_verse() {
    use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
    let (_dir, req) = fixture();
    let root = Path::new(req["project_path"].as_str().unwrap());
    let prose = concat!(
        "**Outer *nested* end** and *outer **inner** end*.\n\n",
        "1\\. Literal number  \nNext verse\n\n",
        "~~gone~~ and `&copy;`, ``a`b`` and \\&copy;."
    );
    fs::write(root.join("stories/story-main/manuscript/chapter-1.md"), prose).unwrap();
    let copy = review(&req).unwrap();
    // Ignore parser-specific splitting of literal escapes, preserving emphasis and breaks.
    let spans = |s: &str| {
        let mut out = Vec::new();
        let (mut bold, mut italic, mut strike) = (0, 0, 0);
        for event in Parser::new_ext(s, Options::ENABLE_STRIKETHROUGH) {
            match event {
                Event::Start(Tag::Strong) => bold += 1,
                Event::End(TagEnd::Strong) => bold -= 1,
                Event::Start(Tag::Emphasis) => italic += 1,
                Event::End(TagEnd::Emphasis) => italic -= 1,
                Event::Start(Tag::Strikethrough) => strike += 1,
                Event::End(TagEnd::Strikethrough) => strike -= 1,
                Event::HardBreak => out.push(('\n', bold, italic, strike, false)),
                Event::Text(value) => {
                    out.extend(value.chars().map(|c| (c, bold, italic, strike, false)))
                }
                Event::Code(value) => {
                    out.extend(value.chars().map(|c| (c, bold, italic, strike, true)))
                }
                Event::Start(Tag::List(_)) => panic!("Literal number turned into a list"),
                _ => {}
            }
        }
        out
    };
    let body = copy.preview.split_once("# I. Zulu\n\n").unwrap().1;
    assert_eq!(spans(body), spans(prose));
    compiler::discard(&copy.token);
}

/// Rich proofs and both XML adapters should agree about styles, hierarchy and item boundaries.
#[test]
fn rich_editions_preserve_subheadings_and_do_not_fuse_list_items() {
    let (dir, mut req) = fixture();
    let path = Path::new(req["project_path"].as_str().unwrap())
        .join("stories/story-main/manuscript/chapter-1.md");
    fs::write(
        path,
        "# Subheading\n\n~~gone~~ and `code`.\n\n1. alpha\n   - beta\n   - gamma\n2. delta",
    )
    .unwrap();
    for format in ["md", "txt", "epub", "docx", "pdf"] {
        req["format"] = json!(format);
        let copy = review(&req).unwrap();
        assert!(copy.preview.contains("alpha\n\nbeta"), "{}", copy.preview);
        if matches!(format, "pdf" | "txt") {
            assert!(copy.warnings.iter().any(|w| w.contains("struck-through")));
        }
        let path =
            publish(&req, &copy.token, dir.path(), &format!("fidelity.{format}")).unwrap().path;
        let text = published_text(&path, format);
        assert!(!text.contains("alphabeta"));
        if format == "docx" || format == "epub" {
            let proof = serde_json::to_value(&copy.styles).unwrap();
            let spans = proof.as_array().unwrap();
            assert!(spans.iter().any(|s| s["heading"] == 2));
            assert!(spans.iter().any(|s| s["code"] == true));
            assert!(spans.iter().any(|s| s["strike"] == true));
            if format == "docx" {
                assert!(text.contains(r#"<w:pStyle w:val="Heading2"/>"#));
                assert!(text.contains("<w:strike/>") && text.contains("Consolas"));
            } else {
                assert!(text.contains("<h2>Subheading</h2>"));
                assert!(text.contains("<s>gone</s>") && text.contains("<code>code</code>"));
            }
        }
    }
}
