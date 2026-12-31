//! Compare real disclosure and follow-up routing with a synthetic unpinned world note.
//! The calling test owns an isolated settings directory and restores it at the end.
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use storytelling_ai_canvas_lib::services::{
    ai_harness::{
        disclosure::{self, Execution, PrepareRequest},
        execution::{AttemptProvider, AttemptRequest, ProviderEvent},
        model_client::with_provider,
        model_connection_profiles::save_model_profile,
    },
    continuity::{
        continuity_audit::run_continuity_audit,
        continuity_issue_state::update_continuity_issue_state,
    },
    project_store::project_lifecycle,
    world_store::{
        create_world_categories::create_world_category, create_world_entries::create_world_entry,
        edit_world_entries::update_world_entry,
    },
};

/// Request the unpinned note for every target until its actual body is visible.
struct Reviewer {
    id: String,
    bodies: Vec<String>,
}

impl AttemptProvider for Reviewer {
    fn observe_request(&mut self, body: &Value) {
        self.bodies.push(body["messages"].to_string());
    }

    fn provide(&mut self, request: &AttemptRequest) -> Result<Vec<ProviderEvent>, String> {
        let path = format!("world-entry:{}", self.id);
        let (status, actions) = if self.bodies.last().unwrap().contains("SAPPHIRE_TOKEN") {
            let quote = if request.section_id.as_deref() == Some("section-2") {
                "The sky cleared."
            } else {
                "The ferry left Monday."
            };
            (
                "success",
                json!([{"action_type":"create_continuity_issue","message":"Compare the archive.",
                "evidence":[{"quote":quote},{"source_id":path,"quote":"SAPPHIRE_TOKEN."}]}]),
            )
        } else {
            (
                "needs_context",
                json!([{"action_type":"request_context_documents","document_ids":[path]}]),
            )
        };
        let reply = json!({"workflow":"continuity_audit","status":status,"user_visible_text":"Reviewed.",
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

/// Exercise approved snapshots, denied attempts and post-review alias changes on both paths.
pub(super) async fn check() {
    let parent = tempfile::tempdir().unwrap();
    let project = project_lifecycle::create_project(parent.path(), "Audit permissions").unwrap();
    let root = &project.path;
    project_lifecycle::save_document(
        root,
        "story-main",
        "chapter-1",
        "# First\n\nThe ferry left Monday.\n\n# Second\n\nThe sky cleared.",
    )
    .unwrap();
    let category = create_world_category(
        serde_json::from_value(json!({
            "project_path":root,"name":"Private category label","plural_name":"Records",
            "icon_key":"user","accent_color":"#4477aa"
        }))
        .unwrap(),
    )
    .unwrap()
    .category;
    let entry = create_world_entry(
        serde_json::from_value(json!({
            "project_path":root,"category_id":category.id,"name":"Hidden schedule",
            "status":"draft","summary":"Archive."
        }))
        .unwrap(),
    )
    .unwrap()
    .entry;
    let save = |aliases: Value| {
        update_world_entry(
            serde_json::from_value(json!({
                "project_path":root,"entry_id":entry.id,"category_id":category.id,
                "name":entry.name,"aliases":aliases,"status":"draft","summary":"Archive.",
                "notes":"SAPPHIRE_TOKEN.","facts":[]
            }))
            .unwrap(),
        )
        .unwrap()
    };
    save(json!([]));
    let profile=save_model_profile(serde_json::from_value(json!({"profile":{
        "name":"Audit verification","model_service_address":"https://audit.invalid/v1","model_name":"Offline",
        "context_limit":32768,"request_mode":"chat","decomposition_enabled":true},"make_active":true})).unwrap()).unwrap();
    let mut decisions = Vec::new();
    for route in ["direct", "automatic"] {
        for (mode, followups) in [("active", false), ("project", false), ("project", true)] {
            // An open note is permitted for retrieval. Its body cannot leak through a
            // generated catalog summary before the reviewer asks for the note.
            let input = json!({"project_path":root,"story_id":"story-main","document_id":"chapter-1",
                "loaded_context_documents":[{"story_id":"world-entry","document_id":entry.id,"title":entry.name,"content":"SAPPHIRE_TOKEN.","word_count":1,"scene_count":0}]});
            let preview = disclosure::prepare(
                "audit",
                PrepareRequest {
                    operation_id: uuid::Uuid::new_v4().to_string(),
                    session_id: "audit".into(),
                    workflow: "continuity".into(),
                    profile_id: profile.active_profile_id.clone(),
                    scope: serde_json::from_value(json!({"mode":mode,"allow_followups":followups}))
                        .unwrap(),
                    input: input.clone(),
                },
            )
            .unwrap();
            assert_eq!(preview["catalog"].as_array().unwrap().len(), usize::from(followups));
            let mut token: Execution =
                serde_json::from_value(preview["execution"].clone()).unwrap();
            token.route = route.into();
            let (bound, projected) =
                disclosure::authorize("audit", "continuity", input, Some(token)).unwrap();
            let reviewer = Arc::new(Mutex::new(Reviewer { id: entry.id.clone(), bodies: vec![] }));
            let result = disclosure::within(bound, async {
                with_provider(
                    disclosure::pinned_profile().unwrap(),
                    reviewer.clone(),
                    run_continuity_audit(serde_json::from_value(projected).unwrap()),
                )
                .await
                .unwrap()
            })
            .await;
            let targets = if route == "direct" { 1 } else { 2 };
            let capture = reviewer.lock().unwrap();
            assert_eq!(result.route_mode, if targets == 1 { "direct" } else { "decomposed" });
            assert_eq!(result.retrieval_steps.len(), targets, "route={route}, scope={mode}");
            // Only the category ID was frozen with the approved record.
            assert!(capture.bodies.iter().all(|s| !s.contains("Private category label")));
            if !followups {
                assert_eq!(result.parsed_response.status, "partial");
                assert_eq!(result.coverage.unwrap().missing.len(), targets);
                assert_eq!(capture.bodies.len(), targets);
                assert!(capture
                    .bodies
                    .iter()
                    .all(|s| !s.contains("SAPPHIRE_TOKEN") && !s.contains("Hidden schedule")));
            } else {
                assert_eq!(result.parsed_response.status, "success");
                assert_eq!(capture.bodies.len(), targets * 2);
                assert!(capture
                    .bodies
                    .chunks_exact(2)
                    .all(|pair| !pair[0].contains("SAPPHIRE_TOKEN")
                        && pair[1].contains("SAPPHIRE_TOKEN")));
                let issue = &result.issues[0];
                assert_eq!(issue.verification, "verified");
                assert!(issue
                    .evidence
                    .iter()
                    .any(|a| a.source.kind == "world_entry" && a.quote == "SAPPHIRE_TOKEN."));
                decisions.push(json!({"project_path":root,"story_id":"story-main","document_id":"chapter-1","issue_id":issue.id,"issue":issue,"status":"ignored"}));
            }
        }
    }
    update_continuity_issue_state(serde_json::from_value(decisions[0].clone()).unwrap()).unwrap();
    save(json!(["New alias"]));
    for decision in decisions {
        let error =
            update_continuity_issue_state(serde_json::from_value(decision).unwrap()).unwrap_err();
        assert!(error.contains("stale"));
    }
}
