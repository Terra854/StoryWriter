// Exercises Inline Entity Links service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::context_inline_entity_links::{
    CreateEntityLinkRequest, ListEntityLinksRequest, RemoveEntityLinkRequest,
};
use storytelling_ai_canvas_lib::models::world_store_create_world_categories::CreateWorldCategoryRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_entries::CreateWorldEntryRequest;
use storytelling_ai_canvas_lib::services::context::inline_entity_links::{
    create_entity_link, list_entity_links, remove_entity_link,
};
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::world_store::create_world_categories::create_world_category;
use storytelling_ai_canvas_lib::services::world_store::create_world_entries::create_world_entry;

/// Checks that stores and removes entity links in document metadata.
#[test]
fn stores_and_removes_entity_links_in_document_metadata() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Linked Manuscript").expect("create");
    let category = create_world_category(CreateWorldCategoryRequest {
        project_path: project.path.clone(),
        name: "Character".to_string(),
        plural_name: Some("Characters".to_string()),
        icon_key: "user".to_string(),
        accent_color: "#d8a76f".to_string(),
    })
    .expect("category")
    .category;
    let entry = create_world_entry(CreateWorldEntryRequest {
        project_path: project.path.clone(),
        category_id: category.id,
        name: "Lyra".to_string(),
        status: "draft".to_string(),
        summary: String::new(),
    })
    .expect("entry")
    .entry;
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "Lyra opened the gate.",
    )
    .expect("save doc");

    let linked = create_entity_link(CreateEntityLinkRequest {
        project_path: project.path.clone(),
        story_id: "story-main".to_string(),
        document_id: "chapter-1".to_string(),
        entry_id: entry.id,
        range_start: 0,
        range_end: 4,
        text: None,
    })
    .expect("create link");

    assert_eq!(linked.links.len(), 1);
    assert_eq!(linked.links[0].text, "Lyra");
    assert_eq!(linked.workspace.documents[0].entity_links.len(), 1);

    let listed = list_entity_links(ListEntityLinksRequest {
        project_path: project.path.clone(),
        story_id: "story-main".to_string(),
        document_id: "chapter-1".to_string(),
    })
    .expect("list links");
    assert_eq!(listed.links.len(), 1);

    let removed = remove_entity_link(RemoveEntityLinkRequest {
        project_path: project.path,
        story_id: "story-main".to_string(),
        document_id: "chapter-1".to_string(),
        link_id: listed.links[0].id.clone(),
    })
    .expect("remove link");
    assert!(removed.links.is_empty());
}

/// Verify one occurrence through Unicode edits, competing saves and retirement of its target.
/// The read path must validate external changes without writing a repair over the author's work.
#[test]
fn exact_links_survive_only_verifiable_moves_and_keep_the_original_target() {
    use storytelling_ai_canvas_lib::models::context_inline_entity_links::BindEntityLinkRequest;
    use storytelling_ai_canvas_lib::models::world_store_delete_world_entries::DeleteWorldEntryRequest;
    use storytelling_ai_canvas_lib::services::context::inline_entity_links::bind_entity_link;
    use storytelling_ai_canvas_lib::services::world_store::delete_world_entries::delete_world_entry;
    let parent = tempfile::tempdir().unwrap();
    let project = project_lifecycle::create_project(parent.path(), "Anchors").unwrap();
    let root = &project.path;
    let category = create_world_category(CreateWorldCategoryRequest {
        project_path: root.clone(),
        name: "Character".into(),
        plural_name: None,
        icon_key: "user".into(),
        accent_color: "#ffffff".into(),
    })
    .unwrap()
    .category;
    let entry = || {
        create_world_entry(CreateWorldEntryRequest {
            project_path: root.clone(),
            category_id: category.id.clone(),
            name: "Nara".into(),
            status: "draft".into(),
            summary: String::new(),
        })
        .unwrap()
        .entry
    };
    let first = entry();
    let save = |text: &str| {
        project_lifecycle::save_document(root, "story-main", "chapter-1", text).unwrap()
    };
    let original = "🌊 Élan. Nara rang.";
    let saved = save(original);
    let request = BindEntityLinkRequest {
        replace_link_id: None,
        expected_disk_version: saved.disk_version.unwrap(),
        link: CreateEntityLinkRequest {
            project_path: root.clone(),
            story_id: "story-main".into(),
            document_id: "chapter-1".into(),
            range_start: 9,
            range_end: 13,
            text: Some("Nara".into()),
            entry_id: first.id.clone(),
        },
    };
    let mut invalid = request.clone();
    invalid.link.text = Some("Xara".into());
    assert!(bind_entity_link(invalid).is_err());
    let mut inside = request.clone();
    inside.link.range_start = 1;
    assert!(bind_entity_link(inside).is_err());
    let bound = bind_entity_link(request.clone()).unwrap();
    assert_eq!(bound.links[0].anchor.as_ref().unwrap().quote, "Nara");
    assert!(bind_entity_link(request.clone()).unwrap_err().contains("save_conflict"));
    let moved = save(&format!("Seven. {original}"));
    assert_eq!(moved.entity_links[0].range_start, 16);
    let body = std::path::Path::new(root).join("stories/story-main/manuscript/chapter-1.md");
    let meta = body.with_extension("json");
    let bytes = std::fs::read(&meta).unwrap();
    std::fs::write(&body, "Naru rang.").unwrap();
    let read = || {
        project_lifecycle::read_document(root, "story-main", "chapter-1")
            .unwrap()
            .entity_links
            .remove(0)
    };
    assert_eq!(read().status, "changed");
    assert_eq!(std::fs::read(&meta).unwrap(), bytes);
    save("Naru rang.");
    assert_eq!(save(original).entity_links[0].range_start, 9);
    assert_eq!(save(&format!("{original} {original}")).entity_links[0].status, "ambiguous");
    // The author can select the later ambiguous occurrence without leaving the old
    // unresolved link attached to both passages.
    let repeated = read();
    let mut second = request.clone();
    second.replace_link_id = Some(repeated.id.clone());
    second.expected_disk_version =
        project_lifecycle::read_document(root, "story-main", "chapter-1")
            .unwrap()
            .disk_version
            .unwrap();
    second.link.range_start += original.encode_utf16().count() + 1;
    second.link.range_end = second.link.range_start + 4;
    let rebound = bind_entity_link(second).unwrap();
    assert_eq!(rebound.links.len(), 1);
    assert_eq!(rebound.links[0].id, repeated.id);
    assert_eq!(rebound.links[0].status, "verified");
    // Removing the explicitly selected later copy must not move its owner to the
    // earlier copy. Restore the bound occurrence before testing a missing entry.
    assert_eq!(save(original).entity_links[0].status, "ambiguous");
    assert_eq!(read().anchor, rebound.links[0].anchor);
    assert_eq!(save(&format!("{original} {original}")).entity_links[0].status, "verified");
    delete_world_entry(DeleteWorldEntryRequest {
        project_path: root.clone(),
        entry_id: first.id.clone(),
    })
    .unwrap();
    assert_eq!(read().status, "missing");
    assert_ne!(entry().id, first.id);
    assert_eq!(read().status, "missing");
    assert_eq!(read().entry_id, first.id);
}

/// A shared alias has no automatic winner, even after hiding one suggestion.
#[test]
fn alias_collisions_do_not_depend_on_order_or_dismissal() {
    use std::collections::HashSet;
    use storytelling_ai_canvas_lib::models::world_entry::WorldEntry;
    use storytelling_ai_canvas_lib::services::context::automatic_suggestions_projection::project_automatic_context_entries;
    let entry = |id: &str| WorldEntry {
        id: id.into(),
        project_id: "p".into(),
        category_id: "c".into(),
        name: id.into(),
        aliases: vec!["Nara".into()],
        status: "draft".into(),
        summary: String::new(),
        notes_path: String::new(),
        pinned: false,
    };
    for entries in [[entry("one"), entry("two")], [entry("two"), entry("one")]] {
        let suggestions = project_automatic_context_entries(
            &entries,
            "İ 🌊 Nara",
            "",
            "",
            &HashSet::new(),
            &HashSet::from(["two".to_string()]),
        );
        assert!(suggestions.is_empty());
    }
}

/// Legacy byte ranges become UTF-16 only after confirming the precise original substring.
/// The conversion happens in memory until an author explicitly saves the chapter.
#[test]
fn legacy_bytes_are_projected_without_changing_the_file() {
    let parent = tempfile::tempdir().unwrap();
    let project = project_lifecycle::create_project(parent.path(), "Legacy").unwrap();
    let body = "🌊 Élan. Nara rang.";
    project_lifecycle::save_document(&project.path, "story-main", "chapter-1", body).unwrap();
    let path =
        std::path::Path::new(&project.path).join("stories/story-main/manuscript/chapter-1.json");
    let mut data: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    let byte = body.find("Nara").unwrap();
    data["entity_links"] = serde_json::json!([
        {"id":"old","document_id":"chapter-1","entry_id":"retired","text":"Nara","range_start":byte,"range_end":byte+4},
        {"id":"wrong","document_id":"chapter-1","entry_id":"retired","text":"Nara","range_start":1,"range_end":5}
    ]);
    let bytes = serde_json::to_vec(&data).unwrap();
    std::fs::write(&path, &bytes).unwrap();
    let links = project_lifecycle::read_document(&project.path, "story-main", "chapter-1")
        .unwrap()
        .entity_links;
    assert_eq!((links[0].range_start, links[0].range_end), (9, 13));
    assert_eq!(links[0].status, "missing");
    assert_eq!(links[1].status, "unresolved");
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}

/// Bind choices at distinct repeated names, preserve private extensions and never report
/// failure after a committed update just because a different story cannot be refreshed.
#[test]
fn repeated_links_survive_deletion_restore_and_unrelated_damage() {
    use storytelling_ai_canvas_lib::models::context_inline_entity_links::BindEntityLinkRequest;
    use storytelling_ai_canvas_lib::services::context::inline_entity_links::bind_entity_link;
    let parent = tempfile::tempdir().unwrap();
    let project = project_lifecycle::create_project(parent.path(), "Collisions").unwrap();
    let root = &project.path;
    let category = create_world_category(CreateWorldCategoryRequest {
        project_path: root.clone(),
        name: "Character".into(),
        plural_name: None,
        icon_key: "user".into(),
        accent_color: "#ffffff".into(),
    })
    .unwrap()
    .category;
    let entry = |name: &str| {
        create_world_entry(CreateWorldEntryRequest {
            project_path: root.clone(),
            category_id: category.id.clone(),
            name: name.into(),
            status: "draft".into(),
            summary: String::new(),
        })
        .unwrap()
        .entry
        .id
    };
    let first = entry("Captain");
    let second = entry("General");
    let save =
        |s: &str| project_lifecycle::save_document(root, "story-main", "chapter-1", s).unwrap();
    let read = || project_lifecycle::read_document(root, "story-main", "chapter-1").unwrap();
    let raw = "Captain Nara went east. General Nara went west.";
    save(raw);
    let bind = |start: usize, id: &str| BindEntityLinkRequest {
        replace_link_id: None,
        expected_disk_version: read().disk_version.unwrap(),
        link: CreateEntityLinkRequest {
            project_path: root.clone(),
            story_id: "story-main".into(),
            document_id: "chapter-1".into(),
            entry_id: id.into(),
            range_start: start,
            range_end: start + 4,
            text: Some("Nara".into()),
        },
    };
    bind_entity_link(bind(8, &first)).unwrap();
    let meta = std::path::Path::new(root).join("stories/story-main/manuscript/chapter-1.json");
    let fields =
        || serde_json::from_slice::<serde_json::Value>(&std::fs::read(&meta).unwrap()).unwrap();
    let mut original = fields();
    original["entity_links"][0]["custom"] = serde_json::json!({"flag":true});
    original["entity_links"][0]["anchor"]["source"]["custom"] = serde_json::json!(7);
    std::fs::write(&meta, serde_json::to_vec(&original).unwrap()).unwrap();
    let request = bind(raw.rfind("Nara").unwrap(), &second);
    // A stale UI may still know the correct document version. Project identity must be
    // checked before even inspecting a journal belonging to a replacement folder.
    let workspace = project_lifecycle::read_workspace(std::path::Path::new(root)).unwrap();
    let owner = storytelling_ai_canvas_lib::models::context_inline_entity_links::LinkReviewOwner {
        project_id: workspace.project_id,
        resolved_root: workspace.resolved_root,
    };
    let before = std::fs::read(&meta).unwrap();
    for mut stale in [owner.clone(), owner.clone()].into_iter().enumerate() {
        if stale.0 == 0 {
            stale.1.project_id.push_str("-replacement");
        } else {
            stale.1.resolved_root.push_str("-redirected");
        }
        assert!(storytelling_ai_canvas_lib::cmd::context_inline_entity_links::bind_entity_link(
            request.clone(),
            stale.1
        )
        .is_err());
        assert_eq!(std::fs::read(&meta).unwrap(), before);
    }
    let sibling = std::path::Path::new(root).join("stories/broken");
    std::fs::create_dir(&sibling).unwrap();
    std::fs::write(sibling.join("story.json"), "{").unwrap();
    let ack = storytelling_ai_canvas_lib::cmd::context_inline_entity_links::bind_entity_link(
        request.clone(),
        owner,
    )
    .unwrap();
    assert_eq!(ack.links.len(), 2);
    assert_eq!(ack.disk_version, read().disk_version.unwrap());
    assert!(bind_entity_link(request).is_err());
    assert_eq!(read().entity_links.len(), 2);
    save("Captain Nara went east.");
    let changed = read().entity_links;
    assert_ne!(changed[1].status, "verified");
    assert_eq!(changed[1].anchor, ack.links[1].anchor);
    save(raw);
    let restored = read().entity_links;
    assert_eq!(restored, ack.links);
    assert_eq!(fields()["entity_links"][0]["custom"]["flag"], true);
    assert_eq!(fields()["entity_links"][0]["anchor"]["source"]["custom"], 7);
}
