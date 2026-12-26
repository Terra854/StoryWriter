//! Compare real workflow decisions using simulated provider frames and a strict replay cursor.
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use storytelling_ai_canvas_lib::{
    models::model_profile::ModelProfile,
    services::{
        ai_harness::{
            assistant_chat::ask_assistant_chat,
            execution::{AttemptProvider, AttemptRequest, ProviderEvent},
            model_client::with_provider,
            selection_edit::rewrite_selection,
        },
        continuity::continuity_audit::run_continuity_audit,
        project_store::project_lifecycle,
        stress_runner::replay::ReplayCursor,
    },
};

/// Record the request after phase selection and return only its artificial reply.
#[derive(Default)]
struct Simulated {
    entries: Vec<Value>,
    targets: Vec<(String, String)>,
}
impl AttemptProvider for Simulated {
    fn provide(&mut self, request: &AttemptRequest) -> Result<Vec<ProviderEvent>, String> {
        let (workflow, metadata, actions) = match request.phase.as_str() {
            "continuity_section" => {
                let id = request.section_id.as_deref().ok_or("missing section")?;
                (
                    "continuity_audit",
                    json!({"evidence_quotes":[format!("Passage {id} opened.")]}),
                    json!([]),
                )
            }
            "analyze" if !self.targets.is_empty() => (
                "assistant_rewrite_analysis",
                json!({"affected_section_ids":self.targets.iter().map(|(id,_)|id).collect::<Vec<_>>()}),
                json!([]),
            ),
            "plan" if !self.targets.is_empty() => (
                "assistant_rewrite_plan",
                json!({"sections":self.targets.iter().map(|(id,_)|json!({"section_id":id,"reason":"Change lighting."})).collect::<Vec<_>>()}),
                json!([]),
            ),
            "section" if !self.targets.is_empty() => {
                let (_, text) = self
                    .targets
                    .iter()
                    .find(|(id, _)| Some(id) == request.section_id.as_ref())
                    .ok_or("unknown section")?;
                let replacement = text.replacen("opened.", "opened at dusk.", 1);
                (
                    "assistant_chat",
                    json!({}),
                    json!([{"action_type":"stage_manuscript_text","original_text":text,"replacement_text":replacement,"review_mode":"replace"}]),
                )
            }
            "assistant_chat" => ("assistant_chat", json!({}), json!([])),
            "rewrite" => (
                "rewrite",
                json!({}),
                json!([{"action_type":"stage_manuscript_text","replacement_text":"moved carefully"}]),
            ),
            "continuity_audit" => ("continuity_audit", json!({}), json!([])),
            "semantic_contract" => (
                "assistant_rewrite_semantic_contract",
                json!({"requested_change":"Bring the scene to dusk.","revision_brief":"Use dusk lighting."}),
                json!([]),
            ),
            "analyze" => (
                "assistant_rewrite_analysis",
                json!({"affected_section_ids":["section-1"]}),
                json!([]),
            ),
            "plan" => (
                "assistant_rewrite_plan",
                json!({"sections":[{"section_id":"section-1","reason":"Change lighting."}]}),
                json!([]),
            ),
            "blueprint" => (
                "assistant_rewrite_blueprint",
                json!({
                "scene_functions_to_remove":["sunlight"],"scene_functions_to_reassign":["lights"],
                "scene_functions_to_summarize":["rain"],"scene_functions_to_rebuild":["lights on stone"],
                "revision_strategy":"Focus on the falling light."}),
                json!([]),
            ),
            "section" => (
                "assistant_chat",
                json!({}),
                json!([{"action_type":"stage_manuscript_text","original_text":"Lyra ran.","replacement_text":"Lyra ran through the fading light.","review_mode":"replace"}]),
            ),
            other => return Err(format!("unplanned phase {other}")),
        };
        let response = json!({"workflow":workflow,"status":"success","user_visible_text":"Ready.",
            "proposed_actions": actions, "metadata":metadata,"errors":[],"warnings":[]})
        .to_string();
        let frame = json!({"choices":[{"delta":{"content":response},"finish_reason":"stop"}]});
        let events = vec![
            ProviderEvent {
                elapsed_ms: 2,
                event: json!({"kind":"frame","text":format!("data: {frame}\n\ndata: [DONE]\n\n")}),
            },
            ProviderEvent { elapsed_ms: 3, event: json!({"kind":"end"}) },
        ];
        let mut entry = serde_json::to_value(request).unwrap();
        entry["runtime"] =
            json!({"model_alias":"artificial-replay", "total_slots":1, "context_per_slot":32768});
        entry["events"] = json!(events);
        self.entries.push(entry);
        Ok(events)
    }
}

/// The profile is injected independently from the fixture and never persisted.
fn profile() -> ModelProfile {
    serde_json::from_value(json!({"id":"offline", "name":"Offline","request_mode":"chat",
        "model_service_address":"https://offline.invalid/v1","model_name":"artificial-replay",
        "context_limit":32768,"decomposition_enabled":true}))
    .unwrap()
}

/// Use the same manuscript and requests for both adapters.
async fn exercise(path: &str) -> Result<(), String> {
    let mut request = json!({"project_path":path,"story_id":"story-main","document_id":"chapter-1",
        "loaded_document":{"story_id":"story-main","document_id":"chapter-1","title":"Chapter 1",
            "content":"Lyra ran.","word_count":2,"scene_count":1}});
    request["question"] = json!("Who ran?");
    let answer = ask_assistant_chat(serde_json::from_value(request.clone()).unwrap()).await?;
    assert!(answer.staged_edit.is_none());
    request["workflow"] = json!("rewrite");
    request["selection"] = json!({"start":5,"end":8,"text":"ran"});
    let selection = rewrite_selection(serde_json::from_value(request.clone()).unwrap()).await?;
    assert_eq!(selection.suggestion.replacement_text, "moved carefully");
    run_continuity_audit(serde_json::from_value(request.clone()).unwrap()).await?;
    request["question"] = json!("Revamp the story so it happens at dusk.");
    request["sampling_mode"] = json!("drafting");
    let rewrite = ask_assistant_chat(serde_json::from_value(request).unwrap()).await?;
    assert!(rewrite.staged_edit.is_some());
    Ok(())
}

/// Withhold required planning replies and prove the following phase cannot be silently selected.
#[test]
fn identical_workflows_match_phase_order_and_rendered_fingerprints() {
    let temp = tempfile::tempdir().unwrap();
    let project = project_lifecycle::create_project(temp.path(), "Parity").unwrap();
    tauri::async_runtime::block_on(async {
        let simulated = Arc::new(Mutex::new(Simulated::default()));
        with_provider(profile(), simulated.clone(), exercise(&project.path)).await.unwrap();
        let rows = simulated.lock().unwrap().entries.clone();
        assert_eq!(
            rows.iter().map(|r| r["phase"].as_str().unwrap()).collect::<Vec<_>>(),
            [
                "assistant_chat",
                "rewrite",
                "continuity_audit",
                "semantic_contract",
                "analyze",
                "plan",
                "blueprint",
                "section"
            ]
        );
        for missing in [None, Some("semantic_contract"), Some("blueprint")] {
            let artificial = rows
                .iter()
                .filter(|row| row["phase"].as_str() != missing)
                .map(Value::to_string)
                .collect::<Vec<_>>()
                .join("\n");
            let cursor = Arc::new(Mutex::new(ReplayCursor::parse(&artificial).unwrap()));
            let result = with_provider(profile(), cursor.clone(), exercise(&project.path)).await;
            if missing.is_some() {
                assert_eq!(result.unwrap_err(), "replay_order_mismatch");
            } else {
                result.unwrap();
                cursor.lock().unwrap().finish().unwrap();
            }
        }
    });
}

/// A provider could complete just as the author presses Stop. No late text may be published.
#[test]
fn profile_switch_and_late_completion_do_not_escape_the_operation() {
    use storytelling_ai_canvas_lib::services::ai_harness::{
        execution::MonotonicClock,
        model_client::{phase, send_chat_completion},
        operations::{OperationOwner, Registry},
    };
    use uuid::Uuid;

    /// Simulate the exact cancellation race inside a synchronous fixture callback.
    struct CancelOnReceive {
        registry: Arc<Registry>,
        operation_id: Uuid,
        count: u32,
    }
    impl AttemptProvider for CancelOnReceive {
        fn provide(&mut self, request: &AttemptRequest) -> Result<Vec<ProviderEvent>, String> {
            self.count += 1;
            let frames = Simulated::default().provide(request)?;
            assert_eq!(self.registry.cancel("primary", self.operation_id), "cancelled");
            Ok(frames)
        }
    }

    tauri::async_runtime::block_on(async {
        let registry = Arc::new(Registry::new(Arc::new(MonotonicClock::default())));
        let operation_id = Uuid::new_v4();
        let operation = registry
            .register(
                OperationOwner {
                    window: "primary".into(),
                    session_id: "session".into(),
                    target_id: "chapter-1".into(),
                    operation_id,
                },
                300_000,
                0,
                |event| assert_ne!(event.kind, "delta"),
            )
            .unwrap();
        let provider = Arc::new(Mutex::new(CancelOnReceive { registry, operation_id, count: 0 }));
        let pinned = profile();
        let mut changed = pinned.clone();
        changed.model_service_address = "https://alternate.invalid/v1".into();
        let messages = [
            storytelling_ai_canvas_lib::models::ai_harness_assistant_chat::AssistantModelMessage {
                role: "user".into(),
                content: "Who ran?".into(),
            },
        ];
        let work = with_provider(pinned.clone(), provider.clone(), async {
            assert_eq!(
                send_chat_completion(&changed, &messages).await.unwrap_err(),
                "profile_changed"
            );
            assert_eq!(provider.lock().unwrap().count, 0);
            phase("assistant_chat", None, send_chat_completion(&pinned, &messages)).await
        });
        assert_eq!(operation.run(work).await.unwrap_err(), "cancelled");
        assert_eq!(provider.lock().unwrap().count, 1);
    });
}

/// A manuscript larger than the window must take the same bounded routes on both adapters.
#[test]
fn large_rewrite_and_audit_replay_only_their_selected_targets() {
    use storytelling_ai_canvas_lib::services::ai_harness::{
        assistant_rewrite_decomposition::rewrite_section_allowance,
        document_sections::bounded_sections,
    };
    let temp = tempfile::tempdir().unwrap();
    let project = project_lifecycle::create_project(temp.path(), "Bounded parity").unwrap();
    let manuscript = (1..=3)
        .map(|n| {
            format!(
                "# Chapter {n}\n\nPassage section-{n} opened.\n\n{}\n\n",
                "Harbor bells rang. ".repeat(620)
            )
        })
        .collect::<String>();
    let question = "Revamp the story so it happens at dusk.";
    let settings = profile();
    assert!(manuscript.len() > settings.context_limit);
    project_lifecycle::save_document(&project.path, "story-main", "chapter-1", &manuscript)
        .unwrap();
    let allowance = rewrite_section_allowance(settings.context_limit, question.len(), 0);
    let targets = bounded_sections(&manuscript, allowance)
        .unwrap()
        .into_iter()
        .map(|section| (section.id, section.text))
        .collect::<Vec<_>>();
    assert_eq!(targets.len(), 3);
    let input = json!({"project_path":project.path,"story_id":"story-main","document_id":"chapter-1",
        "question":question,"sampling_mode":"drafting"});
    let exercise = || async {
        let audit = run_continuity_audit(serde_json::from_value(input.clone()).unwrap()).await?;
        assert_eq!(audit.route_mode, "decomposed");
        assert_ne!(audit.parsed_response.status, "partial");
        let rewrite = ask_assistant_chat(serde_json::from_value(input.clone()).unwrap()).await?;
        assert_eq!(rewrite.staged_edit.unwrap().hunks.len(), 3);
        Ok::<(), String>(())
    };
    tauri::async_runtime::block_on(async {
        let simulator = Arc::new(Mutex::new(Simulated { targets, ..Default::default() }));
        with_provider(settings.clone(), simulator.clone(), exercise()).await.unwrap();
        let rows = simulator.lock().unwrap().entries.clone();
        for phase in ["continuity_section", "blueprint", "section"] {
            let ids = rows
                .iter()
                .filter(|r| r["phase"] == phase)
                .map(|r| r["section_id"].as_str().unwrap())
                .collect::<Vec<_>>();
            assert_eq!(ids, ["section-1", "section-2", "section-3"], "{phase}");
        }
        let entries = rows.iter().map(Value::to_string).collect::<Vec<_>>().join("\n");
        let replay = Arc::new(Mutex::new(ReplayCursor::parse(&entries).unwrap()));
        with_provider(settings, replay.clone(), exercise()).await.unwrap();
        replay.lock().unwrap().finish().unwrap();
    });
}
