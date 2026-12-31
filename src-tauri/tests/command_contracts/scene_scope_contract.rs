//! Scene policy and selection disclosure at the final offline provider boundary.
//! The parent test supplies isolated settings and a synthetic active profile.
use serde_json::{json, Value};
use std::{
    fs,
    path::Path,
    sync::{Arc, Mutex},
};
use storytelling_ai_canvas_lib::services::{
    ai_harness::{
        assistant_chat::ask_assistant_chat,
        disclosure::{
            authorize, pinned_profile, prepare, within, Approved, Execution, PrepareRequest,
        },
        execution::{AttemptProvider, AttemptRequest, ProviderEvent},
        model_client::with_provider,
        selection_edit::rewrite_selection,
    },
    document_store::{create_chapters::create_chapter, scene_history::review, scenes::Chapter},
    project_store::project_lifecycle::{create_project, read_workspace, save_document},
    search::memory::{search_story_memory, validate_story_evidence},
    world_store::{
        create_world_categories::create_world_category, create_world_entries::create_world_entry,
    },
};

/// Record the exact final user messages and optionally ask for one permitted source.
#[derive(Default)]
struct Recorder {
    followup: Option<String>,
    /// Only the first request is deterministic before the model replies.
    first_budget: Option<Value>,
    /// Repeat an untrusted tool batch until the harness stops or rejects it.
    batch: Option<Value>,
    prompts: Vec<String>,
}

impl AttemptProvider for Recorder {
    fn observe_request(&mut self, body: &Value) {
        if let Some(estimate) = self.first_budget.take() {
            let messages: Vec<_> = serde_json::from_value(body["messages"].clone()).unwrap();
            let cost = storytelling_ai_canvas_lib::services::ai_harness::budget::estimate_messages(
                &messages,
            )
            .unwrap();
            assert_eq!(estimate["input_tokens"], cost);
            assert_eq!(estimate["output_tokens"], body["max_tokens"]);
        }
        self.prompts.push(
            body["messages"].as_array().unwrap().last().unwrap()["content"]
                .as_str()
                .unwrap()
                .into(),
        );
    }

    fn provide(&mut self, request: &AttemptRequest) -> Result<Vec<ProviderEvent>, String> {
        let (status, actions) = if let Some(actions) = self.batch.clone() {
            ("needs_context", actions)
        } else if let Some(path) = self.followup.take() {
            (
                "needs_context",
                json!([{"action_type":"request_context_documents","document_ids":[path]}]),
            )
        } else if request.phase == "rewrite" {
            (
                "success",
                json!([{"action_type":"stage_manuscript_text","replacement_text":"The needle"}]),
            )
        } else {
            ("success", json!([]))
        };
        let reply = json!({"workflow":request.phase,"status":status,"user_visible_text":"Ready.",
            "proposed_actions":actions,"metadata":{},"warnings":[],"errors":[]});
        let frame =
            json!({"choices":[{"delta":{"content":reply.to_string()},"finish_reason":"stop"}]});
        Ok(vec![
            ProviderEvent {
                elapsed_ms: 1,
                event: json!({"kind":"frame","text":format!("data: {frame}\n\ndata: [DONE]\n\n")}),
            },
            ProviderEvent { elapsed_ms: 2, event: json!({"kind":"end"}) },
        ])
    }
}

/// Compare all passes in a workflow without a network transport or a live model.
async fn capture(
    request: (Approved, Value),
    followup: Option<String>,
) -> (Vec<String>, Value) {
    capture_checked(request, followup, None).await
}

/// Independently count the final provider envelope after content filtering and fitting.
async fn capture_checked(
    (approved, input): (Approved, Value),
    followup: Option<String>,
    first_budget: Option<Value>,
) -> (Vec<String>, Value) {
    within(approved, async {
        let recorder = Arc::new(Mutex::new(Recorder { followup, first_budget, ..Default::default() }));
        let reply = with_provider(pinned_profile().unwrap(), recorder.clone(), async move {
            if input["workflow"] == "rewrite" {
                rewrite_selection(serde_json::from_value(input).unwrap())
                    .await
                    .unwrap()
                    .parsed_response
            } else {
                ask_assistant_chat(serde_json::from_value(input).unwrap())
                    .await
                    .unwrap()
                    .parsed_response
            }
        })
        .await;
        let messages = recorder.lock().unwrap().prompts.clone();
        (messages, reply.metadata)
    })
    .await
}

/// Use the same versioned planning operation as the outline.
fn plan(root: &Path, chapter: &str, index: usize, year: i32, pov: &str) {
    let req = json!({"project":read_workspace(root).unwrap().project_id,"story":"story-main",
        "guards":[{"id":chapter,"version":Chapter::load(root,"story-main",chapter).unwrap().version()}],
        "action":{"kind":"plan","index":index,"plan":{"year":year,"pov":pov,"notes":"PRIVATE_PLAN"}}});
    let preview = review(root, &req, None).unwrap();
    review(root, &req, preview["token"].as_str()).unwrap();
}

/// Every mutation creates a fresh approval ticket and reruns projection.
fn preview(flow: &str, input: &Value, scope: &Value) -> (Value, Execution) {
    let view = prepare(
        "scene",
        PrepareRequest {
            operation_id: uuid::Uuid::new_v4().to_string(),
            session_id: "scope".into(),
            workflow: flow.into(),
            profile_id: None,
            scope: serde_json::from_value(scope.clone()).unwrap(),
            input: input.clone(),
        },
    )
    .unwrap();
    let execution = serde_json::from_value(view["execution"].clone()).unwrap();
    (view, execution)
}

/// The same tiny chapter and learned pin need a larger window for unrestricted chat.
/// Advice is an explicit author choice and uses a different, much smaller system prompt.
async fn check_chat_windows(chat: &Value, scope: &Value) {
    use storytelling_ai_canvas_lib::services::ai_harness::model_connection_profiles::save_model_profile;
    let profiles = save_model_profile(serde_json::from_value(json!({"profile":{
        "name":"Small offline","model_service_address":"http://small.invalid/v1",
        "model_name":"small","context_limit":8192,"request_mode":"chat"
    },"make_active":false})).unwrap()).unwrap();
    let mut small = chat.clone();
    small["model_profile_id"] =
        json!(profiles.profiles.iter().find(|p| p.name == "Small offline").unwrap().id);
    let (view, ticket) = preview("chat", &small, scope);
    let budget = &view["budget"];
    assert_eq!(view["context_limit"], 8192);
    assert!(budget["instruction_tokens"].as_u64().unwrap() > 8192);
    assert_eq!(budget["shortfall"], budget["input_tokens"].as_u64().unwrap() + 410 + 256 - 8192);
    assert_eq!(budget["output_tokens"], 0);
    assert!(view["blockers"].to_string().contains("instructions alone"));
    assert!(authorize("scene", "chat", small.clone(), Some(ticket)).is_err());

    // The analysis prompt fits, but the guaranteed next drafting call cannot.
    let mut rewrite = small.clone();
    rewrite["question"] = json!("Rewrite the chapter in the past tense.");
    let (plan, denied) = preview("chat", &rewrite, &json!({"mode":"active"}));
    assert_eq!(plan["budget"]["phase"], "contract");
    assert_eq!(plan["budget"]["shortfall"], 0);
    assert!(plan["blockers"].to_string().contains("rewrite after planning"));
    assert!(authorize("scene", "chat", rewrite.clone(), Some(denied)).is_err());

    // A deliberate broad revision can use sections on a supporting profile. Switching
    // to direct changes the initial output class; Ask never inherits this split.
    let profiles = save_model_profile(serde_json::from_value(json!({"profile":{
        "name":"Sections offline","model_service_address":"http://sections.invalid/v1",
        "model_name":"sections","context_limit":32768,"decomposition_enabled":true,
        "request_mode":"chat"
    },"make_active":false})).unwrap()).unwrap();
    rewrite["model_profile_id"] =
        json!(profiles.profiles.iter().find(|p| p.name == "Sections offline").unwrap().id);
    rewrite["creative"] = json!({"action":"revise","focus":"general"});
    let (plan, mut direct) = preview("chat", &rewrite, &json!({"mode":"active"}));
    assert_eq!(plan["routes"], json!(["automatic","direct"]));
    assert_eq!(plan["budget"]["phase"], "sections");
    assert_eq!(plan["direct_budget"]["phase"], "chat");
    direct.route = "direct".into();
    capture_checked(
        authorize("scene", "chat", rewrite.clone(), Some(direct)).unwrap(),
        None,
        Some(plan["direct_budget"].clone()),
    )
    .await;
    rewrite["creative"] = json!({"action":"ask","focus":"general"});
    let (advice, _) = preview("chat", &rewrite, &json!({"mode":"active"}));
    assert_eq!(advice["routes"], json!(["direct"]));

    small["creative"] = json!({"action":"ask","focus":"general"});
    let (view, ticket) = preview("chat", &small, scope);
    assert_eq!(view["blockers"], json!([]));
    assert_eq!(view["budget"]["shortfall"], 0);
    assert_eq!(view["budget"]["target"]["document_id"], "chapter-1");
    let (wire, _) = capture_checked(
        authorize("scene", "chat", small.clone(), Some(ticket)).unwrap(),
        None,
        Some(view["budget"].clone()),
    )
    .await;
    assert!(wire[0].contains("LEARNED_MARK"));

    // Unicode history and optional evidence are still useful on small windows.
    small["conversation_turns"] = json!([
        {"role":"user","text":"Where did the crew find it?"},
        {"role":"assistant","text":"At the quay 🛶."}
    ]);
    let (view, ticket) = preview("chat", &small, &json!({"mode":"project"}));
    assert_eq!(view["history"].as_array().unwrap().len(), 2);
    assert_eq!(view["budget"]["omitted_history"], 0);
    assert!(!view["evidence"].as_array().unwrap().is_empty());
    assert_eq!(view["budget"]["omitted_evidence"], json!([]));
    capture_checked(
        authorize("scene", "chat", small, Some(ticket)).unwrap(),
        None,
        Some(view["budget"].clone()),
    )
    .await;
}

/// The active scene, a supporting chapter and a note each contain independent markers.
pub(super) async fn check() {
    let temp = tempfile::tempdir().unwrap();
    let project = create_project(temp.path(), "Scene coverage").unwrap();
    let root = Path::new(&project.path);
    let p = read_workspace(root).unwrap().project_id;
    let category = create_world_category(
        serde_json::from_value(json!({
            "project_path":root,"name":"Readers","icon_key":"map","accent_color":"#119955"
        }))
        .unwrap(),
    )
    .unwrap()
    .category;
    let entry = create_world_entry(serde_json::from_value(json!({
        "project_path":root,"category_id":category.id,"name":"Sailor","status":"canon","summary":""
    })).unwrap()).unwrap().entry;
    let body = "🌊 Needle begins here.\r\n\r\n***\r\n\r\nLater ADJACENT_SECRET.";
    save_document(root, "story-main", "chapter-1", body).unwrap();
    plan(root, "chapter-1", 0, 5, &entry.id);
    plan(root, "chapter-1", 1, 25, &entry.id);
    let policy = json!({"mode":"scene","cutoff":5,"viewpoint_id":entry.id});
    let mut active = json!({"mode":"active","strict_scene":true,"temporal":policy});
    let edit = json!({"project_path":root,"story_id":"story-main","document_id":"chapter-1","workflow":"rewrite",
        "selection":{"start":3,"end":9,"text":"Needle"},"loaded_document":{"story_id":"story-main","document_id":"chapter-1",
            "title":"One","content":body.replace("begins","starts"),"word_count":6,"scene_count":2}});
    // A date on the scene cannot certify every sentence inside it.
    let (limited, ticket) = preview("rewrite", &edit, &active);
    assert_eq!(limited["selection"]["excerpt"], "[selected text]");
    let (wire, _) =
        capture(authorize("scene", "rewrite", edit.clone(), Some(ticket)).unwrap(), None).await;
    assert!(!wire[0].contains("starts here") && !wire[0].contains("ADJACENT_SECRET"));
    active["selection_context"] = json!("scene");
    let (v, t) = preview("rewrite", &edit, &active);
    assert_eq!(v["blockers"], json!([]));
    assert_eq!(v["selection"]["excerpt"], "🌊 [selected text] starts here.");
    assert_eq!(v["selection"]["before_bytes"], 5);
    assert_eq!(v["evidence"], json!([]));
    let (wire, _) =
        capture(authorize("scene", "rewrite", edit.clone(), Some(t)).unwrap(), None).await;
    assert!(wire[0].contains(v["selection"]["excerpt"].as_str().unwrap()));
    assert!(!wire[0].contains("ADJACENT_SECRET"));
    let mut expanded = active.clone();
    expanded["selection_context"] = json!("nearby");
    let (v, t) = preview("rewrite", &edit, &expanded);
    let (wire, _) =
        capture(authorize("scene", "rewrite", edit.clone(), Some(t)).unwrap(), None).await;
    let excerpt = v["selection"]["excerpt"].as_str().unwrap();
    assert!(excerpt.contains("\r\n***\r\n") && excerpt.contains("ADJACENT_SECRET"));
    assert!(wire[0].contains(excerpt));
    let mut crossing = edit.clone();
    let selected = edit["loaded_document"]["content"].as_str().unwrap();
    crossing["selection"] =
        json!({"start":0,"end":selected.encode_utf16().count(),"text":selected});
    let (v, t) = preview("rewrite", &crossing, &active);
    assert_eq!(v["selection"]["needs_choice"], true);
    assert!(authorize("scene", "rewrite", crossing.clone(), Some(t)).is_err());
    expanded["selection_context"] = json!("selection");
    assert_eq!(preview("rewrite", &crossing, &expanded).0["blockers"], json!([]));

    let second = create_chapter(
        serde_json::from_value(json!({"project_path":root,"story_id":"story-main",
        "title":"Harbor","kind":"chapter","status":"draft"}))
        .unwrap(),
    )
    .unwrap()
    .document
    .id;
    save_document(root, "story-main", &second, "The compass hides SUPPORT_SECRET.\nA second line.")
        .unwrap();
    let key =
        json!({"kind":"manuscript","project_id":p,"story_id":"story-main","document_id":second});
    let mut scope =
        json!({"mode":"selected","source_keys":[key],"strict_scene":true,"temporal":policy});
    let chat = json!({"project_path":root,"story_id":"story-main","document_id":"chapter-1","question":"compass"});
    Box::pin(followup_permissions(&chat, &key, &edit)).await;
    let (blocked, t) = preview("chat", &chat, &scope);
    assert!(blocked["target_warning"].is_string());
    assert!(authorize("scene", "chat", chat.clone(), Some(t)).is_err());
    scope["allow_full_target"] = json!(true);
    assert_eq!(preview("chat", &chat, &scope).0["evidence"], json!([]));
    plan(root, &second, 0, 4, &entry.id);
    // A saved plan cannot certify the contents of a different open draft.
    let mut dirty = chat.clone();
    dirty["loaded_context_documents"] = json!([{"story_id":"story-main","document_id":second,
        "title":"Harbor","content":"A compass reveals an unsaved secret.","word_count":6,"scene_count":1}]);
    assert_eq!(preview("chat", &dirty, &scope).0["evidence"], json!([]));
    let mut wrong_pov = scope.clone();
    wrong_pov["temporal"]["viewpoint_id"] = json!("other-viewpoint");
    assert_eq!(preview("chat", &chat, &wrong_pov).0["evidence"], json!([]));
    let (_, old) = preview("chat", &chat, &scope);
    let (v, t) = preview("chat", &chat, &scope);
    let (wire, metadata) =
        capture(authorize("scene", "chat", chat.clone(), Some(t)).unwrap(), None).await;
    assert!(wire[0].contains(v["active_text"].as_str().unwrap()));
    assert!(wire[0].contains("SUPPORT_SECRET") && !wire[0].contains("PRIVATE_PLAN"));
    let validate = || {
        validate_story_evidence(serde_json::from_value(json!({"project_path":root,
        "anchors":[metadata["evidence"][0]["anchor"]],"dependencies":metadata["evidence_dependencies"]})).unwrap()).unwrap()
    };
    assert!(validate().dependencies_current);
    let (limited, _) = preview("rewrite", &edit, &scope);
    assert_eq!(limited["catalog"], json!([]));
    scope["allow_followups"] = json!(true);
    let (v, t) = preview("rewrite", &edit, &scope);
    assert_eq!(v["catalog"][0]["document_id"], second);
    let path = format!("manuscript/story-main/{second}");
    let (wire, _) =
        capture(authorize("scene", "rewrite", edit.clone(), Some(t)).unwrap(), Some(path)).await;
    assert_eq!(wire.len(), 2);
    assert!(wire[1].contains("SUPPORT_SECRET"));
    for message in wire {
        assert!(message.contains(v["selection"]["excerpt"].as_str().unwrap()));
        assert!(!message.contains("ADJACENT_SECRET"));
    }
    plan(root, &second, 0, 25, &entry.id);
    assert_eq!(
        authorize("scene", "chat", chat.clone(), Some(old)).err().as_deref(),
        Some("stale_source")
    );
    assert!(!validate().dependencies_current);
    assert_eq!(validate().results[0].status, "current");
    let (v, t) = preview("chat", &chat, &scope);
    assert_eq!(v["evidence"], json!([]));
    let (wire, _) = capture(authorize("scene", "chat", chat.clone(), Some(t)).unwrap(), None).await;
    assert!(!wire[0].contains("SUPPORT_SECRET") && !wire[0].contains("Harbor"));
    scope["pinned_sources"] = json!([key]);
    assert_ne!(preview("chat", &chat, &scope).0["blockers"], json!([]));

    // A visible current fact cannot reveal its future expiry or bring back a hidden note.
    let claim = json!({"entry_id":entry.id,"id":"cargo","predicate":"compass","value":"open","source":"author",
        "status":"accepted","valid_from":1,"valid_to":2038,"confidence":1.0});
    let restricted = json!({"entry_id":entry.id,"id":"identity","predicate":"compass identity",
        "value":"NOTE_SECRET","source":"author","status":"accepted","valid_from":1,"confidence":1.0,
        "story_context":{"known_by":[{"entry_id":entry.id,"learned_year":20}],"relationships":[],"caused_by":[]}});
    fs::write(
        root.join("world/entries").join(format!("{}.facts.jsonl", entry.id)),
        format!("{claim}\n{restricted}\n"),
    )
    .unwrap();
    fs::write(root.join(&entry.notes_path), "The compass hides NOTE_SECRET.").unwrap();
    let broader =
        json!({"mode":"project","strict_scene":true,"temporal":policy,"allow_full_target":true});
    let (v, t) = preview("chat", &chat, &broader);
    assert!(v["evidence"]
        .as_array()
        .unwrap()
        .iter()
        .all(|row| !row["reason"].as_str().unwrap().contains("2038")));
    let (wire, _) = capture(authorize("scene", "chat", chat.clone(), Some(t)).unwrap(), None).await;
    assert!(
        wire[0].contains("compass: open") && wire[0].contains("Viewpoint knowledge is unknown")
    );
    // UUIDs in source references can coincidentally contain a four-digit year.
    assert!(wire[0].contains("valid at the scene cutoff") && !wire[0].contains("to 2038"));
    assert!(!wire[0].contains("NOTE_SECRET"));
    for query in ["NOTE_SECRET", "SUPPORT_SECRET"] {
        let search = |strict| {
            search_story_memory(
                serde_json::from_value(json!({"project_path":root,
            "query":query,"strict_scene":strict,"temporal":policy}))
                .unwrap(),
            )
            .unwrap()
            .total
        };
        assert_eq!(search(true), 0);
        assert_eq!(search(false), 1);
    }
    let research = json!({"mode":"project","temporal":{"mode":"research"}});
    let (v, _) = preview("chat", &chat, &research);
    assert!(v["evidence"]
        .as_array()
        .unwrap()
        .iter()
        .any(|row| row["reason"].as_str().unwrap().contains("2038")));
    assert!(v["evidence"].to_string().contains("NOTE_SECRET"));
    ordered_excerpt(root, &second, &entry.id, &chat, &key).await;

    // A requirement on the fact group cannot promote an unrestricted sibling or a
    // fact learned too late. Confirm the final model wire as well as the local preview.
    let fact_key = json!({"kind":"world_fact","project_id":p,"document_id":entry.id});
    let mut confirmed = json!({"mode":"project","strict_scene":true,"temporal":policy,
        "allow_full_target":true,"confirmed_only":true,"pinned_sources":[fact_key]});
    let (blocked, ticket) = preview("chat", &chat, &confirmed);
    assert!(blocked["blockers"].to_string().contains("Unpin unavailable"));
    assert!(authorize("scene", "chat", chat.clone(), Some(ticket)).is_err());
    let known = json!({"entry_id":entry.id,"id":"arrival","predicate":"compass arrival",
        "value":"LEARNED_MARK","source":"author","status":"accepted","valid_from":1,"confidence":1.0,
        "story_context":{"known_by":[{"entry_id":entry.id,"learned_year":5}]}});
    let file = root.join("world/entries").join(format!("{}.facts.jsonl", entry.id));
    fs::write(&file, format!("{claim}\n{restricted}\n{known}\n")).unwrap();
    let (view, ticket) = preview("chat", &chat, &confirmed);
    assert_eq!(view["blockers"], json!([]));
    assert_eq!(view["evidence"].as_array().unwrap().len(), 1);
    assert_eq!(view["evidence"][0]["anchor"]["title"], "World fact");
    assert_eq!(view["context_limit"], 32768);
    let (wire, metadata) = capture_checked(
        authorize("scene", "chat", chat.clone(), Some(ticket)).unwrap(),
        None,
        Some(view["budget"].clone()),
    )
    .await;
    Box::pin(check_chat_windows(&chat, &confirmed)).await;
    assert_eq!(metadata["confirmed_only"], true);
    assert!(wire[0].contains("Confirmed viewpoint knowledge only"));
    assert!(wire[0].contains("LEARNED_MARK"));
    for hidden in ["Sailor", "compass: open", "NOTE_SECRET", "MID_MARK", "Harbor"] {
        assert!(!wire[0].contains(hidden), "Unexpected disclosure of {hidden}");
    }
    confirmed["pinned_sources"] = json!([key]);
    assert!(preview("chat", &chat, &confirmed).0["blockers"].to_string().contains("Unpin"));
    confirmed["pinned_sources"] = json!([]);
    let (_, stale) = preview("chat", &chat, &confirmed);
    fs::write(&file, format!("{claim}\n{restricted}\n")).unwrap();
    assert!(authorize("scene", "chat", chat.clone(), Some(stale)).is_err());
    confirmed["temporal"]["viewpoint_id"] = Value::Null;
    assert!(preview("chat", &chat, &confirmed).0["blockers"]
        .to_string()
        .contains("Choose an existing viewpoint"));
    approved_mentions(root, &category.id, &edit).await;
}

/// A denied tool batch must end the attempt without staging edits or sending a
/// permitted sibling's body. A repeated request can use only the first approved pass.
async fn rejected_batch(input: &Value, scope: &Value, batch: Value, calls: usize) {
    let (view, ticket) = preview("chat", input, scope);
    assert_eq!(view["blockers"], json!([]));
    let (bound, projected) = authorize("scene", "chat", input.clone(), Some(ticket)).unwrap();
    let recorder = Arc::new(Mutex::new(Recorder { batch: Some(batch), ..Default::default() }));
    let error = within(bound, async {
        with_provider(
            pinned_profile().unwrap(),
            recorder.clone(),
            ask_assistant_chat(serde_json::from_value(projected).unwrap()),
        )
        .await
        .unwrap_err()
    })
    .await;
    assert!(error.contains("context_"), "{error}");
    let capture = recorder.lock().unwrap();
    assert_eq!(capture.prompts.len(), calls);
    assert!(!capture.prompts[0].contains("SUPPORT_SECRET"));
    if calls == 2 {
        assert!(capture.prompts[1].contains("SUPPORT_SECRET"));
    }
}

/// Select one chapter with no lexical overlap. Its title and body are independently
/// observable, including when an untrusted caller tries to attach the target twice.
async fn followup_permissions(chat: &Value, key: &Value, edit: &Value) {
    let mut input = chat.clone();
    input["question"] = json!("Weather?");
    let path = format!("manuscript/story-main/{}", key["document_id"].as_str().unwrap());
    let request = json!({"action_type":"request_context_documents","document_ids":[path]});
    let mut scope = json!({"mode":"selected","source_keys":[key]});
    let (view, t) = preview("chat", &input, &scope);
    assert_eq!(view["catalog"], json!([]));
    let (wire, _) =
        capture(authorize("scene", "chat", input.clone(), Some(t)).unwrap(), None).await;
    assert!(!wire[0].contains("Harbor") && !wire[0].contains("SUPPORT_SECRET"));
    rejected_batch(&input, &scope, json!([request]), 1).await;
    scope["allow_followups"] = json!(true);
    let (view, _) = preview("chat", &input, &scope);
    assert_eq!(view["catalog"].as_array().unwrap().len(), 1);
    assert_eq!(view["catalog"][0]["title"], "Harbor");
    let unknown =
        json!({"action_type":"request_context_documents","document_ids":["world-entry:guessed"]});
    let stage = json!({"action_type":"stage_manuscript_text","replacement_text":"Not reviewed."});
    rejected_batch(&input, &scope, json!([request, unknown]), 1).await;
    rejected_batch(&input, &scope, json!([request, stage]), 1).await;
    let mut disguised = stage.clone();
    disguised["type"] = json!("request_context_documents");
    rejected_batch(&input, &scope, json!([disguised]), 1).await;
    rejected_batch(&input, &scope, json!([request, request]), 1).await;
    rejected_batch(&input, &scope, json!([request]), 2).await;
    scope["excluded_sources"] = json!([key]);
    rejected_batch(&input, &scope, json!([request]), 1).await;

    for (id, source) in
        [("chapter-1", "pinned"), (key["document_id"].as_str().unwrap(), "requested")]
    {
        let (_, t) = preview("rewrite", edit, &scope);
        let mut injected = edit.clone();
        injected["context_documents"] =
            json!([{"story_id":"story-main","document_id":id,"source":source}]);
        assert!(authorize("scene", "rewrite", injected, Some(t)).is_err());
    }
}

/// Two identically named owners require a verified link. An earlier unapproved
/// mention must not supply a hint, even when its body and title are otherwise allowed.
async fn approved_mentions(root: &Path, category: &str, edit: &Value) {
    use storytelling_ai_canvas_lib::services::context::inline_entity_links::bind_entity_link;
    let make =
        |name: &str, note: &str| {
            let entry = create_world_entry(serde_json::from_value(json!({
            "project_path":root,"category_id":category,"name":name,"status":"canon","summary":""
        })).unwrap()).unwrap().entry;
            fs::write(root.join(&entry.notes_path), note).unwrap();
            entry.id
        };
    make("Beforeland", "OUTSIDE_HINT");
    let twin = make("Twin", "INSIDE_HINT");
    make("Twin", "WRONG_HINT");
    let body = "🌊 Beforeland.\r\n\r\n***\r\n\r\n🌊 Quiet. Twin.";
    let saved = save_document(root, "story-main", "chapter-1", body).unwrap();
    let offset = |word: &str| body[..body.find(word).unwrap()].encode_utf16().count();
    let pos = offset("Twin");
    bind_entity_link(
        serde_json::from_value(json!({
            "expected_disk_version":saved.disk_version,
            "project_path":root,"story_id":"story-main","document_id":"chapter-1",
            "range_start":pos,"range_end":pos+4,"text":"Twin","entry_id":twin
        }))
        .unwrap(),
    )
    .unwrap();
    let mut input = edit.clone();
    input["loaded_document"]["content"] = json!(body);
    let start = offset("Quiet");
    input["selection"] = json!({"start":start,"end":start+5,"text":"Quiet"});
    let mut scope = json!({"mode":"project","selection_context":"selection"});
    let limited = preview("rewrite", &input, &scope).0;
    assert!(!limited["evidence"].to_string().contains("_HINT"));
    scope["selection_context"] = json!("scene");
    let (v, ticket) = preview("rewrite", &input, &scope);
    let evidence = v["evidence"].to_string();
    assert!(evidence.contains("INSIDE_HINT"), "{evidence}");
    assert!(!evidence.contains("OUTSIDE_HINT") && !evidence.contains("WRONG_HINT"));
    let (wire, _) =
        capture(authorize("scene", "rewrite", input, Some(ticket)).unwrap(), None).await;
    assert!(wire[0].contains("INSIDE_HINT"));
    assert!(!wire[0].contains("OUTSIDE_HINT") && !wire[0].contains("WRONG_HINT"));
}

/// Only the middle scene is permitted. A flashback appears after a future scene,
/// so positions in the returned passage cannot be local to the approved excerpt.
async fn ordered_excerpt(root: &Path, chapter: &str, pov: &str, chat: &Value, key: &Value) {
    let body =
        "🌊 PRIVATE_A.\r\n\r\n***\r\n\r\nA compass reveals MID_MARK.\r\n\r\n***\r\n\r\nPRIVATE_B.";
    save_document(root, "story-main", chapter, body).unwrap();
    let project = read_workspace(root).unwrap().project_id;
    let set_order = |index: usize, order: Option<i32>| {
        let req = json!({"project":project,"story":"story-main",
            "guards":[{"id":chapter,"version":Chapter::load(root,"story-main",chapter).unwrap().version()}],
            "action":{"kind":"plan","index":index,"plan":{"year":5,"time_order":order,"pov":pov}}});
        let v = review(root, &req, None).unwrap();
        review(root, &req, v["token"].as_str()).unwrap();
    };
    set_order(0, Some(20));
    set_order(1, Some(10));
    set_order(2, None);
    let policy = json!({"mode":"scene","cutoff":5,"cutoff_order":10,"viewpoint_id":pov});
    let mut scope = json!({"mode":"selected","source_keys":[key],"strict_scene":true,
        "allow_full_target":true,"temporal":policy});
    let (v, t) = preview("chat", chat, &scope);
    assert!(v["evidence"].to_string().contains("MID_MARK"), "{v}");
    let (wire, meta) =
        capture(authorize("scene", "chat", chat.clone(), Some(t)).unwrap(), None).await;
    assert!(wire[0].contains("MID_MARK"));
    assert!(!wire[0].contains("PRIVATE_A") && !wire[0].contains("PRIVATE_B"));
    let validate = || {
        validate_story_evidence(
            serde_json::from_value(json!({"project_path":root,
        "anchors":[meta["evidence"][0]["anchor"]],"dependencies":meta["evidence_dependencies"]}))
            .unwrap(),
        )
        .unwrap()
    };
    assert!(validate().dependencies_current);
    assert_eq!(validate().results[0].status, "current");
    let search = |q: &str| {
        search_story_memory(serde_json::from_value(json!({
        "project_path":root,"query":q,"allowed_sources":[key],"strict_scene":true,"temporal":policy
    })).unwrap()).unwrap()
    };
    let hits = search("MID_MARK");
    assert_eq!(hits.total, 1);
    let hit = &hits.results[0];
    assert_eq!(hit.anchor.start, body[..body.find("MID_MARK").unwrap()].encode_utf16().count());
    assert!(!serde_json::to_string(hit).unwrap().contains("PRIVATE_"));
    assert_eq!(search("PRIVATE_").total, 0);
    let (_, stale) = preview("chat", chat, &scope);
    scope["pinned_sources"] = json!([key]);
    assert_ne!(preview("chat", chat, &scope).0["blockers"], json!([]));
    set_order(1, Some(11));
    assert_eq!(search("MID_MARK").total, 0);
    assert!(!validate().dependencies_current);
    assert!(authorize("scene", "chat", chat.clone(), Some(stale)).is_err());
}
