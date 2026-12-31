//! Bounded OpenAI-compatible transport and deterministic provider injection for author workflows.
use super::{
    disclosure,
    execution::{AttemptProvider, AttemptRequest, ProviderEvent},
    model_connection_profiles::{validate_address, ChatCompletionOptions, ChatCompletionResult},
    operations,
    request_identity::fingerprint,
    stream_decoder::{decode_json, Decoded, StreamDecoder},
};
use crate::models::{
    ai_harness_assistant_chat::AssistantModelMessage, model_profile::ModelProfile,
};
use serde_json::{json, Value};
use std::{
    future::Future,
    sync::{
        atomic::{AtomicU32, Ordering},
        Arc, Mutex,
    },
    time::Duration,
};

/// Apply the same byte ceiling to streams, JSON, metadata and error bodies.
const MAX_BYTES: usize = 8 * 1024 * 1024;

/// Inject a profile and a provider as a single dependency so replay cannot fall through to HTTP.
struct Injected {
    profile: ModelProfile,
    provider: Arc<Mutex<dyn AttemptProvider + Send>>,
    ordinal: AtomicU32,
}

tokio::task_local! {
    static OFFLINE: Injected;
    static PHASE: (String, Option<String>);
}

/// Use a disposable fake profile without reading the application's profile or vault.
pub async fn with_provider<T, P: AttemptProvider + Send + 'static>(
    profile: ModelProfile,
    provider: Arc<Mutex<P>>,
    work: impl Future<Output = T>,
) -> T {
    OFFLINE.scope(Injected { profile, provider, ordinal: AtomicU32::new(0) }, work).await
}

/// Pin the phase before asking for any frame. Nested retries inherit that phase.
pub async fn phase<T>(name: &str, target: Option<String>, work: impl Future<Output = T>) -> T {
    PHASE.scope((name.to_owned(), target), work).await
}

/// Never resolve active settings again after approval or when using an injected provider.
pub fn pinned_profile() -> Option<ModelProfile> {
    OFFLINE.try_with(|session| session.profile.clone()).ok().or_else(disclosure::pinned_profile)
}

/// Refuse alternate destinations even when the caller supplies a profile on a later pass.
pub fn validate_profile(profile: &ModelProfile) -> Result<(), String> {
    validate_address(&profile.model_service_address)?;
    if profile.model_name.trim().is_empty() {
        return Err("Model name is required.".into());
    }
    if pinned_profile().is_some_and(|p| p != *profile) {
        return Err("profile_changed".into());
    }
    Ok(())
}

/// Transport failures are distinct from an explicit option rejection that permits fallback.
enum Exchange {
    Complete(Decoded),
    Rejected(reqwest::StatusCode, String),
}

/// The renderer receives provisional human-readable prose, never raw frames.
fn push(decoder: &mut StreamDecoder, bytes: &[u8]) -> Result<(), String> {
    let deltas = decoder.push(bytes)?;
    if let Some(run) = operations::current() {
        for delta in deltas {
            run.delta(&delta);
        }
    }
    Ok(())
}

/// Reconstruct artificial frames exactly as bytes. A missing end marker is an interrupted send.
fn artificial(
    events: Vec<ProviderEvent>,
    stream: bool,
    limit: Duration,
) -> Result<Exchange, String> {
    let mut decoder = StreamDecoder::new(MAX_BYTES);
    let mut body = Vec::new();
    let mut ended = false;
    for record in events {
        operations::checkpoint()?;
        if ended {
            return Err("replay_unused_events".into());
        }
        if u128::from(record.elapsed_ms) >= limit.as_millis() {
            return Err("deadline_exceeded".into());
        }
        let event = record.event;
        match event["kind"].as_str() {
            Some("frame") => {
                let chunk = if let Some(text) = event["text"].as_str() {
                    text.as_bytes().to_vec()
                } else {
                    serde_json::from_value::<Vec<u8>>(event["bytes"].clone())
                        .map_err(|_| "invalid_frame")?
                };
                if stream {
                    push(&mut decoder, &chunk)?;
                } else {
                    append(&mut body, &chunk)?;
                }
            }
            Some("end") => ended = true,
            Some("timeout") => return Err("deadline_exceeded".into()),
            Some("rejection") => {
                let status = event["status"]
                    .as_u64()
                    .and_then(|s| u16::try_from(s).ok())
                    .and_then(|s| reqwest::StatusCode::from_u16(s).ok())
                    .ok_or("invalid_rejection")?;
                return Ok(Exchange::Rejected(
                    status,
                    event["text"].as_str().unwrap_or_default().to_owned(),
                ));
            }
            Some("disconnect") => return Err("interrupted".into()),
            Some("cancellation" | "cancel") => return Err("cancelled".into()),
            _ => return Err("invalid_frame".into()),
        }
    }
    if !ended {
        return Err("interrupted".into());
    }
    Ok(Exchange::Complete(if stream { decoder.finish()? } else { decode_json(&body, MAX_BYTES)? }))
}

/// Reject oversized bodies before allocating space for the excess.
fn append(body: &mut Vec<u8>, chunk: &[u8]) -> Result<(), String> {
    if chunk.len() > MAX_BYTES.saturating_sub(body.len()) {
        return Err("response_too_large".into());
    }
    body.extend_from_slice(chunk);
    Ok(())
}

/// Read a bounded byte buffer without lossy decoding or reflection in user-visible errors.
async fn bounded(mut response: reqwest::Response) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| "interrupted")? {
        operations::checkpoint()?;
        append(&mut bytes, &chunk)?;
    }
    Ok(bytes)
}

/// Disable automatic redirects and transport retries. Each attempt is admitted explicitly.
fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .retry(reqwest::retry::never())
        .connect_timeout(Duration::from_secs(30))
        .build()
        .map_err(|_| "transport_unavailable".into())
}

/// Resolve bearer material inside Rust, never in the request fingerprint.
fn authenticate(
    request: reqwest::RequestBuilder,
    profile: &ModelProfile,
) -> reqwest::RequestBuilder {
    match profile.api_key.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(key) => request.bearer_auth(key),
        None => request,
    }
}

/// Use one workflow-selected body and parser for simulated and actual providers.
async fn exchange(
    profile: &ModelProfile,
    body: &Value,
    stream: bool,
    limit: Duration,
) -> Result<Exchange, String> {
    exchange_once(profile, body, stream, limit, None).await
}

/// Require the chapter field explicitly. A generic JSON object can contain arbitrary keys.
/// Include the schema in the conservative input allowance before journaling the send.
pub(crate) fn reference_chapter_body(
    profile: &ModelProfile,
    messages: &[AssistantModelMessage],
    options: ChatCompletionOptions,
) -> Result<(Value, usize), String> {
    validate_profile(profile)?;
    if !profile.supports_json_response_format {
        return Err("unsupported_format".into());
    }
    let mut body = chat_completion_request_body(profile, messages, options, false)?;
    let format = json!({"type":"json_schema","json_schema":{"name":"chapter","strict":true,
        "schema":{"type":"object","required":["text"],"properties":{"text":{"type":"string"}},
                  "additionalProperties":false}}});
    let input = super::budget::estimate_messages(messages)?
        .checked_add(format.to_string().len())
        .ok_or("budget_exceeded")?;
    let budget = super::budget::plan_budget(
        profile.context_limit,
        input,
        options.output_class,
        options.max_tokens,
    );
    budget.require_fit()?;
    body["response_format"] = format;
    body["max_tokens"] = json!(budget.granted);
    Ok((body, input))
}

/// Issue one reference request without option retries. The runner journals each send itself.
pub(crate) async fn single_reference_attempt(
    profile: &ModelProfile,
    body: &Value,
    estimated_input: usize,
    limit: Duration,
    sent: &mut bool,
) -> Result<Decoded, String> {
    operations::checkpoint()?;
    let result =
        tokio::time::timeout(limit, exchange_once(profile, body, false, limit, Some(sent)))
            .await
            .map_err(|_| "deadline_exceeded")??;
    match result {
        Exchange::Complete(reply) => {
            operations::checkpoint()?;
            if reply.usage.input_tokens.is_some_and(|n| n > estimated_input as u64) {
                return Err("budget_exceeded".into());
            }
            Ok(reply)
        }
        Exchange::Rejected(_, _) => Err("rejection".into()),
    }
}

/// Synthetic replay is isolated from the developer's personal profile. An explicitly
/// isolated settings directory still exercises the same privacy gate as desktop requests.
fn permit_dispatch() -> Result<(), String> {
    if OFFLINE.try_with(|_| ()).is_ok()
        && crate::services::project_store::app_data::override_path()?.is_none()
    {
        return Ok(());
    }
    crate::services::settings::require_model_access()
}

/// The caller may request a dispatch receipt to distinguish preflight from a failed send.
async fn exchange_once(
    profile: &ModelProfile,
    body: &Value,
    stream: bool,
    limit: Duration,
    sent: Option<&mut bool>,
) -> Result<Exchange, String> {
    permit_dispatch()?;
    let stage = PHASE.try_with(Clone::clone).unwrap_or_else(|_| ("completion".into(), None));
    if let Ok(events) = OFFLINE.try_with(|source| -> Result<Vec<ProviderEvent>, String> {
        let ordinal = source.ordinal.fetch_add(1, Ordering::SeqCst) + 1;
        let request = AttemptRequest {
            task_id: stage.0.clone(),
            phase: stage.0.clone(),
            section_id: stage.1.clone(),
            attempt_index: ordinal,
            expected_request_digest: fingerprint(body)?,
        };
        if let Some(run) = operations::current() {
            run.admit()?;
        }
        let mut provider = source.provider.lock().map_err(|_| "provider_unavailable")?;
        provider.observe_request(body);
        provider.provide(&request)
    }) {
        return artificial(events?, stream, limit);
    }
    let transport = if sent.is_some() {
        // The verified reference is loopback-only. No system proxy may receive this content.
        reqwest::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .connect_timeout(Duration::from_secs(30))
            .build()
            .map_err(|_| "transport_unavailable")?
    } else {
        client()?
    };
    let request = authenticate(
        transport.post(chat_completion_url(&profile.model_service_address)).json(body),
        profile,
    );
    if let Some(run) = operations::current() {
        run.admit()?;
    }
    // Recheck after constructing the request. A policy change must stop all later attempts.
    crate::services::settings::require_model_access()?;
    if let Some(receipt) = sent {
        *receipt = true;
    }
    let mut response = request
        .send()
        .await
        .map_err(|_| "Model request failed. Check the selected destination and connection.")?;
    let status = response.status();
    if !status.is_success() {
        let bytes = bounded(response).await?;
        return Ok(Exchange::Rejected(status, String::from_utf8(bytes).unwrap_or_default()));
    }
    let json_response = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|h| h.to_str().ok())
        .is_some_and(|t| t.starts_with("application/json"));
    if !stream || json_response {
        return Ok(Exchange::Complete(decode_json(&bounded(response).await?, MAX_BYTES)?));
    }
    let mut decoder = StreamDecoder::new(MAX_BYTES);
    while let Some(chunk) = response.chunk().await.map_err(|_| "interrupted")? {
        operations::checkpoint()?;
        push(&mut decoder, &chunk)?;
    }
    Ok(Exchange::Complete(decoder.finish()?))
}

/// Every option can be removed at most once. A partial reply is never a fallback trigger.
async fn complete(
    profile: &ModelProfile,
    messages: &[AssistantModelMessage],
    mut options: ChatCompletionOptions,
    limit: Duration,
) -> Result<ChatCompletionResult, String> {
    validate_profile(profile)?;
    let mut diagnostics = vec![];
    let mut stream = true;
    loop {
        operations::checkpoint()?;
        let body = chat_completion_request_body(profile, messages, options, stream)?;
        let reason = match exchange(profile, &body, stream, limit).await {
            Ok(Exchange::Complete(reply)) => {
                operations::checkpoint()?;
                let budget =
                    super::execution::attempt_budget(profile.context_limit, messages, options)?;
                if let Some(run) = operations::current() {
                    run.publish("progress","budget",json!({"estimated_input":budget.input,
                        "observed_input":reply.usage.input_tokens,"observed_output":reply.usage.output_tokens,
                        "output_allowance":budget.granted}));
                }
                if let Some(actual) = reply.usage.input_tokens {
                    // A conservative estimator that was exceeded cannot safely authorize any
                    // further follow-up, even when the provider did not reject the original send.
                    if actual > budget.input as u64 {
                        return Err(format!("budget_exceeded: observed {actual} input tokens exceeded estimate {}. Recheck tokenizer and window.",budget.input));
                    }
                    if actual != budget.input as u64 {
                        diagnostics.push(format!(
                            "Observed {actual} input tokens, estimated {}.",
                            budget.input
                        ));
                    }
                }
                return Ok(ChatCompletionResult {
                    content: reply.content,
                    usage: reply.usage,
                    transport: if stream { "streaming" } else { "non_streaming" }.into(),
                    diagnostics,
                });
            }
            Ok(Exchange::Rejected(status, body)) => {
                if options.json_response
                    && profile.supports_json_response_format
                    && should_retry_without_response_format(status, &body)
                {
                    options.json_response = false;
                    "JSON response format was rejected. Retried without response_format."
                } else if stream && should_retry_without_stream(status, &body) {
                    stream = false;
                    "Streaming was rejected, retried without streaming."
                } else if status.as_u16() == 400
                    && options.seed.is_some()
                    && body.to_ascii_lowercase().contains("seed")
                {
                    options.seed = None;
                    "Seed was rejected, retried without seed."
                } else {
                    return Err(model_status_error(status));
                }
            }
            Err(error) if stream && error == "empty_completion" => {
                stream = false;
                "Streaming response had no assistant content, retried without streaming."
            }
            Err(error) => return Err(error),
        };
        diagnostics.push(reason.to_owned());
        if let Some(run) = operations::current() {
            run.publish("warning", "fallback", json!({"text":reason}));
        }
    }
}
/// Sends a chat completion request with default assistant-dialog options.
pub async fn send_chat_completion(
    profile: &ModelProfile,
    messages: &[AssistantModelMessage],
) -> Result<String, String> {
    send_chat_completion_with_options_and_timeout(
        profile,
        messages,
        ChatCompletionOptions::assistant_dialog(profile),
        Duration::from_secs(120),
        "Model request timed out",
    )
    .await
}

/// Sends a chat completion request with caller-selected sampling options.
pub async fn send_chat_completion_with_options(
    profile: &ModelProfile,
    messages: &[AssistantModelMessage],
    options: ChatCompletionOptions,
) -> Result<String, String> {
    send_chat_completion_with_options_and_timeout(
        profile,
        messages,
        options,
        Duration::from_secs(120),
        "Model request timed out",
    )
    .await
}

/// Sends a chat completion request with an explicit timeout.
pub async fn send_chat_completion_with_timeout(
    profile: &ModelProfile,
    messages: &[AssistantModelMessage],
    request_timeout: Duration,
    timeout_message: &str,
) -> Result<String, String> {
    send_chat_completion_with_options_and_timeout(
        profile,
        messages,
        ChatCompletionOptions::assistant_dialog(profile),
        request_timeout,
        timeout_message,
    )
    .await
}

/// Sends a chat completion request with explicit options and timeout.
pub async fn send_chat_completion_with_options_and_timeout(
    profile: &ModelProfile,
    messages: &[AssistantModelMessage],
    options: ChatCompletionOptions,
    request_timeout: Duration,
    timeout_message: &str,
) -> Result<String, String> {
    send_chat_completion_with_options_and_timeout_detailed(
        profile,
        messages,
        options,
        request_timeout,
        timeout_message,
    )
    .await
    .map(|result| result.content)
}

/// Sends a chat completion request and returns content plus transport diagnostics.
pub async fn send_chat_completion_with_options_and_timeout_detailed(
    profile: &ModelProfile,
    messages: &[AssistantModelMessage],
    options: ChatCompletionOptions,
    request_timeout: Duration,
    timeout_message: &str,
) -> Result<ChatCompletionResult, String> {
    tokio::time::timeout(request_timeout, complete(profile, messages, options, request_timeout))
        .await
        .map_err(|_| timeout_message.to_owned())?
}

/// Render once per attempt, after any option changes and before admission.
pub fn chat_completion_request_body(
    profile: &ModelProfile,
    messages: &[AssistantModelMessage],
    options: ChatCompletionOptions,
    stream: bool,
) -> Result<Value, String> {
    let mut body = serde_json::json!({
        "model": profile.model_name,
        "messages": messages.iter().map(|message| serde_json::json!({
            "role": message.role,
            "content": message.content,
        })).collect::<Vec<_>>(),
        "temperature": options.temperature,
        "stream": stream,
    });
    if let Some(top_p) = options.top_p {
        body["top_p"] = serde_json::json!(top_p);
    }
    if let Some(seed) = options.seed {
        body["seed"] = serde_json::json!(seed);
    }
    let budget = super::execution::attempt_budget(profile.context_limit, messages, options)?;
    body["max_tokens"] = json!(budget.granted);
    if options.json_response && profile.supports_json_response_format {
        body["response_format"] = serde_json::json!({ "type": "json_object" });
    }
    Ok(body)
}

/// Implements the parse openai model count operation for Model connection profiles.
pub fn parse_openai_model_count(raw: &str) -> Result<usize, String> {
    let parsed: Value = serde_json::from_str(raw)
        .map_err(|error| format!("Model endpoint returned invalid JSON: {error}"))?;
    Ok(parsed.get("data").and_then(Value::as_array).map(|models| models.len()).unwrap_or(0))
}

/// Decode non-streamed replies with explicit terminal evidence.
pub fn parse_openai_chat_content(raw: &str) -> Result<String, String> {
    decode_json(raw.as_bytes(), MAX_BYTES).map(|r| r.content)
}

/// Decode an entire recorded event stream through the same incremental parser.
pub fn parse_openai_chat_stream_content(raw: &str) -> Result<String, String> {
    if raw.trim_start().starts_with('{') {
        return parse_openai_chat_content(raw);
    }
    let mut decoder = StreamDecoder::new(MAX_BYTES);
    decoder.push(raw.as_bytes())?;
    decoder.finish().map(|r| r.content)
}
/// Implements the should retry without stream operation for Model connection profiles.
fn should_retry_without_stream(status: reqwest::StatusCode, text: &str) -> bool {
    if !matches!(status.as_u16(), 400 | 404 | 422 | 501) {
        return false;
    }
    let normalized = text.to_lowercase();
    normalized.contains("stream")
        && (normalized.contains("unsupported")
            || normalized.contains("not support")
            || normalized.contains("unknown")
            || normalized.contains("unrecognized")
            || normalized.contains("invalid")
            || normalized.contains("extra"))
}

/// Implements the should retry without response format operation for Model connection
/// profiles.
fn should_retry_without_response_format(status: reqwest::StatusCode, text: &str) -> bool {
    if !matches!(status.as_u16(), 400 | 404 | 422 | 501) {
        return false;
    }
    let normalized = text.to_lowercase();
    (normalized.contains("response_format")
        || normalized.contains("response format")
        || normalized.contains("json_object")
        || normalized.contains("json schema"))
        && (normalized.contains("unsupported")
            || normalized.contains("not support")
            || normalized.contains("unknown")
            || normalized.contains("unrecognized")
            || normalized.contains("invalid")
            || normalized.contains("extra"))
}

/// Implements the model status error operation for Model connection profiles.
fn model_status_error(status: reqwest::StatusCode) -> String {
    if status.as_u16() == 524 {
        return "Model request failed with status 524 (upstream proxy timeout). The proxy stopped waiting for the model before the app received a complete response.".to_string();
    }
    format!("Model request failed with status {status}.")
}

/// Implements the chat completion url operation for Model connection profiles.
pub fn chat_completion_url(address: &str) -> String {
    endpoint_url(address, "chat/completions")
}

/// Implements the models url operation for Model connection profiles.
fn models_url(address: &str) -> String {
    endpoint_url(address, "models")
}

/// Implements the endpoint url operation for Model connection profiles.
fn endpoint_url(address: &str, leaf: &str) -> String {
    let trimmed = address.trim().trim_end_matches('/');
    if trimmed.ends_with(leaf) {
        return trimmed.to_string();
    }
    if trimmed.ends_with("/v1") {
        return format!("{trimmed}/{leaf}");
    }
    format!("{trimmed}/v1/{leaf}")
}

/// Fetches the OpenAI-compatible model list with the default timeout.
pub async fn fetch_openai_models(profile: &ModelProfile) -> Result<String, String> {
    fetch_openai_models_with_timeout(
        profile,
        Duration::from_secs(30),
        "Model profile test timed out",
    )
    .await
}

/// Fetches the OpenAI-compatible model list with a caller-selected timeout.
pub async fn fetch_openai_models_with_timeout(
    profile: &ModelProfile,
    request_timeout: Duration,
    timeout_message: &str,
) -> Result<String, String> {
    validate_profile(profile)?;
    permit_dispatch()?;
    if OFFLINE.try_with(|_| ()).is_ok() {
        return Err("network_denied".into());
    }
    let request = authenticate(client()?.get(models_url(&profile.model_service_address)), profile);
    tokio::time::timeout(request_timeout, async {
        crate::services::settings::require_model_access()?;
        let response = request.send().await.map_err(|_| {
            "Model profile test failed. Check the selected destination and connection."
        })?;
        if !response.status().is_success() {
            return Err(format!("Model profile test failed with status {}.", response.status()));
        }
        String::from_utf8(bounded(response).await?).map_err(|_| "invalid_response".into())
    })
    .await
    .map_err(|_| timeout_message.to_owned())?
}
