//! Capture the JSON actually admitted to the provider, after route selection and any fallback.
use serde_json::{json, Value};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};
use storytelling_ai_canvas_lib::{
    models::{ai_harness_assistant_chat::AssistantModelMessage, model_profile::ModelProfile},
    services::ai_harness::{
        execution::{AttemptProvider, AttemptRequest, ProviderEvent},
        model_client::{self, with_provider},
        model_connection_profiles::ChatCompletionOptions,
    },
};

/// Reject one response format to force a newly rendered request within the original budget.
#[derive(Default)]
struct Capture {
    bodies: Vec<Value>,
    reject_once: bool,
    overestimate_usage: bool,
}

impl AttemptProvider for Capture {
    fn observe_request(&mut self, body: &Value) {
        self.bodies.push(body.clone())
    }
    fn provide(&mut self, _: &AttemptRequest) -> Result<Vec<ProviderEvent>, String> {
        if std::mem::take(&mut self.reject_once) {
            return Ok(vec![ProviderEvent {
                elapsed_ms: 1,
                event: json!({"kind":"rejection","status":400,
                "text":"unsupported response_format"}),
            }]);
        }
        let data=concat!("data: {\"choices\":[{\"delta\":{\"content\":\"ok\"},\"finish_reason\":\"stop\"}]}\n\n",
          "data: {\"choices\":[],\"usage\":{\"prompt_tokens\":9,\"completion_tokens\":2}}\n\ndata: [DONE]\n\n");
        let data = if self.overestimate_usage {
            data.replace("tokens\":9", "tokens\":99999")
        } else {
            data.to_owned()
        };
        Ok(vec![
            ProviderEvent { elapsed_ms: 1, event: json!({"kind":"frame","text":data}) },
            ProviderEvent { elapsed_ms: 2, event: json!({"kind":"end"}) },
        ])
    }
}

/// Use a loopback-independent fake service and forbid all actual HTTP.
fn profile() -> ModelProfile {
    serde_json::from_value(json!({"id":"capture","name":"Offline","model_name":"fixture",
        "model_service_address":"http://offline.invalid/v1","context_limit":4096,"request_mode":"chat"})).unwrap()
}

#[tokio::test]
async fn final_wire_bodies_hold_reserves_across_repair_retrieval_and_fallback() {
    let p = profile();
    let capture = Arc::new(Mutex::new(Capture { reject_once: true, ..Default::default() }));
    with_provider(p.clone(), capture.clone(), async {
        for (phase, options, minimum) in [
            ("chat", ChatCompletionOptions::assistant_dialog(&p), 256),
            ("rewrite", ChatCompletionOptions::selection_edit(&p), 512),
            ("broad", ChatCompletionOptions::broad_rewrite(&p), 1024),
            ("continuity_audit", ChatCompletionOptions::deterministic_analysis(), 512),
            ("evaluation", ChatCompletionOptions::deterministic_analysis(), 512),
            ("retrieval", ChatCompletionOptions::deterministic_analysis(), 512),
            ("repair", ChatCompletionOptions::selection_edit(&p), 512),
        ] {
            let messages = vec![
                AssistantModelMessage {
                    role: "system".into(),
                    content: format!("Execute {phase}"),
                },
                AssistantModelMessage { role: "user".into(), content: "École 🪶".repeat(64) },
            ];
            let begin = capture.lock().unwrap().bodies.len();
            let reply = model_client::phase(
                phase,
                None,
                model_client::send_chat_completion_with_options_and_timeout_detailed(
                    &p,
                    &messages,
                    options,
                    Duration::from_secs(2),
                    "timeout",
                ),
            )
            .await
            .unwrap();
            assert_eq!(reply.usage.input_tokens, Some(9));
            let log = capture.lock().unwrap();
            assert!(log.bodies.len() > begin);
            for body in &log.bodies[begin..] {
                assert_eq!(body["messages"], json!(messages));
                let output = body["max_tokens"].as_u64().unwrap() as usize;
                assert!(output >= minimum, "{phase}");
                let input = rendered_content_bytes(&messages);
                assert!(input + output + 205 <= 4096, "{phase}");
                assert!(body.get("api_key").is_none());
            }
        }
        let log = capture.lock().unwrap();
        assert_eq!(log.bodies.len(), 8);
        assert!(log.bodies[0].get("response_format").is_some());
        assert!(log.bodies[1].get("response_format").is_none());
    })
    .await;
}

/// Count at least every rendered content byte independently of the planner.
fn rendered_content_bytes(messages: &[AssistantModelMessage]) -> usize {
    messages.iter().map(|m| m.content.len() + m.role.len()).sum()
}

/// A provider reporting more input than predicted invalidates the plan before follow-ups.
#[tokio::test]
async fn underestimated_input_stops_before_another_send() {
    let p = profile();
    let capture = Arc::new(Mutex::new(Capture { overestimate_usage: true, ..Default::default() }));
    let messages = [AssistantModelMessage { role: "user".into(), content: "Ask".into() }];
    let result = with_provider(
        p.clone(),
        capture.clone(),
        model_client::send_chat_completion(&p, &messages),
    )
    .await;
    assert!(result.unwrap_err().contains("budget_exceeded"));
    assert_eq!(capture.lock().unwrap().bodies.len(), 1);
}

/// The budget guard runs before even an artificial provider can observe a message.
#[tokio::test]
async fn over_budget_requests_do_not_reach_the_attempt_boundary() {
    let mut p = profile();
    p.context_limit = 128;
    let capture = Arc::new(Mutex::new(Capture::default()));
    let messages = [AssistantModelMessage { role: "user".into(), content: "word ".repeat(1000) }];
    let err = with_provider(
        p.clone(),
        capture.clone(),
        model_client::send_chat_completion(&p, &messages),
    )
    .await
    .unwrap_err();
    assert!(err.contains("budget_exceeded"), "{err}");
    assert!(capture.lock().unwrap().bodies.is_empty());
}
