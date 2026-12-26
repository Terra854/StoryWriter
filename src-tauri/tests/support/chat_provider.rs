//! Explicit synthetic profiles and ordered service frames for legacy author-workflow fixtures.
use serde_json::json;
use std::{
    collections::VecDeque,
    future::Future,
    sync::{Arc, Mutex},
};
use storytelling_ai_canvas_lib::{
    models::ai_harness_assistant_chat::{AssistantChatRequest, AssistantChatResponse},
    services::ai_harness::{
        execution::{AttemptProvider, AttemptRequest, ProviderEvent},
        model_client::with_provider,
    },
};

/// Consume exactly one supplied piece of assistant text for the selected phase.
struct Replies(VecDeque<String>);
impl AttemptProvider for Replies {
    fn provide(&mut self, _: &AttemptRequest) -> Result<Vec<ProviderEvent>, String> {
        let content = self.0.pop_front().ok_or("replay_exhausted")?;
        let frame = json!({"choices":[{"delta":{"content":content},"finish_reason":"stop"}]});
        Ok(vec![
            ProviderEvent {
                elapsed_ms: 1,
                event: json!({"kind":"frame","text":format!("data: {frame}\n\ndata: [DONE]\n\n")}),
            },
            ProviderEvent { elapsed_ms: 2, event: json!({"kind":"end"}) },
        ])
    }
}

/// Select the route explicitly. The service must never infer it from an upcoming reply.
pub async fn chat<F: Future<Output = Result<AssistantChatResponse, String>>>(
    decomposed: bool,
    send: impl FnOnce(AssistantChatRequest) -> F,
    mut request: AssistantChatRequest,
) -> Result<AssistantChatResponse, String> {
    let profile =
        serde_json::from_value(json!({"id":"offline","name":"Fixture","request_mode":"chat",
        "model_service_address":"https://fixture.invalid/v1","model_name":"fixture",
        "context_limit":131072,"decomposition_enabled":decomposed}))
        .unwrap();
    let provider =
        Arc::new(Mutex::new(Replies(std::mem::take(&mut request.model_responses).into())));
    let response = with_provider(profile, provider.clone(), send(request)).await?;
    if !provider.lock().unwrap().0.is_empty() {
        return Err("replay_unused_replies".into());
    }
    Ok(response)
}
