// Exercises Export Project Content service behavior below the Tauri command layer.
use std::{fs, path::Path};

use serde_json::json;
use storytelling_ai_canvas_lib::models::document_store_create_stories::CreateStoryRequest;
use storytelling_ai_canvas_lib::models::import_export::ExportProjectContentRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_categories::CreateWorldCategoryRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_entries::CreateWorldEntryRequest;
use storytelling_ai_canvas_lib::models::world_store_edit_world_entries::UpdateWorldEntryRequest;
use storytelling_ai_canvas_lib::services::document_store::create_stories::create_story;
use storytelling_ai_canvas_lib::services::import_export::project_content::export_project_content;
use storytelling_ai_canvas_lib::services::import_export::{editable, Job};
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::world_store::create_world_categories::create_world_category;
use storytelling_ai_canvas_lib::services::world_store::create_world_entries::create_world_entry;
use storytelling_ai_canvas_lib::services::world_store::edit_world_entries::update_world_entry;

/// Checks that service exports manuscripts and world entries to clean markdown.
#[test]
fn service_exports_manuscripts_and_world_entries_to_clean_markdown() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Export Project").expect("create");
    project_lifecycle::save_document_with_title_without_revision(
        &project.path,
        "story-main",
        "chapter-1",
        "The bridge bell rang twice.",
        Some("Bridge Memory"),
    )
    .expect("save manuscript");
    let category = create_world_category(CreateWorldCategoryRequest {
        project_path: project.path.clone(),
        name: "Location".to_string(),
        plural_name: Some("Locations".to_string()),
        icon_key: "globe".to_string(),
        accent_color: "#7aa9d6".to_string(),
    })
    .expect("category")
    .category;
    let entry = create_world_entry(CreateWorldEntryRequest {
        project_path: project.path.clone(),
        category_id: category.id.clone(),
        name: "Bell Theatre".to_string(),
        status: "canon".to_string(),
        summary: "A daylight theatre.".to_string(),
    })
    .expect("entry")
    .entry;
    update_world_entry(UpdateWorldEntryRequest {
        project_path: project.path.clone(),
        entry_id: entry.id.clone(),
        category_id: category.id,
        name: entry.name.clone(),
        aliases: Vec::new(),
        status: "canon".to_string(),
        summary: "A daylight theatre.".to_string(),
        notes: "Only certified dancers perform under the glass roof.".to_string(),
        facts: Vec::new(),
    })
    .expect("save entry");

    // Notes exchange must neither parse unrelated private facts nor copy them into the package.
    fs::write(
        Path::new(&project.path).join(format!("world/entries/{}.facts.jsonl", entry.id)),
        "unreadable private evidence",
    )
    .unwrap();
    let output = tempfile::tempdir().expect("export output");
    fs::write(output.path().join("manifest.json"), "unrelated").unwrap();
    let result = export_project_content(ExportProjectContentRequest {
        project_path: project.path.clone(),
        target_path: output.path().to_string_lossy().to_string(),
        include_manuscripts: true,
        include_world_entries: true,
        story_ids: Vec::new(),
        document_ids: Vec::new(),
        world_entry_ids: Vec::new(),
    })
    .expect("export");

    assert_eq!(result.exported_files.len(), 2);
    assert!(result.skipped.is_empty());
    let package = Path::new(&result.package.target_path);
    assert_eq!(package.parent(), Some(output.path()));
    assert_eq!(fs::read_to_string(output.path().join("manifest.json")).unwrap(), "unrelated");
    let manifest: editable::Manifest =
        serde_json::from_slice(&fs::read(package.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(manifest.files[0].title, "Bridge Memory");
    assert_eq!(manifest.files[1].title, "Bell Theatre");
    assert_eq!(manifest.files[1].summary.as_deref(), Some("A daylight theatre."));
    assert_eq!(
        fs::read_to_string(package.join(&manifest.files[0].path)).unwrap(),
        "The bridge bell rang twice."
    );
    assert_eq!(
        fs::read_to_string(package.join(&manifest.files[1].path)).unwrap(),
        "Only certified dancers perform under the glass roof."
    );
    assert_eq!(fs::read_dir(package.join("world")).unwrap().count(), 1);
    let selection = selected(&project.path, output.path());
    let job = Job::default();
    let public = editable::review(selection.clone(), &job).unwrap();
    assert_eq!(public.files.len(), 1);
    assert_eq!(public.files[0].kind, "manuscript");
    let result = editable::apply(
        editable::ApplyRequest { selection: selection.clone(), token: public.token },
        &job,
    )
    .unwrap();
    let public_root = Path::new(&result.package.target_path);
    assert_ne!(public_root, package);
    assert!(!public_root.join("world").exists());
    assert!(!fs::read_to_string(public_root.join("manifest.json"))
        .unwrap()
        .contains("Bell Theatre"));

    // A same-length world edit invalidates the previous review even without a metadata write.
    let mut private = selection;
    private.name = "World".into();
    private.include_world_entries = true;
    private.world_entry_ids.push(entry.id);
    let review = editable::review(private.clone(), &job).unwrap();
    let notes = Path::new(&project.path).join(entry.notes_path);
    fs::write(&notes, fs::read_to_string(&notes).unwrap().replace("glass", "stone")).unwrap();
    assert!(editable::apply(
        editable::ApplyRequest { selection: private, token: review.token },
        &job
    )
    .is_err());
    assert!(!output.path().join("World").exists());
}

/// Checks that service reports requested export items that do not exist.
#[test]
fn service_reports_requested_export_items_that_do_not_exist() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Missing Export").expect("create");
    let output = tempfile::tempdir().expect("export output");

    let result = export_project_content(ExportProjectContentRequest {
        project_path: project.path,
        target_path: output.path().to_string_lossy().to_string(),
        include_manuscripts: true,
        include_world_entries: false,
        story_ids: Vec::new(),
        document_ids: vec!["missing-chapter".to_string()],
        world_entry_ids: Vec::new(),
    })
    .expect("export");

    assert!(result.skipped.iter().any(|notice| {
        notice.item_id.as_deref() == Some("missing-chapter") && notice.reason.contains("manuscript")
    }));
    assert_eq!(result.package.status, "skipped");
    assert!(fs::read_dir(output.path()).unwrap().next().is_none());
}

/// Serialize the exact request visible at the desktop boundary for each disposable project.
fn selected(root: &str, parent: &Path) -> editable::Request {
    let workspace = project_lifecycle::read_workspace(root).unwrap();
    serde_json::from_value(json!({
        "project_path":root,"project_id":workspace.project_id,"parent":parent,"name":"Share",
        "chapters":[{"story_id":"story-main","id":"chapter-1"}],
        "world_entry_ids":[],"include_world_entries":false
    }))
    .unwrap()
}

/// The default API and the explicit UI selection both exclude world data unless requested.
#[test]
fn empty_or_malformed_scopes_never_expand_to_the_whole_project() {
    let temp = tempfile::tempdir().unwrap();
    let p = project_lifecycle::create_project(temp.path(), "Scope").unwrap().path;
    let legacy: ExportProjectContentRequest = serde_json::from_value(json!({"project_path":p,
        "target_path":temp.path()}))
    .unwrap();
    assert!(!legacy.include_world_entries);
    let mut blank = legacy;
    blank.document_ids = vec![" ".into()];
    assert!(export_project_content(blank).is_err());
    let selected = selected(&p, temp.path());
    let job = Job::default();
    let mut empty = selected.clone();
    empty.chapters.clear();
    assert!(editable::review(empty, &job).is_err());
    let mut stale = selected.clone();
    stale.chapters[0].story_id = "unknown".into();
    assert!(editable::review(stale, &job).is_err());
    let mut changed = selected.clone();
    changed.world_entry_ids.push("secret".into());
    assert!(editable::review(changed, &job).is_err());
    let mut duplicate = selected.clone();
    duplicate.chapters.push(selected.chapters[0].clone());
    assert!(editable::review(duplicate, &job).is_err());
    let mut unsafe_path = selected.clone();
    unsafe_path.parent = p;
    assert!(editable::review(unsafe_path, &job).is_err());
    for name in ["..", "CON", "aux.txt", "name.", "nested/folder", "LPT1", "x:y"] {
        let mut bad = selected.clone();
        bad.name = name.into();
        assert!(editable::review(bad, &job).is_err(), "accepted {name}");
    }
    assert!(!temp.path().join("Share").exists());
}

/// A changed body, changed options, a missing sidecar or a competing writer voids approval.
#[test]
fn reviewed_export_rechecks_body_metadata_and_destination() {
    let temp = tempfile::tempdir().unwrap();
    let p = project_lifecycle::create_project(temp.path(), "Guard").unwrap().path;
    let selection = selected(&p, temp.path());
    let job = Job::default();
    let target = temp.path().join("Share");
    let source = Path::new(&p).join("stories/story-main/manuscript/chapter-1.md");
    let check = |request: editable::Request, token: String| {
        editable::apply(editable::ApplyRequest { selection: request, token }, &job)
    };
    fs::write(&source, "AAAA").unwrap();
    let approval = editable::review(selection.clone(), &job).unwrap();
    let mut changed = selection.clone();
    changed.name = "Other".into();
    assert!(check(changed, approval.token.clone()).is_err());
    assert!(!temp.path().join("Other").exists());
    fs::write(&source, "BBBB").unwrap();
    assert!(check(selection.clone(), approval.token).is_err());
    let approval = editable::review(selection.clone(), &job).unwrap();
    let sidecar = source.with_extension("json");
    let raw = fs::read_to_string(&sidecar).unwrap();
    fs::write(&sidecar, format!("{raw} ")).unwrap();
    assert!(check(selection.clone(), approval.token).is_err());
    assert!(!target.exists());
    let approval = editable::review(selection.clone(), &job).unwrap();
    fs::create_dir(&target).unwrap();
    fs::write(target.join("manifest.json"), "reserved").unwrap();
    assert!(check(selection, approval.token).is_err());
    assert_eq!(fs::read_to_string(target.join("manifest.json")).unwrap(), "reserved");
    assert_eq!(fs::read_dir(&target).unwrap().count(), 1);
}

/// A portable manifest owns ordering and title metadata even for equal names and local IDs.
#[test]
fn selected_order_duplicate_ids_and_authored_markdown_are_lossless() {
    let temp = tempfile::tempdir().unwrap();
    let p = project_lifecycle::create_project(temp.path(), "Book One").unwrap().path;
    let other = create_story(CreateStoryRequest {
        project_path: p.clone(),
        name: "Book-One".into(),
        kind: "story".into(),
        status: "draft".into(),
        timeline_anchor: None,
        logline: String::new(),
    })
    .unwrap()
    .story;
    let special = "# B\r\n\r\n    一  \r\n<!-- private -->\n[Appendix](side.md)\n\n";
    for (id, content) in [("story-main", "    First.  \n\n"), (other.id.as_str(), special)] {
        project_lifecycle::save_document_with_title_without_revision(
            &p,
            id,
            "chapter-1",
            content,
            Some("星辰"),
        )
        .unwrap();
    }
    let mut selection = selected(&p, temp.path());
    let mut other_chapter = selection.chapters[0].clone();
    other_chapter.story_id = other.id.clone();
    selection.chapters.insert(0, other_chapter);
    let job = Job::default();
    let review = editable::review(selection.clone(), &job).unwrap();
    assert_eq!(review.files[0].story_id.as_deref(), Some(other.id.as_str()));
    assert_eq!(review.files[1].story_id.as_deref(), Some("story-main"));
    assert_ne!(review.files[0].path, review.files[1].path);
    assert!(review.files[0].path.contains("星辰"));
    assert!(review.warnings.iter().any(|s| s.contains("link")));
    assert!(review.warnings.iter().any(|s| s.contains("comment")));
    let result =
        editable::apply(editable::ApplyRequest { selection, token: review.token }, &job).unwrap();
    let out = Path::new(&result.package.target_path);
    let inventory = fs::read_to_string(out.join("manifest.json")).unwrap();
    assert!(!inventory.contains("target_path"));
    assert!(!inventory.contains("Book One"));
    let m: editable::Manifest = serde_json::from_str(&inventory).unwrap();
    assert_eq!(m.files, review.files);
    assert_eq!(m.files[0].order, 1);
    assert_eq!(m.files[1].order, 2);
    for (file, body) in m.files.iter().zip([special, "    First.  \n\n"]) {
        assert!(!file.path.contains('\\'));
        assert_eq!(file.title, "星辰");
        assert_eq!(fs::read_to_string(out.join(&file.path)).unwrap(), body);
    }
}
