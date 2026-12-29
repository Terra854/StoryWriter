//! Exercise consent boundaries with a monotonic test clock and artificial sources.
#[path = "command_contracts/continuity_scope_contract.rs"]
mod continuity_scope_contract;
#[path = "command_contracts/scene_scope_contract.rs"]
mod scene_scope_contract;
#[path = "support/trace_cases.rs"]
mod trace_cases;
use serde_json::json;
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc,
};
use storytelling_ai_canvas_lib::services::ai_harness::{disclosure::*, execution::Clock};

/// Drive exact expiry edges without waiting for wall time.
#[derive(Clone, Default)]
struct Timer(Arc<AtomicU64>);
impl Clock for Timer {
    fn now_ms(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }
}

/// No content or credential is needed to bind a preview to one operation.
fn grant(book: &PreviewBook<Timer>) -> Execution {
    book.issue("main", "session", "op", "chat", "profile", "digest", Scope::default(), "direct")
        .unwrap()
}

#[test]
fn authorization_allows_narrowing_the_route_but_never_expanding_it() {
    let book = PreviewBook::new(Timer::default());
    let mut token = book
        .issue("main", "session", "op", "chat", "profile", "digest", Scope::default(), "automatic")
        .unwrap();
    token.route = "direct".into();
    assert!(book.consume("main", "chat", &token).is_ok());
    let mut token = grant(&book);
    token.route = "automatic".into();
    assert!(book.consume("main", "chat", &token).is_err());
}

#[test]
fn previews_are_single_use_and_expire_before_admission() {
    let timer = Timer::default();
    let book = PreviewBook::new(timer.clone());
    let token = grant(&book);
    assert!(book.consume("other", "chat", &token).is_err());
    timer.0.store(299_999, Ordering::SeqCst);
    assert!(book.consume("main", "chat", &token).is_ok());
    assert!(book.consume("main", "chat", &token).is_err());
    let token = grant(&book);
    timer.0.fetch_add(300_000, Ordering::SeqCst);
    assert_eq!(book.consume("main", "chat", &token).unwrap_err(), "preview_expired");
}

#[test]
fn altered_profile_scope_route_or_workflow_cannot_authorize_a_request() {
    let book = PreviewBook::new(Timer::default());
    let original = grant(&book);
    let mut token = original.clone();
    token.profile_id = "different".into();
    assert!(book.consume("main", "chat", &token).is_err());
    token = original.clone();
    token.scope_revision += 1;
    assert!(book.consume("main", "chat", &token).is_err());
    token = original.clone();
    token.route = "decomposed".into();
    assert!(book.consume("main", "chat", &token).is_err());
    assert!(book.consume("main", "continuity", &original).is_err());
    let replacement = grant(&book);
    assert!(book.consume("main", "chat", &original).is_err());
    let approved = book.consume("main", "chat", &replacement).unwrap();
    assert!(approved.validate("changed input").is_err());
    assert!(approved.validate("digest").is_ok());
}

#[test]
fn restricted_projection_omits_unattributed_history_and_preserves_blank_drafts() {
    for workflow in ["chat", "rewrite", "expand", "condense", "continuity"] {
        let mut input = json!({"workflow":workflow,"conversation_turns":[{"text":"EXCLUDED_BODY"}],
         "loaded_document":{"document_id":"active","story_id":"s","content":""},
         "loaded_context_documents":[{"story_id":"s","document_id":"EXCLUDED_ID","title":"EXCLUDED_TITLE","content":"EXCLUDED_BODY"}],
         "context_documents":[{"story_id":"s","document_id":"EXCLUDED_ID"}]});
        let allowed = [("s".to_string(), "active".to_string())].into_iter().collect();
        project_input(&mut input, &allowed, false).unwrap();
        assert!(!input.to_string().contains("EXCLUDED"));
        assert_eq!(input["loaded_document"]["content"], "");
        assert_eq!(input["context_documents"], json!([]));
    }
}

/// Exercise each real request shape against a disposable settings file in a dedicated process.
#[tokio::test]
async fn explicit_profile_stays_pinned_and_no_follow_up_can_widen_scope() {
    use storytelling_ai_canvas_lib::services::{
        ai_harness::model_connection_profiles::save_model_profile, project_store::project_lifecycle,
    };
    let root = tempfile::tempdir().unwrap();
    let previous = std::env::var_os("STORYWRITER_APP_DATA_DIR");
    std::env::set_var("STORYWRITER_APP_DATA_DIR", root.path());
    let project = project_lifecycle::create_project(root.path(), "Consent").unwrap();
    let mut ids = vec![];
    for name in ["alpha", "beta"] {
        let result=save_model_profile(serde_json::from_value(json!({"profile":{
            "name":name,"model_service_address":format!("http://{name}.invalid/v1"),"model_name":name,
            "context_limit":32768,"request_mode":"chat"
        },"make_active":true})).unwrap()).unwrap();
        ids.push(result.active_profile_id.unwrap());
    }
    for (id, name) in ids.iter().zip(["alpha", "beta"]) {
        for workflow in ["chat", "rewrite", "expand", "condense", "continuity"] {
            let input = json!({"project_path":project.path,"story_id":"story-main","document_id":"chapter-1",
                "workflow":workflow,"question":"Where?","selection":{"start":0,"end":3,"text":"abc"},
                "loaded_document":{"story_id":"story-main","document_id":"chapter-1","title":"One","content":"abc","word_count":1,"scene_count":1}});
            let preview = prepare(
                "main",
                PrepareRequest {
                    operation_id: uuid::Uuid::new_v4().to_string(),
                    session_id: "session".into(),
                    workflow: workflow.into(),
                    profile_id: Some(id.clone()),
                    scope: Scope::default(),
                    input: input.clone(),
                },
            )
            .unwrap();
            assert_eq!(preview["model"], name);
            assert!(!preview.to_string().contains("api_key"));
            let token: Execution = serde_json::from_value(preview["execution"].clone()).unwrap();
            let (bound, _) = authorize("main", workflow, input, Some(token)).unwrap();
            within(bound, async {
                assert_eq!(pinned_profile().unwrap().model_name, name);
                tokio::task::yield_now().await;
                assert!(permits("story-main", "chapter-1"));
                assert!(!permits("world-entry", "EXCLUDED_ID"));
                assert_eq!(pinned_profile().unwrap().model_name, name);
            })
            .await;
            assert!(pinned_profile().is_none());
        }
    }
    // A disk edit between preview and submission invalidates the old approval even when
    // the command envelope itself has not changed. Neither path needs a network transport.
    let input = json!({"project_path":project.path,"story_id":"story-main","document_id":"chapter-1",
        "question":"What changed?"});
    let token_for = |value: serde_json::Value| -> Execution {
        let preview = prepare(
            "main",
            PrepareRequest {
                operation_id: uuid::Uuid::new_v4().to_string(),
                session_id: "session".into(),
                workflow: "chat".into(),
                profile_id: None,
                scope: Scope::default(),
                input: value,
            },
        )
        .unwrap();
        serde_json::from_value(preview["execution"].clone()).unwrap()
    };
    let token = token_for(input.clone());
    let mut changed = input.clone();
    changed["question"] = json!("A new instruction");
    assert_eq!(
        authorize("main", "chat", changed, Some(token)).err().as_deref(),
        Some("stale_source")
    );
    let token = token_for(input.clone());
    project_lifecycle::save_document(&project.path, "story-main", "chapter-1", "Updated on disk")
        .unwrap();
    assert_eq!(
        authorize("main", "chat", input, Some(token)).err().as_deref(),
        Some("stale_source")
    );
    qualified_disclosure_checks(std::path::Path::new(&project.path)).await;
    scene_disclosure_checks(std::path::Path::new(&project.path)).await;
    // The provider capture exercises multiple complete asynchronous workflows.
    // Keep its state off the parent test's limited Windows thread stack.
    Box::pin(scene_scope_contract::check()).await;
    continuity_scope_contract::check().await;
    if let Some(path) = previous {
        std::env::set_var("STORYWRITER_APP_DATA_DIR", path)
    } else {
        std::env::remove_var("STORYWRITER_APP_DATA_DIR")
    }
}

/// Keep all profile-dependent cases in the same isolated test process and settings lifetime.
async fn qualified_disclosure_checks(root: &std::path::Path) {
    use storytelling_ai_canvas_lib::services::{
        document_store::create_stories::create_story,
        project_store::project_lifecycle::save_document,
    };
    let make_story = |name: &str| {
        create_story(
            serde_json::from_value(json!({
                "project_path":root,"name":name,"kind":"novel","status":"draft","logline":""
            }))
            .unwrap(),
        )
        .unwrap()
    };
    let other = make_story("Earlier");
    let denied = make_story("FORBIDDEN_TITLE");
    let body = format!("The quartz compass points east.\n\n{}", "Unrelated prose. ".repeat(3000));
    save_document(root, &other.story.id, "chapter-1", &body).unwrap();
    save_document(root, &denied.story.id, "chapter-1", "FORBIDDEN_BODY quartz compass").unwrap();
    let source = |story: &str| json!({"project_id":other.workspace.project_id,"kind":"manuscript","story_id":story,"document_id":"chapter-1"});
    let key = source(&other.story.id);
    let excluded = source(&denied.story.id);
    let input = json!({"project_path":root,"story_id":"story-main","document_id":"chapter-1",
        "question":"quartz compass","conversation_turns":[{"role":"assistant","text":"FORBIDDEN_HISTORY"}]});
    let preview = |scope: serde_json::Value, request: &serde_json::Value| {
        prepare(
            "main",
            PrepareRequest {
                operation_id: uuid::Uuid::new_v4().to_string(),
                session_id: "duplicate".into(),
                workflow: "chat".into(),
                profile_id: None,
                scope: serde_json::from_value(scope).unwrap(),
                input: request.clone(),
            },
        )
    };
    // A bare id cannot select either chapter, a forged project key cannot import one.
    assert_eq!(
        preview(json!({"mode":"selected","document_ids":["chapter-1"]}), &input).unwrap_err(),
        "invalid_scope"
    );
    let mut foreign = key.clone();
    foreign["project_id"] = json!("another-project");
    assert_eq!(
        preview(json!({"mode":"selected","source_keys":[foreign]}), &input).unwrap_err(),
        "invalid_scope"
    );
    assert_eq!(
        preview(json!({"mode":"selected","source_keys":[key,key]}), &input).unwrap_err(),
        "invalid_scope"
    );
    let choice = json!({"mode":"selected","source_keys":[key]});
    // Ambiguous overlays outside the approved set cannot affect disclosure or reveal their text.
    let mut alternate = input.clone();
    alternate["loaded_context_documents"] = json!([
        {"story_id":denied.story.id,"document_id":"chapter-1","title":"A","content":"FORBIDDEN_ALPHA","word_count":1,"scene_count":1},
        {"story_id":denied.story.id,"document_id":"chapter-1","title":"B","content":"FORBIDDEN_BETA","word_count":1,"scene_count":1}
    ]);
    let restricted = preview(choice.clone(), &alternate).unwrap();
    assert!(restricted["omitted"]
        .as_array()
        .unwrap()
        .iter()
        .any(|item| item["source"] == excluded));
    assert!(!restricted.to_string().contains("FORBIDDEN_ALPHA"));
    assert!(preview(json!({"mode":"project"}), &alternate).is_err());
    let view = preview(choice.clone(), &input).unwrap();
    assert_eq!(view["included"].as_array().unwrap().len(), 2);
    assert_eq!(view["evidence"][0]["anchor"]["source"], key);
    assert!(view["evidence"][0]["anchor"]["quote"].as_str().unwrap().contains("quartz compass"));
    assert!(view["evidence"][0]["anchor"]["quote"].as_str().unwrap().len() < 2048);
    let token = |v: &serde_json::Value| serde_json::from_value(v["execution"].clone()).unwrap();
    let (bound, projected) = authorize("main", "chat", input.clone(), Some(token(&view))).unwrap();
    assert!(!projected.to_string().contains("FORBIDDEN"));
    within(bound, async {
        assert!(permits(&other.story.id, "chapter-1"));
        assert!(!permits(&denied.story.id, "chapter-1"));
        let passages = approved_candidates().unwrap();
        assert!(passages.iter().any(|p| p.content.contains("quartz compass")));
        assert!(passages.iter().all(|p| !p.content.contains("FORBIDDEN")));
        capture_scoped_send(projected, &key, "points east").await;
    })
    .await;
    // Simulate an unavailable model in routine tests, even on machines with a real install.
    // A separate opt-in run can exercise the same disclosure boundary with actual weights.
    let semantic = json!({"mode":"selected","source_keys":[key],"excluded_sources":[excluded],
        "semantic":true});
    let mut paraphrase = input.clone();
    paraphrase["question"] = json!("automobile");
    paraphrase["loaded_context_documents"] = json!([
        {"story_id":other.story.id,"document_id":"chapter-1","title":"Earlier",
            "content":"The car sped down the highway.","word_count":6,"scene_count":1},
        {"story_id":denied.story.id,"document_id":"chapter-1","title":"FORBIDDEN_TITLE",
            "content":"FORBIDDEN automobile","word_count":2,"scene_count":1}
    ]);
    if std::env::var("STORYWRITER_TEST_SEMANTIC_MODEL").as_deref() == Ok("1") {
        let ranked = preview(semantic, &paraphrase).unwrap();
        assert_eq!(ranked["blockers"], json!([]));
        assert_eq!(ranked["evidence"].as_array().unwrap().len(), 1);
        assert!(ranked["evidence"][0]["reason"].as_str().unwrap().contains("Semantic match"));
        let (bound, projected) =
            authorize("main", "chat", paraphrase, Some(token(&ranked))).unwrap();
        assert!(!projected.to_string().contains("FORBIDDEN"));
        within(bound, capture_scoped_send(projected, &key, "car sped")).await;
    } else {
        let variable = "STORYWRITER_SEMANTIC_MODEL_DIR";
        let before = std::env::var_os(variable);
        std::env::set_var(variable, root.join("missing-weights"));
        let unavailable = preview(semantic, &paraphrase).unwrap();
        assert!(unavailable["blockers"].to_string().contains("Meaning search"));
        assert!(authorize("main", "chat", paraphrase, Some(token(&unavailable))).is_err());
        if let Some(value) = before {
            std::env::set_var(variable, value);
        } else {
            std::env::remove_var(variable);
        }
    }
    // A small selection in a long draft must not substitute the whole chapter for
    // the disclosure estimate, or lose the permitted supporting excerpt at rendering.
    let lead = format!("FORBIDDEN_DISTANT {} Near the pier 🌊 ", "風🌊".repeat(7000));
    let start = lead.encode_utf16().count();
    let selection = json!({"workflow":"rewrite","project_path":root,"story_id":"story-main","document_id":"chapter-1",
        "selection":{"start":start,"end":start+14,"text":"quartz compass"},
        "loaded_document":{"story_id":"story-main","document_id":"chapter-1","title":"One",
            "content":format!("{lead}quartz compass was found."),"word_count":10,"scene_count":1}});
    let edit = prepare(
        "main",
        PrepareRequest {
            operation_id: uuid::Uuid::new_v4().to_string(),
            session_id: "selection".into(),
            workflow: "rewrite".into(),
            profile_id: None,
            scope: serde_json::from_value(choice.clone()).unwrap(),
            input: selection.clone(),
        },
    )
    .unwrap();
    assert_eq!(edit["blockers"], json!([]));
    assert!(edit["budget"]["input_tokens"].as_u64().unwrap() > 1000);
    let (bound, projected) = authorize("main", "rewrite", selection, Some(token(&edit))).unwrap();
    within(bound, capture_scoped_send(projected, &key, "points east")).await;
    let project = preview(json!({"mode":"project","excluded_sources":[excluded]}), &input).unwrap();
    let (_, projected) = authorize("main", "chat", input.clone(), Some(token(&project))).unwrap();
    assert!(!projected.to_string().contains("FORBIDDEN"));
    // Hidden drafts and discarded history cannot become a version oracle.
    let restricted = preview(choice.clone(), &input).unwrap();
    let mut outside = input.clone();
    outside["conversation_turns"] = json!([{"role":"assistant","text":"FORBIDDEN_CHANGED"}]);
    outside["loaded_context_documents"] = json!([{"story_id":denied.story.id,"document_id":"chapter-1",
        "title":"Other","content":"FORBIDDEN_CHANGED","word_count":1,"scene_count":0}]);
    let (_, filtered) = authorize("main", "chat", outside, Some(token(&restricted))).unwrap();
    assert!(!filtered.to_string().contains("FORBIDDEN"));
    let mut blank = input.clone();
    blank["loaded_context_documents"] = json!([{"story_id":other.story.id,"document_id":"chapter-1",
        "title":"Earlier","content":"","word_count":0,"scene_count":0}]);
    assert_eq!(preview(choice.clone(), &blank).unwrap()["evidence"], json!([]));
    let mut conflict = blank.clone();
    conflict["loaded_context_documents"].as_array_mut().unwrap().push(json!({
        "story_id":other.story.id,"document_id":"chapter-1","title":"Earlier",
        "content":"Conflicting draft","word_count":2,"scene_count":0
    }));
    assert_eq!(preview(choice.clone(), &conflict).unwrap_err(), "ambiguous_open_buffer");
    for scope in [
        json!({"mode":"project","pinned_sources":[key],"excluded_sources":[key]}),
        json!({"mode":"project","pinned_sources":[source("missing")]}),
        json!({"mode":"project","pinned_sources":[key]}),
    ] {
        let blocked = preview(scope, &input).unwrap();
        assert!(!blocked["blockers"].as_array().unwrap().is_empty());
        assert!(authorize("main", "chat", input.clone(), Some(token(&blocked))).is_err());
    }
    let before = preview(choice, &input).unwrap();
    save_document(root, &other.story.id, "chapter-1", "New text").unwrap();
    assert_eq!(
        authorize("main", "chat", input, Some(token(&before))).err().as_deref(),
        Some("stale_source")
    );
}

/// Verify authorization of a record independently of the owner's body, alias and history.
async fn scene_disclosure_checks(root: &std::path::Path) {
    use storytelling_ai_canvas_lib::services::world_store::{
        create_world_categories::create_world_category, create_world_entries::create_world_entry,
    };
    let category = create_world_category(
        serde_json::from_value(json!({"project_path":root,"name":"Locations",
        "icon_key":"map","accent_color":"#119955"}))
        .unwrap(),
    )
    .unwrap()
    .category;
    let entry = create_world_entry(
        serde_json::from_value(json!({"project_path":root,"category_id":category.id,
        "name":"Bay","status":"canon","summary":"FORBIDDEN_OWNER_NOTE"}))
        .unwrap(),
    )
    .unwrap()
    .entry;
    let claim = |id: &str, status: &str, year: i32| {
        json!({"entry_id":entry.id,"id":id,"predicate":"cargo","value":id,
        "source":"author","status":status,"valid_from":year,"valid_to":year+9,"confidence":1.0})
        .to_string()
    };
    let path = root.join("world/entries").join(format!("{}.facts.jsonl", entry.id));
    std::fs::write(
        &path,
        [
            claim("CurrentCargo", "accepted", 1),
            claim("FutureCargo", "accepted", 11),
            claim("UnapprovedCargo", "proposed", 1),
        ]
        .join("\n"),
    )
    .unwrap();
    let key = json!({"project_id":entry.project_id,"kind":"world_fact","story_id":null,"document_id":entry.id});
    let input = json!({"project_path":root,"story_id":"story-main","document_id":"chapter-1","question":"cargo",
        "conversation_turns":[{"role":"assistant","text":"FORBIDDEN_HISTORY"}]});
    let preview = |temporal: serde_json::Value| {
        prepare(
            "main",
            PrepareRequest {
                operation_id: uuid::Uuid::new_v4().to_string(),
                session_id: "flashback".into(),
                workflow: "chat".into(),
                profile_id: None,
                input: input.clone(),
                scope: serde_json::from_value(json!({
            "mode":"selected","source_keys":[key],"pinned_sources":[key],"temporal":temporal}))
                .unwrap(),
            },
        )
        .unwrap()
    };
    let scene = json!({"mode":"scene","cutoff":5,"viewpoint_id":"FORBIDDEN_VIEWPOINT"});
    let view = preview(scene.clone());
    assert_eq!(view["blockers"], json!([]));
    assert_eq!(view["evidence"].as_array().unwrap().len(), 1);
    assert_eq!(view["evidence"][0]["anchor"]["field"], "CurrentCargo");
    let token = |v: &serde_json::Value| serde_json::from_value(v["execution"].clone()).unwrap();
    let (bound, projected) = authorize("main", "chat", input.clone(), Some(token(&view))).unwrap();
    within(bound, async {
        assert!(!permits("world-entry", &entry.id));
        capture_scoped_send(projected, &key, "CurrentCargo").await;
    })
    .await;
    let unknown = preview(json!({"mode":"scene"}));
    assert!(!unknown["blockers"].as_array().unwrap().is_empty());
    let research = preview(json!({"mode":"research"}));
    assert_eq!(research["evidence"].as_array().unwrap().len(), 2);
    // The same dated fact becomes eligible only for its named reader at the learned year.
    // An annotation-only edit must invalidate a prepared send even if the quote is unchanged.
    let original = std::fs::read_to_string(&path).unwrap();
    let restrict = |year| {
        let mut fact: serde_json::Value =
            serde_json::from_str(&claim("CurrentCargo", "accepted", 1)).unwrap();
        fact["story_context"] = json!({"known_by":[{"entry_id":entry.id,"learned_year":year}]});
        std::fs::write(&path, fact.to_string()).unwrap();
    };
    restrict(5);
    for denied in [
        scene.clone(),
        json!({"mode":"scene","cutoff":4,"viewpoint_id":entry.id}),
        json!({"mode":"scene","cutoff":5}),
    ] {
        let hidden = preview(denied);
        assert!(!hidden["blockers"].as_array().unwrap().is_empty());
        assert!(!hidden.to_string().contains("CurrentCargo"));
    }
    let known = preview(json!({"mode":"scene","cutoff":5,"viewpoint_id":entry.id}));
    assert_eq!(known["evidence"][0]["anchor"]["field"], "CurrentCargo");
    assert!(known["evidence"][0]["reason"].as_str().unwrap().contains("learned"));
    assert!(!known["evidence"].to_string().contains("known_by"));
    restrict(4);
    assert_eq!(
        authorize("main", "chat", input.clone(), Some(token(&known))).err().as_deref(),
        Some("stale_source")
    );
    std::fs::write(&path, original).unwrap();
    let prior = preview(scene);
    std::fs::write(&path, claim("CurrentCargo", "accepted", 2)).unwrap();
    assert_eq!(
        authorize("main", "chat", input, Some(token(&prior))).err().as_deref(),
        Some("stale_source")
    );
}

/// Inspect the actual rendered messages, including the final optional-evidence budget pass.
async fn capture_scoped_send(
    projected: serde_json::Value,
    expected_key: &serde_json::Value,
    marker: &str,
) {
    use storytelling_ai_canvas_lib::services::ai_harness::{
        assistant_chat::ask_assistant_chat,
        execution::{AttemptProvider, AttemptRequest, ProviderEvent},
        model_client::with_provider,
        selection_edit::rewrite_selection,
    };
    #[derive(Default)]
    struct Capture(Vec<serde_json::Value>);
    impl AttemptProvider for Capture {
        fn observe_request(&mut self, body: &serde_json::Value) {
            self.0.push(body.clone());
        }
        fn provide(&mut self, request: &AttemptRequest) -> Result<Vec<ProviderEvent>, String> {
            let actions = if request.phase == "rewrite" {
                json!([{"action_type":"stage_manuscript_text","replacement_text":"the crystal compass"}])
            } else {
                json!([])
            };
            let reply =
                json!({"workflow":request.phase,"status":"success","user_visible_text":"Ready.",
                "proposed_actions":actions,"metadata":{"evidence":["forged"],"evidence_dependencies":["forged"]},"warnings":[],"errors":[]})
                .to_string();
            let frame = json!({"choices":[{"delta":{"content":reply},"finish_reason":"stop"}]});
            Ok(vec![
                ProviderEvent {
                    elapsed_ms: 1,
                    event: json!({"kind":"frame","text":format!("data: {frame}\n\ndata: [DONE]\n\n")}),
                },
                ProviderEvent { elapsed_ms: 2, event: json!({"kind":"end"}) },
            ])
        }
    }
    let capture = Arc::new(std::sync::Mutex::new(Capture::default()));
    let edit = projected["workflow"] == "rewrite";
    let response = with_provider(pinned_profile().unwrap(), capture.clone(), async move {
        if edit {
            rewrite_selection(serde_json::from_value(projected).unwrap())
                .await
                .unwrap()
                .parsed_response
        } else {
            ask_assistant_chat(serde_json::from_value(projected).unwrap())
                .await
                .unwrap()
                .parsed_response
        }
    })
    .await;
    let messages = capture.lock().unwrap();
    assert_eq!(messages.0.len(), 1);
    let wire = messages.0[0]["messages"].to_string();
    assert!(wire.contains(marker));
    if edit {
        assert!(wire.contains("Near the pier 🌊") && wire.contains("was found."));
        assert!(wire.len() < 16_384);
    }
    if approved_scene().mode == "scene" {
        assert!(
            wire.contains("Scene cutoff year 5") && wire.contains("Viewpoint knowledge is unknown")
        );
        assert!(!wire.contains("FutureCargo") && !wire.contains("UnapprovedCargo"));
    }
    assert!(!wire.contains("FORBIDDEN") && !wire.contains("Unrelated prose"));
    assert_eq!(&response.metadata["evidence"][0]["anchor"]["source"], expected_key);
    let dependencies = response.metadata["evidence_dependencies"].as_array().unwrap();
    // Review must use the original scene even after the author's active viewpoint changes.
    if expected_key["kind"] == "world_fact" {
        let claim =
            dependencies.iter().find(|d| d["field"] == format!("metadata:{marker}")).unwrap();
        assert_eq!(claim["authority"], json!(approved_scene()));
    }
    // Only the active chapter's structure fingerprint may accompany supporting evidence.
    let active = json!({"project_id":expected_key["project_id"],"kind":"manuscript",
        "story_id":"story-main","document_id":"chapter-1"});
    let mut structure = dependencies.iter().filter(|d| d["field"] == "scene_structure");
    assert_eq!(structure.next().unwrap()["source"], active);
    assert!(structure.next().is_none());
    assert!(dependencies
        .iter()
        .filter(|d| d["field"] != "scene_structure")
        .all(|d| &d["source"] == expected_key));
    assert!(dependencies
        .iter()
        .any(|d| d["field"] == response.metadata["evidence"][0]["anchor"]["field"]));
    assert!(dependencies.iter().any(|d| d["field"].as_str().unwrap().starts_with("metadata")));
}
