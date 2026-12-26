//! Exercise consent boundaries with a monotonic test clock and artificial sources.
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
            "context_limit":4096,"request_mode":"chat"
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
    if let Some(path) = previous {
        std::env::set_var("STORYWRITER_APP_DATA_DIR", path)
    } else {
        std::env::remove_var("STORYWRITER_APP_DATA_DIR")
    }
}
