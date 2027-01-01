//! Compare local approval to the real transport boundary with a synthetic, offline provider.
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use storytelling_ai_canvas_lib::services::{
    ai_harness::{
        budget::estimate_messages,
        continue_writing::continue_from_cursor,
        disclosure::{self, Execution, PrepareRequest},
        execution::{AttemptProvider, AttemptRequest, ProviderEvent},
        model_client::with_provider,
        model_connection_profiles::save_model_profile,
        selection_edit::run_selection_edit,
    },
    continuity::continuity_audit::run_continuity_audit,
    document_store::create_chapters::create_chapter,
    project_store::project_lifecycle::{create_project, read_workspace, save_document},
};

/// Stop at the first call so repairs and later sections cannot accidentally satisfy the test.
#[derive(Default)]
struct First(Option<(usize, u64, bool)>);

impl AttemptProvider for First {
    fn observe_request(&mut self, body: &Value) {
        assert!(self.0.is_none(), "unexpected second call");
        let messages: Vec<_> = serde_json::from_value(body["messages"].clone()).unwrap();
        self.0 = Some((
            estimate_messages(&messages).unwrap(),
            body["max_tokens"].as_u64().unwrap(),
            messages.iter().any(|m| m.content.contains("REQUIRED_EVIDENCE")),
        ));
    }

    fn provide(&mut self, _: &AttemptRequest) -> Result<Vec<ProviderEvent>, String> {
        Err("cancelled".into())
    }
}

/// Use the desktop approval API without creating a transport or persisting a prompt.
fn review(workflow: &str, input: &Value, scope: &Value) -> Value {
    disclosure::prepare(
        "review",
        PrepareRequest {
            operation_id: uuid::Uuid::new_v4().to_string(),
            session_id: "reviewed".into(),
            workflow: workflow.into(),
            profile_id: None,
            scope: serde_json::from_value(scope.clone()).unwrap(),
            input: input.clone(),
        },
    )
    .unwrap()
}

/// Select the route after preview, just as an author can in the approval dialog.
async fn compare(workflow: &str, input: &Value, view: &Value, route: &str) {
    assert_eq!(view["blockers"], json!([]));
    let budget = if route == "direct" && view["direct_budget"].is_object() {
        &view["direct_budget"]
    } else {
        &view["budget"]
    };
    let mut token: Execution = serde_json::from_value(view["execution"].clone()).unwrap();
    token.route = route.into();
    let (bound, projected) =
        disclosure::authorize("review", workflow, input.clone(), Some(token)).unwrap();
    let observer = Arc::new(Mutex::new(First::default()));
    disclosure::within(bound, async {
        with_provider(disclosure::pinned_profile().unwrap(), observer.clone(), async {
            match workflow {
                "continuity" => {
                    let _ = run_continuity_audit(serde_json::from_value(projected).unwrap()).await;
                }
                "continue" => {
                    let _ = continue_from_cursor(serde_json::from_value(projected).unwrap()).await;
                }
                _ => {
                    let _ =
                        run_selection_edit(serde_json::from_value(projected).unwrap(), workflow)
                            .await;
                }
            }
        })
        .await
    })
    .await;
    let (input_cost, output, pin) = observer.lock().unwrap().0.expect("no first call");
    assert_eq!(budget["input_tokens"], input_cost, "{workflow}/{route}");
    assert_eq!(budget["output_tokens"], output, "{workflow}/{route}");
    assert!(pin, "a mandatory source disappeared from {workflow}/{route}");
    assert_eq!(budget["omitted_evidence"], json!([]));
    assert!(budget["instruction_tokens"].as_u64().unwrap() > 0);
    assert!(!budget.to_string().contains("REQUIRED_EVIDENCE"));
}

/// Fill every available byte with mandatory instructions (or manuscript prose), then add
/// exactly one more. This catches failure to reserve the minimum response or its margin.
async fn boundary(workflow: &str, mut input: Value, scope: &Value) {
    let pointer =
        if workflow == "continuity" { "/loaded_document/content" } else { "/instruction" };
    input["instruction"] = json!("x");
    *input.pointer_mut(pointer).unwrap() = json!("x");
    let initial = review(workflow, &input, scope);
    let plan = &initial["budget"];
    let room = initial["context_limit"].as_u64().unwrap()
        - plan["input_tokens"].as_u64().unwrap()
        - plan["minimum_output"].as_u64().unwrap()
        - plan["margin"].as_u64().unwrap();
    *input.pointer_mut(pointer).unwrap() = json!("x".repeat(room as usize + 1));
    let exact = review(workflow, &input, scope);
    assert_eq!(exact["budget"]["output_tokens"], plan["minimum_output"]);
    compare(workflow, &input, &exact, "direct").await;
    *input.pointer_mut(pointer).unwrap() = json!("x".repeat(room as usize + 2));
    let denied = review(workflow, &input, scope);
    assert_eq!(denied["budget"]["shortfall"], 1);
    assert_eq!(denied["budget"]["output_tokens"], 0);
    assert!(!denied["blockers"].as_array().unwrap().is_empty());
    let token: Execution = serde_json::from_value(denied["execution"].clone()).unwrap();
    assert!(disclosure::authorize("review", workflow, input, Some(token)).is_err());
}

/// An isolated integration target owns this process's temporary desktop preferences.
#[tokio::test]
async fn all_non_chat_first_calls_match_rendered_cost_and_reject_impossible_pins() {
    let dir = tempfile::tempdir().unwrap();
    std::env::set_var("STORYWRITER_APP_DATA_DIR", dir.path());
    let project = create_project(dir.path(), "First request").unwrap();
    let root = project.path;
    let project_id = read_workspace(&root).unwrap().project_id;
    let other = create_chapter(serde_json::from_value(json!({
        "project_path":root,"story_id":"story-main","title":"Evidence","kind":"chapter","status":"draft"
    })).unwrap()).unwrap().document.id;
    save_document(&root, "story-main", &other, "REQUIRED_EVIDENCE").unwrap();
    let source = json!({"kind":"manuscript","project_id":project_id,"story_id":"story-main","document_id":other});
    let scope = json!({"mode":"selected","source_keys":[source],"pinned_sources":[source],"selection_context":"selection"});
    save_model_profile(serde_json::from_value(json!({"profile":{
        "name":"Render test","model_service_address":"https://offline.invalid/v1","model_name":"Offline",
        "context_limit":16384,"request_mode":"chat","decomposition_enabled":true},"make_active":true})).unwrap()).unwrap();
    let mut audit = json!({"project_path":root,"story_id":"story-main","document_id":"chapter-1",
        "loaded_document":{"story_id":"story-main","document_id":"chapter-1","title":"Crossing",
        "content":"# First\n\nThe ferry left.\n\n# Second\n\nThe sky cleared.","word_count":8,"scene_count":2}});
    for route in ["direct", "automatic"] {
        let view = review("continuity", &audit, &scope);
        compare("continuity", &audit, &view, route).await;
        assert_eq!(view["budget"]["section_count"], 2);
        assert_eq!(view["direct_budget"]["phase"], "continuity");
    }
    for workflow in ["continue", "rewrite", "expand", "condense"] {
        let mut input = audit.clone();
        input["loaded_document"]["content"] = json!("Ferry sailed.");
        input["workflow"] = json!(workflow);
        input["selection"] = if workflow == "continue" {
            input["max_words"] = json!(80);
            json!({"start":5,"end":5,"text":""})
        } else {
            json!({"start":0,"end":5,"text":"Ferry"})
        };
        let view = review(workflow, &input, &scope);
        compare(workflow, &input, &view, "direct").await;
        boundary(workflow, input, &scope).await;
    }
    // The whole target no longer fits, but a bounded first section still does.
    audit["loaded_document"]["content"] = json!("First. ".repeat(3000));
    let split = review("continuity", &audit, &scope);
    assert_eq!(split["routes"], json!(["automatic"]));
    compare("continuity", &audit, &split, "automatic").await;

    // The pin fits on its own. Once system text and fixed wrappers are added,
    // neither a smaller target nor discarding optional evidence can save this call.
    audit["loaded_document"]["content"] = json!("A");
    save_document(&root, "story-main", &other, &"P".repeat(14900)).unwrap();
    let blocked = review("continuity", &audit, &scope);
    assert!(blocked["budget"]["shortfall"].as_u64().unwrap() > 0);
    assert!(!blocked["blockers"].as_array().unwrap().is_empty());
    let token: Execution = serde_json::from_value(blocked["execution"].clone()).unwrap();
    assert!(disclosure::authorize("review", "continuity", audit.clone(), Some(token)).is_err());

    // A direct-only profile must not widen an oversize request into an unapproved split.
    save_document(&root, "story-main", &other, "REQUIRED_EVIDENCE").unwrap();
    save_model_profile(serde_json::from_value(json!({"profile":{
        "name":"Direct","model_service_address":"https://offline.invalid/v1","model_name":"Offline",
        "context_limit":16384,"request_mode":"chat","decomposition_enabled":false},"make_active":true})).unwrap()).unwrap();
    boundary("continuity", audit, &scope).await;
}
