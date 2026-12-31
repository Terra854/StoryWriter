//! Offline retrieval and cache regressions use disposable projects and exact source identities.
use super::{
    memory::{search_story_memory, semantic_search, validate_story_evidence},
    retrieval::{rank_passages, RankedSource},
};
use crate::{
    models::{
        search_result::{SearchLoadedDocument, StoryMemoryRequest, ValidateStoryEvidenceRequest},
        story_memory::{SourceDependency, SourceKey},
    },
    services::project_store::project_lifecycle::{create_project, read_workspace, save_document},
};
use std::{fs, path::Path};

/// Use the production default request shape, independent of Tauri and model profiles.
fn query(project: &str, text: &str) -> StoryMemoryRequest {
    serde_json::from_value(serde_json::json!({"project_path":project,"query":text})).unwrap()
}

/// A fixed encoder makes the authorized corpus observable without requiring downloaded weights.
/// Check paging, UTF-16 navigation, draft preference and cancellation during passage scoring.
#[test]
fn semantic_search_only_scores_current_permitted_passages() {
    let parent = tempfile::tempdir().unwrap();
    let project = create_project(parent.path(), "Meaning").unwrap();
    save_document(&project.path, "story-main", "chapter-1", "Saved private cargo.").unwrap();
    let mut request = query(&project.path, "automobile");
    assert!(!request.semantic);
    request.semantic = true;
    request.page_size = 1;
    request.filters.story_ids = vec!["story-main".into()];
    request.loaded_documents.push(SearchLoadedDocument {
        story_id: "story-main".into(),
        document_id: "chapter-1".into(),
        title: "Dawn".into(),
        content: "🌊 Waves.\r\nA blue car. A truck.".into(),
        target_type: None,
    });
    let encode = |text: &str| {
        assert!(!text.contains("private cargo"));
        match text {
            "automobile" | "A blue car." => vec![1.0, 0.0],
            "A truck." => vec![0.8, 0.6],
            _ => vec![0.0, 1.0],
        }
    };
    let search =
        |request: &StoryMemoryRequest| semantic_search(request, &|| Ok(()), &encode).unwrap();
    let first = search(&request);
    assert_eq!((first.total, first.returned, first.page), (2, 1, 1));
    let item = &first.results[0];
    assert_eq!(item.anchor.quote, "A blue car.");
    assert_eq!(item.anchor.start, "🌊 Waves.\r\n".encode_utf16().count());
    assert!(item.reason.contains("Semantic match"));
    assert_eq!(item.anchor.source.story_id.as_deref(), Some("story-main"));
    assert_eq!((first.coverage.reindexed, first.coverage.reused), (0, 0));
    let validation = ValidateStoryEvidenceRequest {
        project_path: project.path.clone(),
        loaded_documents: request.loaded_documents.clone(),
        anchors: vec![item.anchor.clone()],
        ..Default::default()
    };
    assert_eq!(validate_story_evidence(validation).unwrap().results[0].status, "current");
    request.page = 2;
    let second = search(&request);
    assert_eq!(second.results[0].anchor.quote, "A truck.");
    assert!(second.results[0].score < item.score);
    let stopped = std::cell::Cell::new(false);
    let result = semantic_search(
        &request,
        &|| if stopped.get() { Err("search_cancelled".into()) } else { Ok(()) },
        &|text| {
            if text == "A blue car." {
                stopped.set(true);
            }
            assert_ne!(text, "A truck.");
            encode(text)
        },
    );
    assert_eq!(result.unwrap_err(), "search_cancelled");
    let mut literal = request.clone();
    literal.semantic = false;
    assert_eq!(search_story_memory(literal).unwrap().total, 0);
    request.page = 1;
    request.allowed_sources = Some(vec![]);
    let forbidden = semantic_search(&request, &|| Ok(()), &|text| {
        assert_eq!(text, "automobile");
        encode(text)
    })
    .unwrap();
    assert_eq!((forbidden.total, forbidden.coverage.searched), (0, 0));
    request.allowed_sources = None;
    request.filters.story_ids = vec!["not-selected".into()];
    assert_eq!(search(&request).total, 0);
    request.filters.story_ids.clear();
    request.loaded_documents[0].content.clear();
    assert_eq!(search(&request).total, 0);
    assert!(semantic_search(&request, &|| Ok(()), &|_| vec![]).unwrap_err().contains("query"));
}

/// The query always runs anew. A page change, external edit, undo or overlay must
/// produce exactly the same evidence as a fresh encoder over the current snapshot.
#[test]
fn semantic_pages_reuse_only_saved_bytes_and_rebuild_coordinates() {
    let parent = tempfile::tempdir().unwrap();
    let project = create_project(parent.path(), "Warm passages").unwrap();
    let root = Path::new(&project.path);
    let original = "🌊 Tide.\r\nA red car. A big truck.";
    save_document(root, "story-main", "chapter-1", original).unwrap();
    let workspace = read_workspace(root).unwrap();
    let doc = &workspace.documents[0];
    let body = root.join(&doc.content_path);
    let mut request = query(&project.path, "vehicle");
    request.filters.story_ids = vec!["story-main".into()];
    request.page_size = 1;
    let calls = std::cell::RefCell::new(Vec::new());
    let search = |q: &StoryMemoryRequest| {
        calls.borrow_mut().clear();
        semantic_search(q, &|| Ok(()), &|text| {
            calls.borrow_mut().push(text.to_owned());
            match text {
                "vehicle" | "A red car." | "A tan car." => vec![1.0, 0.0],
                "A big truck." => vec![0.8, 0.6],
                _ => vec![0.0, 1.0],
            }
        })
        .unwrap()
    };
    let first = search(&request);
    assert_eq!(first.total, 2);
    assert_eq!(first.coverage.reindexed, 4);
    request.page = 2;
    let second = search(&request);
    assert_eq!(second.results[0].anchor.quote, "A big truck.");
    assert_eq!(second.coverage.reused, 4);
    assert_eq!(*calls.borrow(), ["vehicle"]);
    request.page = 1;
    fs::write(&body, original.replace("red", "tan")).unwrap();
    let replaced = search(&request);
    assert_eq!(*calls.borrow(), ["vehicle", "A tan car."]);
    assert_eq!((replaced.coverage.reindexed, replaced.coverage.reused), (1, 3));
    assert_eq!(replaced.results[0].anchor.quote, "A tan car.");
    fs::write(&body, format!("🌙 Night. {original}")).unwrap();
    let shifted = search(&request);
    assert_eq!(*calls.borrow(), ["vehicle", "🌙 Night."]);
    let anchor = &shifted.results[0].anchor;
    assert_eq!(anchor.start, "🌙 Night. 🌊 Tide.\r\n".encode_utf16().count());
    assert_ne!(anchor.version, first.results[0].anchor.version);
    // An identical open draft supplies an independent, deliberately uncached baseline.
    request.loaded_documents.push(SearchLoadedDocument {
        story_id: doc.story_id.clone(),
        document_id: doc.id.clone(),
        title: doc.title.clone(),
        content: fs::read_to_string(&body).unwrap(),
        target_type: None,
    });
    let fresh = search(&request);
    assert_eq!(fresh.results[0].anchor, *anchor);
    assert_eq!((fresh.coverage.reused, fresh.coverage.reindexed), (0, 0));
    assert_eq!(calls.borrow().len(), 6);
    // Desktop semantic search opts into a complete on-disk comparison. A clean tab
    // is as reusable as the closed chapter. An equal-length edit must break that proof.
    request.semantic = true;
    request.verify_open_chapters = true;
    let verified = search(&request);
    assert_eq!(verified.results[0].anchor, *anchor);
    assert_eq!(*calls.borrow(), ["vehicle"]);
    let disk = request.loaded_documents[0].content.clone();
    fs::write(&body, disk.replace("red", "tan")).unwrap();
    let changed = search(&request);
    assert_eq!((changed.coverage.reused, changed.coverage.reindexed), (0, 0));
    assert_eq!(changed.results[0].anchor, *anchor);
    assert_eq!(changed.coverage.draft_reused, 4);
    // An unsaved phrase is recomputed on every page, but its unchanged neighbors are not.
    request.loaded_documents[0].content = disk.replace("red", "new");
    for _ in 0..2 {
        let result = search(&request);
        assert_eq!((result.coverage.draft_reused, result.coverage.draft_encoded), (3, 2));
        assert!(calls.borrow().iter().any(|s| s == "A new car."));
        assert!(!calls.borrow().iter().any(|s| s == "A big truck."));
    }
    request.loaded_documents[0].content = disk.clone();
    fs::write(&body, &disk).unwrap();
    request.loaded_documents[0].title.push('!');
    assert_eq!(search(&request).coverage.reused, 0);
    request.loaded_documents[0].content = "A private draft.".into();
    for _ in 0..2 {
        assert_eq!(search(&request).total, 0);
        assert!(calls.borrow().iter().any(|s| s == "A private draft."));
    }
    request.loaded_documents[0].content.clear();
    assert_eq!(search(&request).total, 0);
    request.loaded_documents.clear();
    fs::write(&body, original).unwrap();
    assert_eq!(search(&request).results[0].anchor, first.results[0].anchor);
    assert_eq!(*calls.borrow(), ["vehicle"]);
    request.allowed_sources = Some(vec![]);
    assert_eq!(search(&request).total, 0);
    assert_eq!(*calls.borrow(), ["vehicle"]);
}

/// A run-on manuscript cannot turn into one huge encoder call or an unbounded IPC excerpt.
#[test]
fn semantic_scan_bounds_run_on_text_and_interrupts_segmentation() {
    let parent = tempfile::tempdir().unwrap();
    let project = create_project(parent.path(), "Bounded scan").unwrap();
    let mut request = query(&project.path, "water");
    request.page_size = 2;
    request.filters.story_ids = vec!["story-main".into()];
    request.loaded_documents.push(SearchLoadedDocument {
        story_id: "story-main".into(),
        document_id: "chapter-1".into(),
        title: "Title".into(),
        content: "🌊a".repeat(420_000),
        target_type: None,
    });
    let checks = std::cell::Cell::new(0);
    let cancelled = semantic_search(
        &request,
        &|| {
            checks.set(checks.get() + 1);
            if checks.get() == 40 {
                Err("cancelled".into())
            } else {
                Ok(())
            }
        },
        &|text| {
            assert_eq!(text, "water");
            vec![1.0]
        },
    );
    assert_eq!(cancelled.unwrap_err(), "cancelled");
    let page = semantic_search(&request, &|| Ok(()), &|text| {
        assert!(text.len() <= 4096);
        vec![1.0]
    })
    .unwrap();
    assert!(page.total > 500);
    assert_eq!(page.results.len(), 2);
    assert!(page.results.iter().all(|row| row.snippet.chars().count() <= 300));
    assert_eq!(page.results[0].anchor.end, page.results[1].anchor.start);
}

/// Unicode expansions, overlapping hits, and pagination must still refer to the original bytes.
#[test]
fn exact_ranges_and_relocation_are_editor_safe() {
    let parent = tempfile::tempdir().unwrap();
    let project = create_project(parent.path(), "Unicode").unwrap();
    let body = "🌊 Élan. Nara rang twice. Nara came back.\nİ xx Nara\ne\u{301} aaa";
    save_document(&project.path, "story-main", "chapter-1", body).unwrap();
    let mut input = query(&project.path, "NARA");
    input.page_size = 1;
    let search = search_story_memory(input.clone()).unwrap();
    assert_eq!((search.total, search.results.len()), (3, 1));
    let anchor = search.results[0].anchor.clone();
    assert_eq!((anchor.start, anchor.end, anchor.quote.as_str()), (9, 13, "Nara"));
    input.page = 3;
    let third = search_story_memory(input).unwrap();
    assert_eq!(
        third.results[0].anchor.start,
        body[..body.rfind("Nara").unwrap()].encode_utf16().count()
    );
    assert_eq!(search_story_memory(query(&project.path, "aa")).unwrap().total, 2);
    let mut check = ValidateStoryEvidenceRequest {
        project_path: project.path.clone(),
        anchors: vec![anchor.clone()],
        dependencies: vec![SourceDependency {
            authority: None,
            source: anchor.source.clone(),
            field: "body".into(),
            version: anchor.version.clone(),
        }],
        allowed_sources: None,
        loaded_documents: vec![],
    };
    let current = validate_story_evidence(check.clone()).unwrap();
    assert!(current.dependencies_current);
    assert_eq!(current.results[0].status, "current");
    check.loaded_documents.push(SearchLoadedDocument {
        story_id: "story-main".into(),
        document_id: "chapter-1".into(),
        title: "Draft".into(),
        content: body.replace("Nara", "Sela"),
        target_type: None,
    });
    let stale = validate_story_evidence(check.clone()).unwrap();
    assert!(!stale.dependencies_current);
    assert_eq!(stale.results[0].status, "changed");
    check.loaded_documents[0].content = format!("New sentence. {body}");
    let relocated = validate_story_evidence(check.clone()).unwrap();
    assert_eq!(relocated.results[0].status, "relocated");
    assert!(!relocated.dependencies_current);
    let foreign = create_project(parent.path(), "Other story").unwrap();
    let mut other = check.clone();
    other.project_path = foreign.path;
    assert_eq!(validate_story_evidence(other).unwrap().results[0].status, "missing");
    check.allowed_sources = Some(vec![]);
    assert_eq!(validate_story_evidence(check).unwrap().results[0].status, "missing");
}

/// No indexed draft, revived saved text, stale disk result, or false zero on a missing body.
#[test]
fn cache_is_disposable_and_blank_overlays_win() {
    let parent = tempfile::tempdir().unwrap();
    let project = create_project(parent.path(), "Files").unwrap();
    let root = Path::new(&project.path);
    save_document(root, "story-main", "chapter-1", "silver").unwrap();
    let path = root.join(&read_workspace(root).unwrap().documents[0].content_path);
    let index = root.join("cache/story-memory.sqlite");
    let silver = query(&project.path, "silver");
    let first = search_story_memory(silver.clone()).unwrap();
    assert_eq!(first.total, 1);
    assert!(index.is_file());
    let warm = search_story_memory(silver.clone()).unwrap();
    assert_eq!(warm.coverage.reindexed, 0);
    assert!(warm.coverage.reused > 0);
    // A reader can still find authoritative text while another process refreshes the cache.
    let lock = rusqlite::Connection::open(&index).unwrap();
    lock.execute_batch("BEGIN EXCLUSIVE;").unwrap();
    let locked = search_story_memory(silver.clone()).unwrap();
    assert_eq!((locked.total, locked.coverage.reused), (1, 0));
    lock.execute_batch("ROLLBACK;").unwrap();
    drop(lock);
    let mut dirty = silver.clone();
    dirty.loaded_documents.push(SearchLoadedDocument {
        story_id: "story-main".into(),
        document_id: "chapter-1".into(),
        title: "draftPrivate".into(),
        content: String::new(),
        target_type: None,
    });
    assert_eq!(search_story_memory(dirty.clone()).unwrap().total, 0);
    dirty.loaded_documents[0].content = "privateTerm".into();
    dirty.query = "privateTerm".into();
    assert_eq!(search_story_memory(dirty).unwrap().total, 1);
    let bytes = fs::read(&index).unwrap();
    assert!(!String::from_utf8_lossy(&bytes).to_lowercase().contains("privateterm"));
    fs::write(&path, "copper").unwrap();
    let changed = search_story_memory(silver.clone()).unwrap();
    assert_eq!((changed.total, changed.coverage.reindexed), (0, 1));
    fs::write(&index, b"corrupt cache").unwrap();
    assert_eq!(search_story_memory(query(&project.path, "copper")).unwrap().total, 1);
    fs::remove_file(&index).unwrap();
    fs::write(&path, "silver").unwrap();
    assert_eq!(search_story_memory(silver.clone()).unwrap().total, 1);
    fs::remove_file(&path).unwrap();
    let missing = search_story_memory(silver).unwrap();
    assert_eq!(missing.total, 0);
    assert_eq!(missing.coverage.failed.len(), 1);
}

/// The lexical benchmark measures evidence independently of model output or literary judgment.
#[test]
fn five_labeled_queries_recover_authorized_sources() {
    let cases = [
        ("Opening", "quartz compass"),
        ("Harbor", "iron ferry"),
        ("Archive", "winter oath"),
        ("Tower", "copper map"),
        ("Return", "silent bell"),
    ];
    let parent = tempfile::tempdir().unwrap();
    let project = create_project(parent.path(), "Controls").unwrap();
    for (i, (name, phrase)) in cases.iter().enumerate() {
        let id = if i == 0 {
            "chapter-1".into()
        } else {
            crate::services::document_store::create_chapters::create_chapter(
                crate::models::document_store_create_chapters::CreateChapterRequest {
                    project_path: project.path.clone(),
                    story_id: Some("story-main".into()),
                    title: name.to_string(),
                    kind: "chapter".into(),
                    status: "draft".into(),
                },
            )
            .unwrap()
            .document
            .id
        };
        let body=format!("Lantern. The {phrase} remained wrapped in linen. Lantern.\n\nOrchards covered the ridge.");
        crate::services::project_store::project_lifecycle::save_document_with_title_without_revision(&project.path,"story-main",&id,&body,Some(name)).unwrap();
    }
    let companion_id = crate::services::document_store::create_chapters::create_chapter(
        crate::models::document_store_create_chapters::CreateChapterRequest {
            project_path: project.path.clone(),
            story_id: Some("story-main".into()),
            title: "Companion".into(),
            kind: "chapter".into(),
            status: "draft".into(),
        },
    )
    .unwrap()
    .document
    .id;
    save_document(
        &project.path,
        "story-main",
        &companion_id,
        "All five parcels remained wrapped in linen. Lantern.",
    )
    .unwrap();
    let denied = crate::services::document_store::create_stories::create_story(
        crate::models::document_store_create_stories::CreateStoryRequest {
            project_path: project.path.clone(),
            name: "Forbidden".into(),
            kind: "novel".into(),
            status: "draft".into(),
            timeline_anchor: None,
            logline: "".into(),
        },
    )
    .unwrap();
    save_document(
        &project.path,
        &denied.story.id,
        "chapter-1",
        &cases.iter().map(|(_, p)| *p).collect::<Vec<_>>().join(" "),
    )
    .unwrap();
    let mut scope = query(&project.path, "");
    scope.filters.story_ids = vec!["story-main".into()];
    let sources = super::memory::scoped_manuscripts(&scope).unwrap();
    assert_eq!(sources.len(), 6);
    let mut recovered = 0;
    let mut literal = 0;
    let mut wrong_story = 0;
    let mut stale = 0;
    let mut false_citations = 0;
    for (name, phrase) in cases {
        let ranked = rank_passages(&sources, phrase, Some("story-main"), 5, 2048);
        false_citations += ranked
            .iter()
            .filter(|r| r.anchor.title != name || !r.anchor.quote.contains(phrase))
            .count();
        recovered += usize::from(
            ranked.iter().any(|r| r.anchor.title == name && r.anchor.quote.contains(phrase)),
        );
        wrong_story += ranked
            .iter()
            .filter(|r| r.anchor.source.story_id.as_deref() != Some("story-main"))
            .count();
        let mut q = query(&project.path, phrase);
        q.filters.story_ids = vec!["story-main".into()];
        let page = search_story_memory(q).unwrap();
        assert_eq!(page.total, 1);
        assert_eq!(search_story_memory(query(&project.path, phrase)).unwrap().total, 2);
        assert!(page
            .results
            .iter()
            .all(|hit| hit.anchor.source.story_id.as_deref() == Some("story-main")));
        let check = validate_story_evidence(ValidateStoryEvidenceRequest {
            project_path: project.path.clone(),
            anchors: ranked.iter().map(|r| r.anchor.clone()).collect(),
            dependencies: vec![],
            allowed_sources: None,
            loaded_documents: vec![],
        })
        .unwrap();
        stale += check.results.iter().filter(|a| a.status != "current").count();
        literal += page.results.len();
    }
    assert!(rank_passages(&sources, "unmatched zeppelin", Some("story-main"), 5, 2048).is_empty());
    assert_eq!(search_story_memory(query(&project.path, "Lantern")).unwrap().total, 11);
    assert!(recovered >= 4);
    assert_eq!((literal, wrong_story, stale, false_citations), (5, 0, 0, 0));
    eprintln!("Ranked recall@5 {recovered}/5, omissions {}, literal {literal}/5, wrong-story {wrong_story}, stale citations {stale}, false citations {false_citations}",5-recovered);
}

/// Research retains review labels while a scene never presents a future fact as current authority.
#[test]
fn world_and_timeline_evidence_obey_filters_and_typed_owners() {
    use crate::models::{
        story_memory::ScenePolicy, world_store_create_world_categories::CreateWorldCategoryRequest,
        world_store_create_world_entries::CreateWorldEntryRequest,
        world_store_timeline_events::CreateTimelineEventRequest,
    };
    use crate::services::world_store::{
        create_world_categories::create_world_category, create_world_entries::create_world_entry,
        timeline_events::create_timeline_event,
    };
    let parent = tempfile::tempdir().unwrap();
    let project = create_project(parent.path(), "Typed").unwrap();
    let root = Path::new(&project.path);
    let category = create_world_category(CreateWorldCategoryRequest {
        project_path: project.path.clone(),
        name: "Locations".into(),
        plural_name: None,
        icon_key: "map".into(),
        accent_color: "#119955".into(),
    })
    .unwrap()
    .category;
    let mut entry = create_world_entry(CreateWorldEntryRequest {
        project_path: project.path.clone(),
        category_id: category.id.clone(),
        name: "Bay".into(),
        status: "canon".into(),
        summary: "secretSummary".into(),
    })
    .unwrap()
    .entry;
    entry.aliases.push("Tidemark".into());
    let folder = root.join("world/entries");
    fs::write(folder.join(format!("{}.json", entry.id)), serde_json::to_vec(&entry).unwrap())
        .unwrap();
    fs::write(root.join(&entry.notes_path), "HiddenNote").unwrap();
    let fact_path = folder.join(format!("{}.facts.jsonl", entry.id));
    let fact = serde_json::json!({"id":"fact-one","entry_id":entry.id, "predicate":"cargo","value":"moonstone","status":"accepted","valid_from":15,"valid_to":26,"source":"author","confidence":1.0});
    fs::write(&fact_path, fact.to_string()).unwrap();
    create_timeline_event(CreateTimelineEventRequest {
        owner: (&crate::services::project_store::project_lifecycle::read_workspace(&project.path)
            .unwrap())
            .into(),
        title: "Goldrush".into(),
        description: "Harbor voyage".into(),
        date_mode: "exact".into(),
        year: Some(18),
        time_order: None,
        relative_to_event_id: None,
        tags: vec![],
    })
    .unwrap();
    let fact_hit =
        search_story_memory(query(&project.path, "moonstone")).unwrap().results.remove(0);
    assert_eq!(fact_hit.anchor.source.kind, "world_fact");
    assert_eq!(fact_hit.anchor.field, "fact-one");
    assert!(fact_hit.reason.contains("accepted"));
    let alias = search_story_memory(query(&project.path, "Tidemark")).unwrap().results.remove(0);
    assert_eq!(alias.anchor.field, "alias:0");
    let event = search_story_memory(query(&project.path, "Goldrush")).unwrap().results.remove(0);
    assert_eq!(event.anchor.source.kind, "timeline_event");
    // An orphaned relative date must stay review-only even when its own row looks valid.
    let chronology = root.join("timeline/events.jsonl");
    let mut existing = fs::read_to_string(&chronology).unwrap();
    existing.push('\n');
    existing.push_str(
        &serde_json::json!({"id":"dangling","project_id":entry.project_id,"title":"Mistfall",
        "date_mode":"relative","relative_to_event_id":"not-present"})
        .to_string(),
    );
    fs::write(&chronology, existing).unwrap();
    let orphan = search_story_memory(query(&project.path, "Mistfall")).unwrap();
    assert!(orphan.results[0].reason.contains("invalid"));
    let validate = ValidateStoryEvidenceRequest {
        project_path: project.path.clone(),
        anchors: vec![fact_hit.anchor, alias.anchor, event.anchor],
        ..Default::default()
    };
    assert!(validate_story_evidence(validate.clone())
        .unwrap()
        .results
        .iter()
        .all(|result| result.status == "current"));
    for term in ["moonstone", "Goldrush"] {
        let mut search = query(&project.path, term);
        search.temporal = Some(ScenePolicy {
            mode: "scene".into(),
            cutoff: Some(5),
            cutoff_order: None,
            viewpoint_id: None,
        });
        assert_eq!(search_story_memory(search).unwrap().total, 0);
    }
    // Strict searches must exclude every unverified field, even when that field was
    // already indexed by a broad search. A dated fact does not authorize its owner's title.
    let strict = |term: &str| {
        let mut request = query(&project.path, term);
        request.strict_scene = true;
        request.temporal = Some(ScenePolicy {
            mode: "scene".into(),
            cutoff: Some(19),
            cutoff_order: None,
            viewpoint_id: None,
        });
        search_story_memory(request).unwrap()
    };
    for term in ["Tidemark", "HiddenNote", "secretSummary", "Bay", "Chapter"] {
        assert_eq!(strict(term).total, 0, "{term}");
    }
    let allowed = strict("moonstone");
    assert_eq!(allowed.results[0].anchor.source.kind, "world_fact");
    assert!(!serde_json::to_string(&allowed).unwrap().contains("Bay"));
    assert_eq!(strict("Goldrush").total, 1);
    // Empty drafts suppress old notes, but never saved metadata. An open note must
    // behave just like a closed one for summary matches, even after editing the title.
    for content in ["", "HiddenNote", "New private text"] {
        let mut search = query(&project.path, "secretSummary");
        search.loaded_documents = vec![SearchLoadedDocument {
            story_id: "world-entry".into(),
            document_id: entry.id.clone(),
            title: "Bay (draft)".into(),
            content: content.into(),
            target_type: Some("world_entry".into()),
        }];
        let page = search_story_memory(search.clone()).unwrap();
        assert_eq!(page.total, 1);
        assert_eq!(page.results[0].anchor.field, "summary");
        assert_eq!(page.results[0].anchor.source.document_id, entry.id);
        search.query = "HiddenNote".into();
        assert_eq!(search_story_memory(search).unwrap().total, usize::from(content == "HiddenNote"));
    }
    assert_eq!(strict("secretSummary").total, 0);
    // Explicit viewpoint restrictions must run before both literal and semantic matching.
    // A fact can be true for years before a character learns it.
    let mut restricted = fact.clone();
    restricted["story_context"] = serde_json::json!({
        "known_by": [{"entry_id": entry.id, "learned_year": 20}],
        "relationships": [], "caused_by": []
    });
    fs::write(&fact_path, restricted.to_string()).unwrap();
    for (year, viewpoint, expected) in
        [(19, Some(entry.id.clone()), 0), (21, None, 0), (20, Some(entry.id.clone()), 1)]
    {
        let mut search = query(&project.path, "moonstone");
        search.filters.content_types = vec!["world_fact".into()];
        search.temporal = Some(ScenePolicy {
            mode: "scene".into(),
            cutoff: Some(year),
            cutoff_order: None,
            viewpoint_id: viewpoint,
        });
        assert_eq!(search_story_memory(search.clone()).unwrap().total, expected);
        search.semantic = true;
        search.query = "jewel".into();
        let result = semantic_search(&search, &|| Ok(()), &|text| {
            assert!(text == "jewel" || (expected == 1 && text.contains("moonstone")));
            vec![1.0]
        })
        .unwrap();
        assert_eq!(result.total, expected);
    }
    fs::write(&fact_path, format!("{fact}\n{fact}\n")).unwrap();
    assert_eq!(validate_story_evidence(validate.clone()).unwrap().results[0].status, "ambiguous");
    fs::remove_file(&fact_path).unwrap();
    assert_eq!(validate_story_evidence(validate).unwrap().results[0].status, "missing");
    assert_eq!(search_story_memory(query(&project.path, "moonstone")).unwrap().total, 0);
    let conn = rusqlite::Connection::open(root.join("cache/story-memory.sqlite")).unwrap();
    assert_eq!(
        conn.query_row("SELECT count(*) FROM passage_fields_v1 WHERE field='fact-one'", [], |r| {
            r.get::<_, i64>(0)
        })
        .unwrap(),
        0
    );
}

/// Authority must survive the same policy and dependency graph at review time, while
/// a still-verbatim quote remains navigable independently of the correction decision.
#[test]
fn fact_authority_rechecks_each_scene_dispute_viewpoint_and_linked_cause() {
    use super::memory::validate_groups;
    use crate::models::story_memory::{source_version, ScenePolicy};
    use crate::services::world_store::{
        create_world_categories::create_world_category, create_world_entries::create_world_entry,
        fact_policy::read_world_facts,
    };
    use serde_json::json;
    let temp = tempfile::tempdir().unwrap();
    let project = create_project(temp.path(), "Authority").unwrap();
    let root = Path::new(&project.path);
    let category = create_world_category(
        serde_json::from_value(json!({
            "project_path":root,"name":"Places","icon_key":"map","accent_color":"#119955"
        }))
        .unwrap(),
    )
    .unwrap()
    .category;
    let entry = |name: &str| {
        let request = json!({
            "project_path":root, "category_id":category.id, "name":name,
            "status":"canon", "summary":""
        });
        create_world_entry(serde_json::from_value(request).unwrap()).unwrap().entry
    };
    let (bay, reader, harbor) = (entry("Bay"), entry("Reader"), entry("Harbor"));
    let folder = root.join("world/entries");
    let fact_path = folder.join(format!("{}.facts.jsonl", bay.id));
    let cause_path = folder.join(format!("{}.facts.jsonl", harbor.id));
    let claim = json!({"id":"cargo","entry_id":bay.id,"predicate":"cargo","value":"moonstone",
        "valid_from":3,"valid_to":10,"status":"accepted","source":"author","confidence":1.0,
        "story_context":{"known_by":[{"entry_id":reader.id,"learned_year":5}],
            "caused_by":[{"entry_id":harbor.id,"fact_id":"opening"}]}});
    let cause = |status: &str| {
        json!({"id":"opening","entry_id":harbor.id,
        "predicate":"harbor","value":"PRIVATE_CAUSE","status":status,"valid_from":2,
        "source":"author","confidence":1.0})
        .to_string()
    };
    fs::write(&cause_path, cause("accepted")).unwrap();
    fs::write(&fact_path, claim.to_string()).unwrap();
    let policy = ScenePolicy {
        mode: "scene".into(),
        cutoff: Some(5),
        cutoff_order: None,
        viewpoint_id: Some(reader.id.clone()),
    };
    let mut search = query(&project.path, "moonstone");
    search.temporal = Some(policy.clone());
    search.filters.content_types = vec!["world_fact".into()];
    let anchor = search_story_memory(search.clone()).unwrap().results.remove(0).anchor;
    search.allowed_sources = Some(vec![anchor.source.clone()]);
    // Warm the authorized vector before mutating the current graph. Later denials must
    // precede scoring, even when the quoted passage digest has not changed.
    let meaning = || {
        semantic_search(&search, &|| Ok(()), &|text| {
            assert!(!text.contains("PRIVATE_CAUSE") && !text.contains("PRIVATE_DISPUTE"));
            vec![1.0]
        })
        .unwrap()
    };
    assert_eq!(meaning().coverage.reindexed, 1);
    assert_eq!(meaning().coverage.reused, 1);
    let record = read_world_facts(root, &bay.id).unwrap().remove(0);
    let valid = ValidateStoryEvidenceRequest {
        project_path: project.path.clone(),
        anchors: vec![anchor.clone()],
        allowed_sources: Some(vec![anchor.source.clone()]),
        dependencies: vec![SourceDependency {
            source: anchor.source.clone(),
            field: "metadata:cargo".into(),
            version: source_version(&serde_json::to_string(&record).unwrap()),
            authority: Some(policy),
        }],
        ..Default::default()
    };
    let mut early = valid.clone();
    early.dependencies[0].authority.as_mut().unwrap().cutoff = Some(4);
    let mut denied = valid.clone();
    denied.allowed_sources = Some(vec![]);
    let checked =
        validate_groups(project.path.clone(), vec![], &[valid.clone(), early, denied]).unwrap();
    assert!(checked[0].dependencies_current);
    assert!(!checked[1].dependencies_current);
    assert!(!checked[2].dependencies_current);
    assert_eq!(checked[2].results[0].status, "missing");
    let stale = || {
        let current = validate_story_evidence(valid.clone()).unwrap();
        assert_eq!(current.results[0].status, "current");
        assert!(!current.dependencies_current);
        let wire = serde_json::to_string(&current).unwrap();
        assert!(!wire.contains("PRIVATE_CAUSE") && !wire.contains("PRIVATE_DISPUTE"));
        assert_eq!(search_story_memory(search.clone()).unwrap().total, 0);
        let hidden = meaning();
        assert_eq!((hidden.total, hidden.coverage.reused, hidden.coverage.reindexed), (0, 0, 0));
    };
    let mut dispute = claim.clone();
    dispute["id"] = json!("alternate");
    dispute["value"] = json!("PRIVATE_DISPUTE");
    fs::write(&fact_path, format!("{claim}\n{dispute}")).unwrap();
    stale();
    // A different scene's claim must not disqualify an otherwise valid earlier scene.
    dispute["valid_from"] = json!(7);
    dispute["story_context"] = json!({});
    fs::write(&fact_path, format!("{claim}\n{dispute}")).unwrap();
    assert!(validate_story_evidence(valid.clone()).unwrap().dependencies_current);
    fs::write(&fact_path, claim.to_string()).unwrap();
    fs::write(&cause_path, cause("deprecated")).unwrap();
    stale();
    fs::write(&cause_path, cause("accepted")).unwrap();
    assert!(validate_story_evidence(valid.clone()).unwrap().dependencies_current);
    fs::remove_file(folder.join(format!("{}.json", reader.id))).unwrap();
    stale();
}

/// A unique alias may select the named record. Collisions never depend on iteration order.
#[test]
fn bounded_complete_passages_keep_alias_ambiguity_and_story_priority() {
    let mut entry = RankedSource {
        saved_root: None,
        source: SourceKey {
            kind: "world_entry".into(),
            document_id: "first".into(),
            ..Default::default()
        },
        field: "body".into(),
        story_name: None,
        title: "Keeper".into(),
        text: format!("The relic was sold. {}", "x".repeat(45_000)),
        aliases: vec!["Nara".into()],
    };
    let mut other = entry.clone();
    other.source.document_id = "second".into();
    let permitted = rank_passages(&[entry.clone()], "Nara", None, 5, 24);
    assert_eq!(permitted[0].anchor.quote, "The relic was sold.");
    for order in [vec![entry.clone(), other.clone()], vec![other.clone(), entry.clone()]] {
        assert!(rank_passages(&order, "Nara", None, 5, 24).is_empty());
    }
    for s in [&mut entry, &mut other] {
        s.source.kind = "manuscript".into();
    }
    entry.source.story_id = Some("a".into());
    other.source.story_id = Some("z".into());
    let ranked = rank_passages(&[entry, other], "relic", Some("z"), 5, 24);
    assert_eq!(ranked.len(), 1);
    assert_eq!(ranked[0].anchor.source.story_id.as_deref(), Some("z"));
}

/// A writer can ask using a world title while an authorized passage uses only a nickname.
/// The quote must remain the real source text, including its original editor offsets.
#[test]
fn ranked_passages_bridge_authorized_aliases_without_rewriting_evidence() {
    let entry = RankedSource {
        saved_root: None,
        source: SourceKey {
            project_id: "book".into(),
            kind: "world_entry".into(),
            document_id: "courier".into(),
            ..Default::default()
        },
        field: "body".into(),
        title: "Mira Sol".into(),
        aliases: vec!["Silver Finch".into(), "Kestrel".into()],
        story_name: None,
        text: "A messenger.".into(),
    };
    let mut chapter = RankedSource {
        saved_root: None,
        source: SourceKey {
            project_id: "book".into(),
            kind: "manuscript".into(),
            story_id: Some("west".into()),
            document_id: "opening".into(),
        },
        field: "body".into(),
        title: "Opening".into(),
        aliases: vec![],
        story_name: Some("West".into()),
        text: "🌊 Dawn. The Silver Finch escaped.".into(),
    };
    let rank = |sources: &[RankedSource], q: &str, budget| {
        rank_passages(sources, q, Some("west"), 5, budget)
            .into_iter()
            .filter(|p| p.anchor.source.kind == "manuscript")
            .collect::<Vec<_>>()
    };
    for query in ["Who is Mira Sol?", "Where was Kestrel?"] {
        let sources = [entry.clone(), chapter.clone()];
        let results = rank(&sources, query, 128);
        assert_eq!(results.len(), 1);
        assert!(results[0].reason.contains("alternate"));
        assert_eq!(results[0].anchor.quote, "The Silver Finch escaped.");
        assert_eq!(results[0].anchor.start, "🌊 Dawn. ".encode_utf16().count());
        assert!(rank(&sources, query, 24).is_empty());
        assert!(rank(std::slice::from_ref(&chapter), query, 128).is_empty());
    }
    // A separately approved fact without the note does not authorize private aliases.
    let mut fact_only = entry.clone();
    fact_only.source.kind = "world_fact".into();
    fact_only.aliases.clear();
    assert!(rank(&[fact_only, chapter.clone()], "Mira Sol", 128).is_empty());
    let mut foreign = chapter.clone();
    foreign.source.project_id = "other book".into();
    assert!(rank(&[entry.clone(), foreign], "Mira Sol", 128).is_empty());
    // Large alias sets must not choose an arbitrary subset based on the input order.
    let mut broad = entry.clone();
    broad.aliases.extend((0..25).map(|i| format!("Messenger {i}")));
    assert!(rank(&[broad, chapter.clone()], "Mira Sol", 128).is_empty());
    let mut other = entry.clone();
    other.source.document_id = "ship".into();
    other.title = "Vessel".into();
    for collision in ["Silver Finch", "The Silver Finch", "Kestrel"] {
        other.aliases = vec![collision.into()];
        let sources = [other.clone(), entry.clone(), chapter.clone()];
        assert!(rank(&sources, "Kestrel", 128).is_empty(), "{collision}");
    }
    chapter.text = "Silver Finches nest here.".into();
    assert!(rank(&[entry.clone(), chapter.clone()], "Kestrel", 128).is_empty());
    chapter.text = "Silver Finch escaped. Mira Sol stayed.".into();
    let hits = rank(&[entry, chapter], "Mira Sol", 128);
    assert_eq!(hits[0].anchor.quote, "Mira Sol stayed.");
    assert_eq!(hits[0].reason, "exact phrase");
}

/// Altered local metadata cannot turn a permitted chapter into a path to an excluded story.
#[test]
fn denied_story_cannot_leak_through_metadata_or_coverage() {
    let parent = tempfile::tempdir().unwrap();
    let project = create_project(parent.path(), "Owner").unwrap();
    let root = Path::new(&project.path);
    save_document(root, "story-main", "chapter-1", "authorized").unwrap();
    let denied = crate::services::document_store::create_stories::create_story(
        crate::models::document_store_create_stories::CreateStoryRequest {
            project_path: project.path.clone(),
            name: "Unrelated".into(),
            kind: "novel".into(),
            status: "draft".into(),
            timeline_anchor: None,
            logline: "".into(),
        },
    )
    .unwrap();
    save_document(root, &denied.story.id, "chapter-1", "forbidden").unwrap();
    let workspace = read_workspace(root).unwrap();
    let mut active =
        workspace.documents.iter().find(|d| d.story_id == "story-main").unwrap().clone();
    let hidden = workspace.documents.iter().find(|d| d.story_id == denied.story.id).unwrap();
    let mut request = query(&project.path, "forbidden");
    request.allowed_sources = Some(vec![SourceKey {
        project_id: workspace.project_id.clone(),
        kind: "manuscript".into(),
        story_id: Some(active.story_id.clone()),
        document_id: active.id.clone(),
    }]);
    let page = search_story_memory(request.clone()).unwrap();
    assert_eq!((page.total, page.coverage.searched, page.coverage.failed.len()), (0, 1, 0));
    active.content_path = hidden.content_path.clone();
    fs::write(root.join(&active.metadata_path), serde_json::to_vec(&active).unwrap()).unwrap();
    let redirected = search_story_memory(request).unwrap();
    assert_eq!(
        (redirected.total, redirected.coverage.searched, redirected.coverage.failed.len()),
        (0, 0, 1)
    );
    assert!(!serde_json::to_string(&redirected).unwrap().contains("Unrelated"));
}

/// A note's dependent sentence can score above the assertion it explains.
#[test]
fn retain_the_assertion_for_a_dependent_world_note() {
    let text = "🦉 Intro. The tower has exactly three doors. This count includes every door in the outer wall.";
    let source = RankedSource {
        saved_root: None,
        source: SourceKey {
            kind: "world_entry".into(),
            document_id: "tower".into(),
            ..Default::default()
        },
        field: "body".into(),
        story_name: None,
        title: "Survey".into(),
        text: text.into(),
        aliases: vec![],
    };
    let query = "Which door in the outer wall does this count include?";
    let ranked = rank_passages(std::slice::from_ref(&source), query, None, 5, 512);
    assert_eq!(
        ranked[0].anchor.quote,
        "The tower has exactly three doors. This count includes every door in the outer wall."
    );
    assert_eq!(ranked[0].anchor.start, "🦉 Intro. ".encode_utf16().count());
    assert!(rank_passages(&[source], query, None, 5, 62)
        .iter()
        .all(|r| !r.anchor.quote.starts_with("This count")));
}

/// A preview without supporting quotes still depends on the active structure and its date.
#[test]
fn plan_changes_invalidate_identical_prose_without_indexing_private_notes() {
    use crate::models::story_memory::source_version;
    use crate::services::document_store::{
        scene_history::review,
        scenes::{structure_context, Chapter},
    };
    let tmp = tempfile::tempdir().unwrap();
    let p = create_project(tmp.path(), "Dated").unwrap().path;
    let root = Path::new(&p);
    save_document(root, "story-main", "chapter-1", "Passage").unwrap();
    let ws = read_workspace(root).unwrap();
    let doc = &ws.documents[0];
    let context = structure_context(root, doc, &ws).unwrap();
    let check = ValidateStoryEvidenceRequest {
        project_path: p.clone(),
        anchors: vec![],
        loaded_documents: vec![],
        allowed_sources: None,
        dependencies: vec![SourceDependency {
            authority: None,
            source: SourceKey {
                project_id: ws.project_id.clone(),
                kind: "manuscript".into(),
                story_id: Some(doc.story_id.clone()),
                document_id: doc.id.clone(),
            },
            field: "scene_structure".into(),
            version: source_version(&context),
        }],
    };
    assert!(validate_story_evidence(check.clone()).unwrap().dependencies_current);
    let req = serde_json::json!({"project":ws.project_id,"story":doc.story_id,"guards":[{"id":doc.id,"version":Chapter::load(root,&doc.story_id,&doc.id).unwrap().version()}],"action":{"kind":"plan","index":0,"plan":{"notes":"UnpublishedTwist","year":1234}}});
    let preview = review(root, &req, None).unwrap();
    review(root, &req, preview["token"].as_str()).unwrap();
    assert!(!validate_story_evidence(check).unwrap().dependencies_current);
    assert!(search_story_memory(query(&p, "UnpublishedTwist")).unwrap().results.is_empty());

    // Literal and semantic search must agree on scene eligibility. An older full-text
    // cache cannot supply a later passage or a title from an unreviewed overlay.
    let mut scene = query(&p, "Passage");
    scene.strict_scene = true;
    scene.temporal = Some(crate::models::story_memory::ScenePolicy {
        mode: "scene".into(),
        cutoff: Some(1233),
        cutoff_order: None,
        viewpoint_id: None,
    });
    assert_eq!(search_story_memory(scene.clone()).unwrap().total, 0);
    let hidden = semantic_search(&scene, &|| Ok(()), &|text| {
        assert_eq!(text, "Passage", "an excluded title reached the encoder");
        vec![1.0]
    })
    .unwrap();
    assert_eq!(hidden.total, 0);
    scene.temporal.as_mut().unwrap().cutoff = Some(1234);
    assert_eq!(search_story_memory(scene.clone()).unwrap().total, 1);
    scene.loaded_documents.push(SearchLoadedDocument {
        story_id: doc.story_id.clone(),
        document_id: doc.id.clone(),
        title: "Unverified title".into(),
        content: "Passage".into(),
        target_type: None,
    });
    assert_eq!(search_story_memory(scene.clone()).unwrap().total, 0);
    scene.loaded_documents[0].title = doc.title.clone();
    scene.loaded_documents[0].content.push_str(" later");
    assert_eq!(search_story_memory(scene).unwrap().total, 0);
}

/// A cancelled refresh rolls back its index. A restricted sibling cannot borrow a permitted anchor.
#[test]
fn cancelled_search_and_independent_evidence_groups() {
    use super::memory::{search_with_check, validate_groups};
    let temp = tempfile::tempdir().unwrap();
    let p = create_project(temp.path(), "Grouped evidence").unwrap();
    save_document(&p.path, "story-main", "chapter-1", "Silver map").unwrap();
    let request = query(&p.path, "map");
    let steps = std::cell::Cell::new(0);
    let cancelled = search_with_check(request.clone(), &|| {
        steps.set(steps.get() + 1);
        if steps.get() >= 5 {
            Err("cancelled".into())
        } else {
            Ok(())
        }
    });
    assert_eq!(cancelled.unwrap_err(), "cancelled");
    let current = search_story_memory(request).unwrap();
    assert_eq!(current.coverage.reused, 0);
    let a = &current.results[0].anchor;
    let valid = ValidateStoryEvidenceRequest {
        project_path: p.path.clone(),
        anchors: vec![a.clone()],
        ..Default::default()
    };
    let mut restricted = valid.clone();
    restricted.allowed_sources = Some(vec![]);
    let mut stale = valid.clone();
    stale.dependencies.push(SourceDependency {
        authority: None,
        source: a.source.clone(),
        field: a.field.clone(),
        version: "old".into(),
    });
    let groups = vec![valid, restricted, stale];
    let batch = validate_groups(p.path, vec![], &groups).unwrap();
    for (single, group) in groups.into_iter().zip(&batch) {
        assert_eq!(
            serde_json::to_value(validate_story_evidence(single).unwrap()).unwrap(),
            serde_json::to_value(group).unwrap()
        );
    }
    assert_eq!(batch[0].results[0].status, "current");
    assert_eq!(batch[1].results[0].status, "missing");
    assert!(!batch[2].dependencies_current);
}

/// Manual capacity probe, one fresh process per size. A separate, identical overlay
/// supplies an uncached reference for ranking, source identity and every UTF-16 span.
#[test]
#[ignore = "requires the optional installed semantic model and STORYWRITER_TEST_SEMANTIC_MODEL=1"]
fn installed_ordered_semantic_pages() {
    let count: usize = std::env::var("STORYWRITER_PROBE_SENTENCES")
        .unwrap_or_else(|_| "16384".into())
        .parse()
        .unwrap();
    let parent = tempfile::tempdir().unwrap();
    let project = create_project(parent.path(), "Saved paging").unwrap();
    let root = Path::new(&project.path);
    let body: String =
        (0..count).map(|i| format!("The blue car passed the river at station {i}.\n")).collect();
    save_document(root, "story-main", "chapter-1", &body).unwrap();
    let doc = read_workspace(root).unwrap().documents.remove(0);
    let mut request = query(&project.path, "blue car at the river");
    request.filters.story_ids = vec![doc.story_id.clone()];
    request.semantic = true;
    request.page_size = 20;
    let mut times = Vec::new();
    for (index, page) in [1, 2, 1, 2, 3].into_iter().enumerate() {
        request.page = page;
        let start = std::time::Instant::now();
        let cached = search_story_memory(request.clone()).unwrap();
        let elapsed = start.elapsed();
        assert_eq!(cached.results.len(), 20);
        if index != 0 {
            times.push(elapsed);
            assert!(cached.coverage.reused > count.min(16384) / 2);
        }
        let mut reference = request.clone();
        reference.loaded_documents.push(SearchLoadedDocument {
            story_id: doc.story_id.clone(),
            document_id: doc.id.clone(),
            title: doc.title.clone(),
            content: body.clone(),
            target_type: None,
        });
        let probe = std::time::Instant::now();
        let fresh = search_story_memory(reference.clone()).unwrap();
        let uncached = probe.elapsed();
        if index == 4 {
            reference.verify_open_chapters = true;
            let probe = std::time::Instant::now();
            let clean = search_story_memory(reference).unwrap();
            eprintln!("Open tab verified {:?}, uncached {:?}", probe.elapsed(), uncached);
            assert!(clean.coverage.reused > count.min(16384) / 2);
            assert_eq!(clean.results.len(), fresh.results.len());
            for (hit, check) in clean.results.iter().zip(&fresh.results) {
                assert_eq!(hit.anchor, check.anchor);
                assert_eq!(hit.score, check.score);
            }
        }
        assert_eq!((fresh.coverage.reindexed, fresh.coverage.reused), (0, 0));
        assert_eq!(cached.total, fresh.total);
        for (hit, check) in cached.results.iter().zip(&fresh.results) {
            assert_eq!(hit.anchor, check.anchor);
            assert_eq!(hit.score, check.score);
            // This fixture is ASCII so the UTF-16 coordinates also index bytes.
            assert_eq!(body[hit.anchor.start..hit.anchor.end], hit.anchor.quote);
        }
        eprintln!(
            "{count} sentences, page {page}: {:?}, {} reused, {} encoded",
            elapsed, cached.coverage.reused, cached.coverage.reindexed
        );
    }
    times.sort();
    eprintln!("{count} sentences, median warm page {:?}", (times[1] + times[2]) / 2);
    // A different query must actually rescore instead of reusing the previous ranking.
    // The unchanged authorized passage vectors should still be available independently.
    for alternate in ["river station", "blue car at the river", "river station"] {
        request.query = alternate.into();
        let start = std::time::Instant::now();
        let saved = search_story_memory(request.clone()).unwrap();
        eprintln!(
            "{count} sentences, alternating {alternate:?}: {:?}, {} reused, {} encoded",
            start.elapsed(),
            saved.coverage.reused,
            saved.coverage.reindexed
        );
        assert!(saved.coverage.reused > count.min(16384) / 2);
        if count <= 40_000 {
            assert_eq!(saved.coverage.reindexed, 0);
        }
        let mut overlay = request.clone();
        overlay.loaded_documents.push(SearchLoadedDocument {
            story_id: doc.story_id.clone(),
            document_id: doc.id.clone(),
            title: doc.title.clone(),
            content: body.clone(),
            target_type: None,
        });
        let fresh = search_story_memory(overlay).unwrap();
        assert_eq!((fresh.coverage.reindexed, fresh.coverage.reused), (0, 0));
        assert_eq!(saved.total, fresh.total);
        assert_eq!(saved.results.len(), fresh.results.len());
        for (hit, check) in saved.results.iter().zip(fresh.results) {
            assert_eq!(hit.anchor, check.anchor);
            assert_eq!(hit.score, check.score);
        }
    }
}
