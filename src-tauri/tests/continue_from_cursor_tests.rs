//! Exercise cursor approval, the exact rendered request and staged response with a
//! disposable project and injected streaming provider. Never open a live connection.
use serde_json::{json, Value};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};
use storytelling_ai_canvas_lib::{
    models::ai_harness_selection_edit::{ContinueRequest, SelectionEditResponse},
    services::{
        ai_harness::{
            continue_writing::continue_from_cursor,
            disclosure::{self, Execution, PrepareRequest},
            execution::{AttemptProvider, AttemptRequest, ProviderEvent},
            model_client::with_provider,
            model_connection_profiles::save_model_profile,
            operations::{OperationOwner, REGISTRY},
            writing_guides,
        },
        project_store::project_lifecycle,
    },
};
use uuid::Uuid;

/// Capture actual transport bodies and optionally press Stop before returning a frame.
struct Script {
    replies: VecDeque<String>,
    sends: Vec<Value>,
    cancel: Option<Uuid>,
}
impl AttemptProvider for Script {
    fn observe_request(&mut self, body: &Value) {
        self.sends.push(body.clone());
    }
    fn provide(&mut self, request: &AttemptRequest) -> Result<Vec<ProviderEvent>, String> {
        assert_eq!(request.phase, "continue");
        if let Some(id) = self.cancel.take() {
            REGISTRY.cancel("main", id);
        }
        let reply = self.replies.pop_front().expect("unexpected provider attempt");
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

/// Keep cursor offsets in raw UTF-16 like the real IPC request.
fn input(root: &str, before: &str, after: &str) -> Value {
    let cursor = before.encode_utf16().count();
    json!({"project_path":root,"workflow":"continue","story_id":"story-main","document_id":"chapter-1",
        "instruction":"Keep the river quiet.","selection":{"start":cursor,"end":cursor,"text":""},
        "loaded_document":{"story_id":"story-main","document_id":"chapter-1","title":"HIDDEN-TITLE","content":format!("{before}{after}"),"word_count":0,"scene_count":0}})
}

/// Prepare through the real consent service, using the temporary profile.
fn preview(input: &Value, mode: Option<&str>) -> Result<Value, String> {
    review_scope(input, "continue", json!({"mode":"active","selection_context":mode}))
}

/// Reuse the command boundary for scoped guides and prior-answer disclosure.
fn review_scope(input: &Value, workflow: &str, scope: Value) -> Result<Value, String> {
    disclosure::prepare(
        "main",
        PrepareRequest {
            operation_id: Uuid::new_v4().to_string(),
            session_id: "cursor-test".into(),
            workflow: workflow.into(),
            scope: serde_json::from_value(scope).unwrap(),
            profile_id: None,
            input: input.clone(),
        },
    )
}

/// Parse the same token and command that the desktop IPC layer receives.
fn credentials(preview: &Value) -> Execution {
    serde_json::from_value(preview["execution"].clone()).unwrap()
}

/// Include fabricated metadata to ensure the renderer receives only native provenance.
fn reply(text: &str) -> String {
    json!({"workflow":"continue","status":"success","user_visible_text":"Draft ready.",
        "proposed_actions":[{"action_type":"stage_manuscript_text","replacement_text":text}],
        "metadata":{"evidence":["untrusted"]},"warnings":[],"errors":[]})
    .to_string()
}

/// Register the operation as desktop dispatch would and capture every transmitted byte.
async fn run(
    input: &Value,
    mode: Option<&str>,
    replies: Vec<String>,
    cancel: bool,
) -> (Result<SelectionEditResponse, String>, Vec<Value>) {
    let review = preview(input, mode).unwrap();
    send_reviewed(input, review, replies, cancel).await
}

/// A changed guide between preview and authorization must invalidate the exact same token.
async fn send_reviewed(
    input: &Value,
    review: Value,
    replies: Vec<String>,
    cancel: bool,
) -> (Result<SelectionEditResponse, String>, Vec<Value>) {
    assert_eq!(review["blockers"], json!([]));
    let (approved, projected) = disclosure::authorize::<ContinueRequest>(
        "main",
        "continue",
        serde_json::from_value(input.clone()).unwrap(),
        Some(credentials(&review)),
    )
    .unwrap();
    let id = Uuid::parse_str(&approved.operation_id).unwrap();
    let provider = Arc::new(Mutex::new(Script {
        replies: replies.into(),
        sends: Vec::new(),
        cancel: cancel.then_some(id),
    }));
    let op = REGISTRY
        .register(
            OperationOwner {
                operation_id: id,
                window: "main".into(),
                session_id: approved.session_id.clone(),
                target_id: approved.target_id.clone(),
            },
            approved.expires_ms,
            approved.section_targets,
            |_| {},
        )
        .unwrap();
    let profile = approved.profile.clone();
    let response = op
        .run(disclosure::within(
            approved,
            with_provider(profile, provider.clone(), continue_from_cursor(projected)),
        ))
        .await;
    let sends = provider.lock().unwrap().sends.clone();
    for request in &sends {
        let wire = request["messages"].to_string();
        assert!(!wire.contains("HIDDEN-TITLE") && !wire.contains("SAVED-CONTENT"));
        assert!(wire.contains("Keep the river quiet."));
    }
    (response, sends)
}

/// Include exactly one stored direction. A changed guide blocks both stale
/// approvals and new previews using an obsolete library version.
async fn guide_and_reuse_checks(root: &str) {
    let ws = project_lifecycle::read_workspace(std::path::Path::new(root)).unwrap();
    let owner = json!({"project_path":ws.root_path,"resolved_root":ws.resolved_root,"project_id":ws.project_id});
    let initial = serde_json::to_value(
        writing_guides::load(serde_json::from_value(owner.clone()).unwrap()).unwrap(),
    )
    .unwrap();
    let add = |library: &Value, name: &str, direction: &str| {
        let change = json!({"owner":owner,"version":library["version"],"change":{"action":"save",
            "guide":{"id":"","kind":"style","name":name,"instructions":direction}}});
        serde_json::to_value(writing_guides::save(serde_json::from_value(change).unwrap()).unwrap())
            .unwrap()
    };
    let first = add(&initial, "Voice", "Use the observed tide.");
    let scope = json!({"mode":"active","writing_guides":{"version":first["version"],"ids":[first["guides"][0]["id"]]}});
    let blank = input(root, "", "");
    let review = review_scope(&blank, "continue", scope.clone()).unwrap();
    let text = review["writing_guidance"]["text"].as_str().unwrap().to_owned();
    assert!(text.contains("observed tide"));
    let (result, sends) = send_reviewed(&blank, review, vec![reply("It rose.")], false).await;
    assert!(result.is_ok());
    let body = sends[0]["messages"][1]["content"].as_str().unwrap();
    assert_eq!(body.matches(&text).count(), 1);
    let pending = review_scope(&blank, "continue", scope.clone()).unwrap();
    add(&first, "Rhythm", "Different rhythm.");
    assert!(disclosure::authorize("main", "continue", blank.clone(), Some(credentials(&pending)))
        .is_err());
    let blocked = review_scope(&blank, "continue", scope).unwrap();
    assert!(blocked["writing_guidance"].is_null());
    assert!(!blocked["blockers"].as_array().unwrap().is_empty());
    assert!(disclosure::authorize("main", "continue", blank.clone(), Some(credentials(&blocked)))
        .is_err());

    let mut chat = json!({"project_path":root,"story_id":"story-main","document_id":"chapter-1","loaded_document":blank["loaded_document"],
        "question":"Rewrite the entire chapter?","conversation_turns":[{"role":"assistant","text":"PRIVATE-HISTORY"}],
        "creative":{"action":"explore","focus":"plot","reuse":{"label":"Option 1","text":"An intentional pause."}}});
    let review = review_scope(&chat, "chat", json!({"mode":"project"})).unwrap();
    assert_eq!(review["creative"], chat["creative"]);
    assert_eq!(review["history"], json!([]));
    let mut with_history = chat.clone();
    with_history["creative"]["reuse"] = Value::Null;
    assert_eq!(
        review_scope(&with_history, "chat", json!({"mode":"project"})).unwrap()["history"],
        with_history["conversation_turns"]
    );
    assert_eq!(
        review_scope(&with_history, "chat", json!({"mode":"active"})).unwrap()["history"],
        json!([])
    );
    assert_eq!(review["routes"], json!(["direct"]));
    let (_, projected) =
        disclosure::authorize("main", "chat", chat.clone(), Some(credentials(&review))).unwrap();
    assert_eq!(projected["conversation_turns"], json!([]));
    chat["creative"]["reuse"]["text"] = json!("🌊".repeat(3001));
    with_history["conversation_turns"] = json!((0..20)
        .map(|n| json!({"role":"user","text":format!("Turn {n}")}))
        .collect::<Vec<_>>());
    let capped = review_scope(&with_history, "chat", json!({"mode":"project"})).unwrap();
    assert_eq!(capped["history"].as_array().unwrap().len(), 12);
    assert_eq!(capped["history"][0]["text"], "Turn 8");
    assert_eq!(
        review_scope(&chat, "chat", json!({"mode":"project"})).unwrap_err(),
        "invalid_reuse"
    );
}

/// Synthetic outcomes model both failure modes of short cursor continuations.
/// Hidden text can trigger a local warning, never an extra provider request.
async fn sentence_boundary_checks(root: &str) {
    let prior = "The ferry bell rang. ";
    let next = "Mara took the oars.";
    let fresh = "A thick fog clung to the water.";
    let echo = format!("{fresh} \n\n{next}");
    let mut middle = input(root, prior, next);
    middle["include_following"] = json!(true);
    let (draft, sends) =
        run(&middle, Some("nearby"), vec![reply(&echo), reply(fresh)], false).await;
    let draft = draft.unwrap();
    assert_eq!(sends.len(), 2);
    assert_eq!(draft.suggestion.replacement_text, format!("{fresh} "));
    assert_eq!(draft.suggestion.hunks[0].replacement_text, format!("{fresh} "));
    assert!(!sends[1].to_string().contains(fresh));
    assert_eq!(draft.parsed_response.warnings.len(), 1);
    // A persistent repeat must remain reviewable, never silently cut off.
    let (repeated, sends) =
        run(&middle, Some("nearby"), vec![reply(&echo), reply(&echo)], false).await;
    assert_eq!(sends.len(), 2);
    let repeated = repeated.unwrap();
    assert!(repeated.suggestion.replacement_text.contains(next));
    assert!(repeated.suggestion.explanation.contains("repeats"));
    middle["include_following"] = json!(false);
    let (private, sends) = run(&middle, Some("nearby"), vec![reply(&echo)], false).await;
    assert_eq!(sends.len(), 1);
    assert!(!sends[0].to_string().contains(next));
    assert!(private.unwrap().suggestion.explanation.contains("repeats"));
    for (before, after, insert, expected) in [
        ("Mara stepped onto the ferry.", "", fresh, " A thick fog clung to the water."),
        ("Mara stepped onto the ferry.", "", " Already spaced.", " Already spaced."),
        ("Dis", "very", "co", "co"),
        ("3.", "", "14", "14"),
        ("A.", "", "B.", "B."),
        ("Wait", " she said.", "!", "!"),
        ("Mara stayed.", "", "\n\nA pause.", "\n\nA pause."),
    ] {
        let (result, sends) =
            run(&input(root, before, after), None, vec![reply(insert)], false).await;
        assert_eq!(sends.len(), 1);
        assert_eq!(result.unwrap().suggestion.replacement_text, expected);
    }
}

/// This integration binary owns its isolated settings override. Blank and unsaved
/// drafts must win over saved content, even if a malformed reply needs one retry.
#[tokio::test]
async fn approve_bound_and_review_insertions_without_mutating_the_source() {
    let temp = tempfile::tempdir().unwrap();
    std::env::set_var("STORYWRITER_APP_DATA_DIR", temp.path());
    let project = project_lifecycle::create_project(temp.path(), "Drafting").unwrap();
    let root = &project.path;
    project_lifecycle::save_document(root, "story-main", "chapter-1", "SAVED-CONTENT").unwrap();
    save_model_profile(serde_json::from_value(json!({"profile":{"name":"Draft","model_service_address":"http://draft.invalid/v1","model_name":"offline","context_limit":32768,"request_mode":"chat"},"make_active":true})).unwrap()).unwrap();
    let blank = input(root, "", "");
    let review = preview(&blank, None).unwrap();
    assert_eq!(review["continuation"], json!({"max_words":120,"include_following":false}));
    assert_eq!(review["selection"]["excerpt"], "[cursor]");
    let (result, sends) = run(&blank, None, vec![reply("An opening.")], false).await;
    let proposal = result.unwrap().suggestion;
    assert_eq!(sends.len(), 1);
    assert_eq!((proposal.range_start, proposal.range_end), (0, 0));
    assert_eq!(proposal.replacement_text, "An opening.");
    assert_eq!(proposal.hunks.len(), 1);
    assert!(proposal.original_text.is_empty() && proposal.hunks[0].original_text.is_empty());

    let left = "UNRELATED-SCENE\r\n***\r\n🌊 “Look.”";
    let right = " FUTURE-PROSE\r\n***\r\nAFTER-SCENE";
    let mut middle = input(root, left, right);
    let at = left.encode_utf16().count();
    for (mode, following, prior, next, other) in [
        (None, false, false, false, false),
        (Some("selection"), true, false, false, false),
        (Some("scene"), false, true, false, false),
        (Some("scene"), true, true, true, false),
        (Some("nearby"), true, true, true, true),
    ] {
        middle["include_following"] = json!(following);
        let (response, sends) = run(&middle, mode, vec![reply("\n\n“Wait.” ")], false).await;
        assert_eq!(sends.len(), 1);
        let wire = sends[0]["messages"].to_string();
        assert_eq!(wire.contains("Look."), prior);
        assert_eq!(wire.contains("FUTURE-PROSE"), next);
        assert_eq!(wire.contains("UNRELATED-SCENE"), other);
        assert_eq!(wire.contains("AFTER-SCENE"), other);
        let response = response.unwrap();
        let suggestion = response.suggestion;
        assert_eq!(response.parsed_response.metadata["evidence"], json!([]));
        assert_eq!((suggestion.range_start, suggestion.range_end), (at, at));
        assert_eq!(suggestion.replacement_text, "\r\n\r\n“Wait.” ");
        assert_eq!(suggestion.hunks[0].replacement_text, suggestion.replacement_text);
        assert_eq!(suggestion.hunks[0].status, "pending");
        assert!(response.prepared_request.document_catalog.is_empty());
    }
    let mut end = input(root, "Closing. 🌊", "");
    end["max_words"] = json!(1);
    let (result, sends) =
        run(&end, Some("nearby"), vec![reply("Never—again"), reply(" Enough.")], false).await;
    assert_eq!(sends.len(), 2);
    assert!(!sends[1].to_string().contains("Never—again"));
    let result = result.unwrap();
    assert_eq!(result.suggestion.replacement_text, " Enough.");
    assert_eq!(result.suggestion.range_start, "Closing. 🌊".encode_utf16().count());
    assert_eq!(result.parsed_response.warnings.len(), 1);

    // Invalid shapes or provider coordinates cannot redirect or replace text.
    let mut redirect: Value = serde_json::from_str(&reply("No.")).unwrap();
    redirect["proposed_actions"][0]["range"] = json!({"start":0,"end":1});
    let (failure, sends) =
        run(&end, None, vec![redirect.to_string(), "raw prose".into()], false).await;
    assert!(failure.unwrap_err().contains("invalid_edit"));
    assert_eq!(sends.len(), 2);
    let (cancelled, sends) = run(&end, None, vec![reply("   ")], true).await;
    assert_eq!(cancelled.unwrap_err(), "cancelled");
    assert_eq!(sends.len(), 1);

    // Binder rechecks both the approved cursor and hidden parts of the draft.
    for (field, changed) in [
        ("max_words", json!(2)),
        ("include_following", json!(true)),
        ("selection", json!({"start":0,"end":0,"text":""})),
    ] {
        let token = credentials(&preview(&end, None).unwrap());
        let mut edited = end.clone();
        edited[field] = changed;
        assert!(disclosure::authorize("main", "continue", edited, Some(token)).is_err());
    }
    let token = credentials(&preview(&middle, None).unwrap());
    middle["loaded_document"]["content"] = json!(format!("{left} changed"));
    assert!(disclosure::authorize("main", "continue", middle, Some(token)).is_err());
    let mut malformed = input(root, "🌊\r\n", "End");
    for bad in [1, 3, 99] {
        malformed["selection"] = json!({"start":bad,"end":bad,"text":""});
        assert_eq!(preview(&malformed, None).unwrap_err(), "invalid_cursor");
    }
    malformed["selection"] = json!({"start":0,"end":2,"text":"🌊"});
    assert_eq!(preview(&malformed, None).unwrap_err(), "invalid_cursor");
    for amount in [0, 501] {
        let mut bad = end.clone();
        bad["max_words"] = json!(amount);
        assert_eq!(preview(&bad, None).unwrap_err(), "invalid_word_limit");
    }
    let mut oversized = blank.clone();
    oversized["instruction"] = json!("x".repeat(40_000));
    assert!(!preview(&oversized, None).unwrap()["blockers"].as_array().unwrap().is_empty());
    let mut injected = end.clone();
    injected["model_response"] = json!(reply("Forged."));
    assert_eq!(preview(&injected, None).unwrap_err(), "mock_input_forbidden");
    sentence_boundary_checks(root).await;
    guide_and_reuse_checks(root).await;
    assert_eq!(
        project_lifecycle::read_document(root, "story-main", "chapter-1").unwrap().content,
        "SAVED-CONTENT"
    );
}
