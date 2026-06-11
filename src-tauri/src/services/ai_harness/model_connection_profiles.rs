// Implements AI harness behavior for Model connection profiles. Model output is parsed,
// repaired, traced, or staged so author content is never silently overwritten.
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::models::ai_harness_assistant_chat::AssistantModelMessage;
use crate::models::ai_harness_model_connection_profiles::{
    DeleteModelProfileRequest, ModelProfileDraft, ModelProfileTestResult, ModelProfilesResult,
    SaveModelProfileRequest, SetActiveModelProfileRequest, TestModelProfileRequest,
};
use crate::models::model_profile::{ModelProfile, TemperatureDefaults};
use crate::services::project_store::json_store::write_json;
use crate::services::project_store::project_lifecycle::now_rfc3339;
use crate::services::project_store::recent_projects::default_app_data_dir;

/// Carries Chat Completion Options data across the Model connection profiles backend boundary.
#[derive(Debug, Clone, Copy)]
pub struct ChatCompletionOptions {
    pub temperature: f32,
    pub top_p: Option<f32>,
    pub seed: Option<i64>,
    pub max_tokens: Option<usize>,
    pub json_response: bool,
}

/// Builds reusable chat-completion sampling profiles for different AI workflows.
impl ChatCompletionOptions {
    /// Configures chat options for free-form assistant drafting conversations.
    pub fn assistant_dialog(profile: &ModelProfile) -> Self {
        // The Assistant panel is primarily a drafting surface: continue, brainstorm, and shape prose.
        // Use drafting temperature by default, leave it unseeded so repeated prompts can vary, and
        // reserve enough output budget for multi-hunk rewrites instead of tiny representative patches.
        Self {
            temperature: profile.temperature_defaults.drafting,
            top_p: None,
            seed: None,
            max_tokens: Some(8_192),
            json_response: true,
        }
    }

    /// Configures chat options for structured broad rewrite phases.
    pub fn broad_rewrite(profile: &ModelProfile) -> Self {
        // Broad decomposition writes prose, but it is still an edit contract with strict semantic
        // constraints. Use the editing temperature for instruction following, constrain nucleus
        // sampling slightly, and leave the seed unset so separate sections do not collapse into the
        // same phrasing.
        Self {
            temperature: profile.temperature_defaults.editing,
            top_p: Some(0.85),
            seed: None,
            max_tokens: Some(12_288),
            json_response: true,
        }
    }

    /// Configures chat options for full-document markdown rewrite responses.
    pub fn broad_markdown_rewrite(profile: &ModelProfile) -> Self {
        // Full-document broad rewrites ask for prose directly instead of embedding long text in
        // JSON. Leave response_format disabled so remote and llama.cpp endpoints can stream large
        // Markdown outputs without schema-pressure timeouts.
        Self {
            temperature: profile.temperature_defaults.drafting,
            top_p: None,
            seed: None,
            max_tokens: Some((profile.context_limit / 2).clamp(8_192, 32_768)),
            json_response: false,
        }
    }

    /// Configures deterministic options for analysis and rewrite planning.
    pub fn rewrite_planning() -> Self {
        // Analysis and planning should be repeatable enough for debugging and broad enough to avoid
        // missing sections. Low temperature keeps the section plan stable while allowing minor
        // judgment calls when the manuscript structure is ambiguous.
        Self {
            temperature: 0.15,
            top_p: Some(1.0),
            seed: Some(42),
            max_tokens: Some(4_096),
            json_response: true,
        }
    }

    /// Configures controlled prose variation for selection-scoped edits.
    pub fn selection_edit(profile: &ModelProfile) -> Self {
        // Selection edits and Assistant Ask mode operate on an attached passage. They need controlled
        // prose variation, so use editing temperature instead of the freer drafting setting. Keep the
        // output budget smaller because this path should not rewrite the whole document.
        Self {
            temperature: profile.temperature_defaults.editing,
            top_p: None,
            seed: None,
            max_tokens: Some(2_048),
            json_response: true,
        }
    }

    /// Configures higher-variety sampling for first-pass drafting.
    pub fn drafting(profile: &ModelProfile) -> Self {
        // First-pass generation benefits from variety. Leave it unseeded by default so repeated
        // drafting can explore different phrasing and story beats, with room for longer passages.
        Self {
            temperature: profile.temperature_defaults.drafting,
            top_p: None,
            seed: None,
            max_tokens: Some(8_192),
            json_response: true,
        }
    }

    /// Configures reproducible sampling for audits, probes, and validation.
    pub fn deterministic_analysis() -> Self {
        // Audits and probes are validation tasks, not creative writing. A zero temperature plus
        // full nucleus and a fixed seed makes back-to-back runs reproducible when supported.
        Self {
            temperature: 0.0,
            top_p: Some(1.0),
            seed: Some(42),
            max_tokens: Some(4_096),
            json_response: true,
        }
    }
}

/// Carries Chat Completion Result data across the Model connection profiles backend boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatCompletionResult {
    pub content: String,
    pub transport: String,
    pub diagnostics: Vec<String>,
}

/// Carries Model Profiles File data across the Model connection profiles backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct ModelProfilesFile {
    #[serde(default)]
    active_profile_id: Option<String>,
    #[serde(default)]
    profiles: Vec<ModelProfile>,
}

/// Enumerates the supported Stored Model Profiles states for Model connection profiles.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
enum StoredModelProfiles {
    Wrapped(ModelProfilesFile),
    Legacy(Vec<ModelProfile>),
}

/// Implements the list model profiles operation for Model connection profiles.
pub fn list_model_profiles() -> Result<ModelProfilesResult, String> {
    list_model_profiles_in(default_app_data_dir())
}

/// Implements the list model profiles in operation for Model connection profiles.
pub fn list_model_profiles_in(
    app_data_dir: impl AsRef<Path>,
) -> Result<ModelProfilesResult, String> {
    let store = read_profiles_file(app_data_dir.as_ref())?;
    Ok(result_from_store(store, None))
}

/// Implements the active model profile operation for Model connection profiles.
pub fn active_model_profile() -> Result<Option<ModelProfile>, String> {
    let store = read_profiles_file(default_app_data_dir())?;
    Ok(active_profile_from_store(&store))
}

/// Implements the model profile by id operation for Model connection profiles.
pub fn model_profile_by_id(profile_id: &str) -> Result<ModelProfile, String> {
    model_profile_by_id_in(default_app_data_dir(), profile_id)
}

/// Implements the model profile by id in operation for Model connection profiles.
pub fn model_profile_by_id_in(
    app_data_dir: impl AsRef<Path>,
    profile_id: &str,
) -> Result<ModelProfile, String> {
    let store = read_profiles_file(app_data_dir.as_ref())?;
    store
        .profiles
        .iter()
        .find(|profile| profile.id == profile_id)
        .cloned()
        .ok_or_else(|| "Model profile was not found.".to_string())
}

/// Implements the update model profile operation for Model connection profiles.
pub fn update_model_profile(
    profile_id: &str,
    update: impl FnOnce(&mut ModelProfile),
) -> Result<ModelProfilesResult, String> {
    update_model_profile_in(default_app_data_dir(), profile_id, update)
}

/// Implements the update model profile in operation for Model connection profiles.
pub fn update_model_profile_in(
    app_data_dir: impl AsRef<Path>,
    profile_id: &str,
    update: impl FnOnce(&mut ModelProfile),
) -> Result<ModelProfilesResult, String> {
    let app_data_dir = app_data_dir.as_ref();
    let mut store = read_profiles_file(app_data_dir)?;
    let Some(profile) = store.profiles.iter_mut().find(|profile| profile.id == profile_id) else {
        return Err("Model profile was not found.".to_string());
    };
    update(profile);
    write_profiles_file(app_data_dir, &store)?;
    Ok(result_from_store(store, None))
}

/// Implements the save model profile operation for Model connection profiles.
pub fn save_model_profile(request: SaveModelProfileRequest) -> Result<ModelProfilesResult, String> {
    save_model_profile_in(default_app_data_dir(), request)
}

/// Implements the save model profile in operation for Model connection profiles.
pub fn save_model_profile_in(
    app_data_dir: impl AsRef<Path>,
    request: SaveModelProfileRequest,
) -> Result<ModelProfilesResult, String> {
    let app_data_dir = app_data_dir.as_ref();
    validate_profile_draft(&request.profile)?;
    let mut store = read_profiles_file(app_data_dir)?;
    let now = now_rfc3339();
    let mut profile = profile_from_draft(request.profile, &now);

    if let Some(existing) = store.profiles.iter().find(|existing| existing.id == profile.id) {
        profile.created_at = existing.created_at.clone();
        profile.last_tested_at = existing.last_tested_at.clone();
        profile.compatibility_status = existing.compatibility_status.clone();
        profile.capability_notes = existing.capability_notes.clone();
        profile.capability_warnings = existing.capability_warnings.clone();
        profile.structured_output_reliability = existing.structured_output_reliability.clone();
        profile.long_form_suitability = existing.long_form_suitability.clone();
    }

    if let Some(existing) = store.profiles.iter_mut().find(|existing| existing.id == profile.id) {
        *existing = profile.clone();
    } else {
        store.profiles.push(profile.clone());
    }

    store.profiles.sort_by(|left, right| left.name.to_lowercase().cmp(&right.name.to_lowercase()));

    if request.make_active || store.active_profile_id.is_none() {
        store.active_profile_id = Some(profile.id);
    }

    write_profiles_file(app_data_dir, &store)?;
    Ok(result_from_store(store, None))
}

/// Implements the set active model profile operation for Model connection profiles.
pub fn set_active_model_profile(
    request: SetActiveModelProfileRequest,
) -> Result<ModelProfilesResult, String> {
    set_active_model_profile_in(default_app_data_dir(), request)
}

/// Implements the set active model profile in operation for Model connection profiles.
pub fn set_active_model_profile_in(
    app_data_dir: impl AsRef<Path>,
    request: SetActiveModelProfileRequest,
) -> Result<ModelProfilesResult, String> {
    let app_data_dir = app_data_dir.as_ref();
    let mut store = read_profiles_file(app_data_dir)?;
    if !store.profiles.iter().any(|profile| profile.id == request.profile_id) {
        return Err("Model profile was not found.".to_string());
    }

    store.active_profile_id = Some(request.profile_id);
    write_profiles_file(app_data_dir, &store)?;
    Ok(result_from_store(store, None))
}

/// Implements the delete model profile operation for Model connection profiles.
pub fn delete_model_profile(
    request: DeleteModelProfileRequest,
) -> Result<ModelProfilesResult, String> {
    delete_model_profile_in(default_app_data_dir(), request)
}

/// Implements the delete model profile in operation for Model connection profiles.
pub fn delete_model_profile_in(
    app_data_dir: impl AsRef<Path>,
    request: DeleteModelProfileRequest,
) -> Result<ModelProfilesResult, String> {
    let app_data_dir = app_data_dir.as_ref();
    let mut store = read_profiles_file(app_data_dir)?;
    let original_len = store.profiles.len();
    store.profiles.retain(|profile| profile.id != request.profile_id);

    if store.profiles.len() == original_len {
        return Err("Model profile was not found.".to_string());
    }

    if store.active_profile_id.as_deref() == Some(request.profile_id.as_str())
        || !active_id_is_valid(&store)
    {
        store.active_profile_id = store.profiles.first().map(|profile| profile.id.clone());
    }

    write_profiles_file(app_data_dir, &store)?;
    Ok(result_from_store(store, None))
}

/// Tests a saved model profile and returns the refreshed profile list with probe results.
pub async fn test_model_profile(
    request: TestModelProfileRequest,
) -> Result<ModelProfilesResult, String> {
    test_model_profile_in(default_app_data_dir(), request).await
}

/// Tests a model profile using an explicit app data directory for isolated tests.
pub async fn test_model_profile_in(
    app_data_dir: impl AsRef<Path>,
    request: TestModelProfileRequest,
) -> Result<ModelProfilesResult, String> {
    let app_data_dir = app_data_dir.as_ref();
    let mut store = read_profiles_file(app_data_dir)?;
    let profile =
        resolve_test_profile(&store, request.profile.clone(), request.profile_id.clone())?;
    validate_profile(&profile)?;

    let probe_text = if let Some(mock_response) = request.mock_response {
        mock_response
    } else {
        fetch_openai_models(&profile).await?
    };
    let model_count = parse_openai_model_count(&probe_text)?;
    let now = now_rfc3339();
    let warnings = if model_count == 0 {
        vec!["The endpoint responded but did not list any models.".to_string()]
    } else {
        Vec::new()
    };
    let test_result = ModelProfileTestResult {
        profile_id: profile.id.clone(),
        status: "passed".to_string(),
        message: format!("Connected to {} model(s).", model_count),
        tested_at: now.clone(),
        model_count,
        warnings: warnings.clone(),
    };

    if let Some(existing) = store.profiles.iter_mut().find(|existing| existing.id == profile.id) {
        existing.compatibility_status = "passed".to_string();
        existing.last_tested_at = Some(now);
        existing.capability_notes = vec![test_result.message.clone()];
        existing.capability_warnings = warnings.clone();
    }

    write_profiles_file(app_data_dir, &store)?;
    Ok(result_from_store(store, Some(test_result)))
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
    validate_profile(profile)?;
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(30))
        .read_timeout(request_timeout)
        .build()
        .map_err(|error| error.to_string())?;
    let mut diagnostics = Vec::new();
    let mut active_options = options;
    let body = chat_completion_request_body(profile, messages, active_options, true);
    let (mut status, mut text) =
        post_chat_completion_stream(&client, profile, &body, timeout_message).await?;
    if !status.is_success()
        && active_options.json_response
        && profile.supports_json_response_format
        && should_retry_without_response_format(status, &text)
    {
        diagnostics.push(
            "JSON response format was rejected; retried without response_format.".to_string(),
        );
        active_options = ChatCompletionOptions { json_response: false, ..active_options };
        let fallback_body = chat_completion_request_body(profile, messages, active_options, true);
        (status, text) =
            post_chat_completion_stream(&client, profile, &fallback_body, timeout_message).await?;
    }
    if status.is_success() {
        return match parse_openai_chat_stream_content(&text) {
            Ok(content) => Ok(ChatCompletionResult {
                content,
                transport: "streaming".to_string(),
                diagnostics,
            }),
            Err(error) if should_retry_non_streaming_after_stream_parse_error(&error) => {
                diagnostics.push(
                    "Streaming response had no assistant content; retried without streaming."
                        .to_string(),
                );
                send_non_streaming_chat_completion(
                    &client,
                    profile,
                    messages,
                    active_options,
                    timeout_message,
                    diagnostics,
                )
                .await
            }
            Err(error) => Err(error),
        };
    }

    if status.as_u16() == 400 && active_options.seed.is_some() {
        let fallback_options = ChatCompletionOptions { seed: None, ..active_options };
        let fallback_body = chat_completion_request_body(profile, messages, fallback_options, true);
        let (fallback_status, fallback_text) =
            post_chat_completion_stream(&client, profile, &fallback_body, timeout_message).await?;
        diagnostics.push("Seed was rejected; retried streaming without seed.".to_string());
        if fallback_status.is_success() {
            return match parse_openai_chat_stream_content(&fallback_text) {
                Ok(content) => Ok(ChatCompletionResult {
                    content,
                    transport: "streaming".to_string(),
                    diagnostics,
                }),
                Err(error) if should_retry_non_streaming_after_stream_parse_error(&error) => {
                    diagnostics.push(
                        "Streaming response had no assistant content; retried without streaming."
                            .to_string(),
                    );
                    send_non_streaming_chat_completion(
                        &client,
                        profile,
                        messages,
                        fallback_options,
                        timeout_message,
                        diagnostics,
                    )
                    .await
                }
                Err(error) => Err(error),
            };
        }
        if should_retry_without_stream(fallback_status, &fallback_text) {
            diagnostics
                .push("Streaming request was rejected; retried without streaming.".to_string());
            return send_non_streaming_chat_completion(
                &client,
                profile,
                messages,
                fallback_options,
                timeout_message,
                diagnostics,
            )
            .await;
        }
        return Err(model_status_error(fallback_status));
    }

    if should_retry_without_stream(status, &text) {
        diagnostics.push("Streaming request was rejected; retried without streaming.".to_string());
        return send_non_streaming_chat_completion(
            &client,
            profile,
            messages,
            active_options,
            timeout_message,
            diagnostics,
        )
        .await;
    }

    Err(model_status_error(status))
}

/// Implements the chat completion request body operation for Model connection profiles.
fn chat_completion_request_body(
    profile: &ModelProfile,
    messages: &[AssistantModelMessage],
    options: ChatCompletionOptions,
    stream: bool,
) -> Value {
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
    if let Some(max_tokens) = options.max_tokens {
        body["max_tokens"] = serde_json::json!(max_tokens);
    }
    if options.json_response && profile.supports_json_response_format {
        body["response_format"] = serde_json::json!({ "type": "json_object" });
    }
    body
}

/// Sends a non-streaming chat completion request and extracts the final text.
async fn send_non_streaming_chat_completion(
    client: &reqwest::Client,
    profile: &ModelProfile,
    messages: &[AssistantModelMessage],
    options: ChatCompletionOptions,
    timeout_message: &str,
    mut diagnostics: Vec<String>,
) -> Result<ChatCompletionResult, String> {
    let body = chat_completion_request_body(profile, messages, options, false);
    let (status, text) = post_chat_completion(client, profile, &body, timeout_message).await?;
    if status.is_success() {
        let content = parse_openai_chat_content(&text)?;
        diagnostics.push("Non-streaming response parsed.".to_string());
        return Ok(ChatCompletionResult {
            content,
            transport: "non_streaming".to_string(),
            diagnostics,
        });
    }
    Err(model_status_error(status))
}

/// Posts a chat-completion request and returns status plus response text.
async fn post_chat_completion(
    client: &reqwest::Client,
    profile: &ModelProfile,
    body: &Value,
    timeout_message: &str,
) -> Result<(reqwest::StatusCode, String), String> {
    let mut request = client.post(chat_completion_url(&profile.model_service_address)).json(body);
    if let Some(api_key) = profile.api_key.as_deref().map(str::trim).filter(|key| !key.is_empty()) {
        request = request.bearer_auth(api_key);
    }
    let response = request
        .send()
        .await
        .map_err(|error| model_request_error("Model request failed", error, timeout_message))?;
    let status = response.status();
    let text = response
        .text()
        .await
        .map_err(|error| model_request_error("Model response failed", error, timeout_message))?;
    Ok((status, text))
}

/// Posts a streaming chat-completion request and accumulates response chunks.
async fn post_chat_completion_stream(
    client: &reqwest::Client,
    profile: &ModelProfile,
    body: &Value,
    timeout_message: &str,
) -> Result<(reqwest::StatusCode, String), String> {
    let mut request = client.post(chat_completion_url(&profile.model_service_address)).json(body);
    if let Some(api_key) = profile.api_key.as_deref().map(str::trim).filter(|key| !key.is_empty()) {
        request = request.bearer_auth(api_key);
    }
    let mut response = request
        .send()
        .await
        .map_err(|error| model_request_error("Model request failed", error, timeout_message))?;
    let status = response.status();
    let mut text = String::new();
    while let Some(chunk) = response.chunk().await.map_err(|error| {
        model_request_error("Model response stream failed", error, timeout_message)
    })? {
        text.push_str(&String::from_utf8_lossy(&chunk));
    }
    Ok((status, text))
}

/// Implements the parse openai model count operation for Model connection profiles.
pub fn parse_openai_model_count(raw: &str) -> Result<usize, String> {
    let parsed: Value = serde_json::from_str(raw)
        .map_err(|error| format!("Model endpoint returned invalid JSON: {error}"))?;
    Ok(parsed.get("data").and_then(Value::as_array).map(|models| models.len()).unwrap_or(0))
}

/// Implements the parse openai chat content operation for Model connection profiles.
pub fn parse_openai_chat_content(raw: &str) -> Result<String, String> {
    let parsed: Value = serde_json::from_str(raw)
        .map_err(|error| format!("Model response was not valid JSON: {error}"))?;
    let content = parsed
        .get("choices")
        .and_then(Value::as_array)
        .and_then(|choices| choices.first())
        .and_then(|choice| choice.get("message"))
        .and_then(|message| message.get("content"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|content| !content.is_empty())
        .ok_or_else(|| "Model response did not include assistant message content.".to_string())?;
    Ok(content.to_string())
}

/// Implements the parse openai chat stream content operation for Model connection profiles.
pub fn parse_openai_chat_stream_content(raw: &str) -> Result<String, String> {
    if raw.trim_start().starts_with('{') {
        return parse_openai_chat_content(raw);
    }

    let normalized = raw.replace("\r\n", "\n");
    let mut content = String::new();
    let mut saw_data = false;

    for event in normalized.split("\n\n") {
        let data_lines = event
            .lines()
            .filter_map(|line| line.strip_prefix("data:").map(str::trim_start))
            .collect::<Vec<_>>();
        if data_lines.is_empty() {
            continue;
        }
        saw_data = true;
        let data = data_lines.join("\n");
        if data.trim() == "[DONE]" {
            break;
        }
        let parsed: Value = serde_json::from_str(data.trim())
            .map_err(|error| format!("Model stream returned invalid JSON: {error}"))?;
        if let Some(delta_content) = parsed
            .get("choices")
            .and_then(Value::as_array)
            .and_then(|choices| choices.first())
            .and_then(|choice| choice.get("delta"))
            .and_then(|delta| delta.get("content"))
            .and_then(Value::as_str)
        {
            content.push_str(delta_content);
        } else if let Some(message_content) = parsed
            .get("choices")
            .and_then(Value::as_array)
            .and_then(|choices| choices.first())
            .and_then(|choice| choice.get("message"))
            .and_then(|message| message.get("content"))
            .and_then(Value::as_str)
        {
            content.push_str(message_content);
        } else if let Some(text_content) = parsed
            .get("choices")
            .and_then(Value::as_array)
            .and_then(|choices| choices.first())
            .and_then(|choice| choice.get("text"))
            .and_then(Value::as_str)
        {
            content.push_str(text_content);
        }
    }

    if !saw_data {
        return parse_openai_chat_content(raw);
    }

    let trimmed = content.trim();
    if trimmed.is_empty() {
        return Err("Model stream did not include assistant message content.".to_string());
    }
    Ok(trimmed.to_string())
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

/// Implements the should retry non streaming after stream parse error operation for Model
/// connection profiles.
fn should_retry_non_streaming_after_stream_parse_error(error: &str) -> bool {
    error.contains("Model stream did not include assistant message content")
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

/// Implements the validate profile draft operation for Model connection profiles.
fn validate_profile_draft(draft: &ModelProfileDraft) -> Result<(), String> {
    if draft.name.trim().is_empty() {
        return Err("Model profile name is required.".to_string());
    }
    if draft.model_service_address.trim().is_empty() {
        return Err("Model service address is required.".to_string());
    }
    if draft.model_name.trim().is_empty() {
        return Err("Model name is required.".to_string());
    }
    if draft.context_limit < 1024 {
        return Err("Context limit must be at least 1024 tokens.".to_string());
    }
    validate_temperature_default(draft.temperature_defaults.drafting, "Drafting temperature")?;
    validate_temperature_default(draft.temperature_defaults.editing, "Editing temperature")?;
    validate_temperature_default(draft.temperature_defaults.analysis, "Analysis temperature")?;
    validate_legacy_broad_rewrite_strategy(&draft.broad_rewrite_strategy)?;
    Ok(())
}

/// Implements the validate profile operation for Model connection profiles.
fn validate_profile(profile: &ModelProfile) -> Result<(), String> {
    if profile.model_service_address.trim().is_empty() {
        return Err("Model service address is required.".to_string());
    }
    if profile.model_name.trim().is_empty() {
        return Err("Model name is required.".to_string());
    }
    Ok(())
}

/// Implements the profile from draft operation for Model connection profiles.
fn profile_from_draft(draft: ModelProfileDraft, now: &str) -> ModelProfile {
    ModelProfile {
        id: draft.id.unwrap_or_else(|| format!("profile_{}", Uuid::new_v4())),
        name: draft.name.trim().to_string(),
        model_service_address: draft.model_service_address.trim().trim_end_matches('/').to_string(),
        model_name: draft.model_name.trim().to_string(),
        request_mode: if draft.request_mode.trim().is_empty() {
            "chat".to_string()
        } else {
            draft.request_mode.trim().to_string()
        },
        context_limit: draft.context_limit,
        api_key: draft.api_key.and_then(|key| {
            let trimmed = key.trim().to_string();
            (!trimmed.is_empty()).then_some(trimmed)
        }),
        temperature_defaults: normalize_temperature_defaults(draft.temperature_defaults),
        decomposition_enabled: draft.decomposition_enabled
            || draft.broad_rewrite_strategy.trim() == "decomposed_sections",
        broad_rewrite_strategy: "full_document_markdown".to_string(),
        supports_json_response_format: draft.supports_json_response_format,
        structured_output_reliability: "unknown".to_string(),
        long_form_suitability: "unknown".to_string(),
        capability_notes: Vec::new(),
        capability_warnings: Vec::new(),
        compatibility_status: "untested".to_string(),
        created_at: now.to_string(),
        updated_at: now.to_string(),
        last_tested_at: None,
    }
}

/// Implements the validate legacy broad rewrite strategy operation for Model connection
/// profiles.
fn validate_legacy_broad_rewrite_strategy(value: &str) -> Result<(), String> {
    match value.trim() {
        "" | "full_document_markdown" | "decomposed_sections" => Ok(()),
        _ => Err(
            "Broad rewrite strategy is a legacy field and must be full_document_markdown or decomposed_sections."
                .to_string(),
        ),
    }
}

/// Implements the validate temperature default operation for Model connection profiles.
fn validate_temperature_default(value: f32, label: &str) -> Result<(), String> {
    if !value.is_finite() || !(0.0..=2.0).contains(&value) {
        return Err(format!("{label} must be between 0 and 2."));
    }
    Ok(())
}

/// Implements the normalize temperature defaults operation for Model connection profiles.
fn normalize_temperature_defaults(defaults: TemperatureDefaults) -> TemperatureDefaults {
    TemperatureDefaults {
        drafting: round_temperature(defaults.drafting),
        editing: round_temperature(defaults.editing),
        analysis: round_temperature(defaults.analysis),
    }
}

/// Implements the round temperature operation for Model connection profiles.
fn round_temperature(value: f32) -> f32 {
    (value * 100.0).round() / 100.0
}

/// Implements the resolve test profile operation for Model connection profiles.
fn resolve_test_profile(
    store: &ModelProfilesFile,
    draft: Option<ModelProfileDraft>,
    profile_id: Option<String>,
) -> Result<ModelProfile, String> {
    if let Some(draft) = draft {
        validate_profile_draft(&draft)?;
        return Ok(profile_from_draft(draft, &now_rfc3339()));
    }
    let Some(profile_id) = profile_id else {
        return Err("Select or provide a model profile before testing it.".to_string());
    };
    store
        .profiles
        .iter()
        .find(|profile| profile.id == profile_id)
        .cloned()
        .ok_or_else(|| "Model profile was not found.".to_string())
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
    let client = reqwest::Client::builder()
        .timeout(request_timeout)
        .build()
        .map_err(|error| error.to_string())?;
    let mut request = client.get(models_url(&profile.model_service_address));
    if let Some(api_key) = profile.api_key.as_deref().map(str::trim).filter(|key| !key.is_empty()) {
        request = request.bearer_auth(api_key);
    }
    let response = request.send().await.map_err(|error| {
        model_request_error("Model profile test failed", error, timeout_message)
    })?;
    if !response.status().is_success() {
        return Err(format!("Model profile test failed with status {}.", response.status()));
    }
    response.text().await.map_err(|error| {
        model_request_error("Model profile response failed", error, timeout_message)
    })
}

/// Implements the model request error operation for Model connection profiles.
fn model_request_error(prefix: &str, error: reqwest::Error, timeout_message: &str) -> String {
    if error.is_timeout() {
        timeout_message.to_string()
    } else {
        format!("{prefix}: {error}")
    }
}

/// Implements the result from store operation for Model connection profiles.
fn result_from_store(
    store: ModelProfilesFile,
    test_result: Option<ModelProfileTestResult>,
) -> ModelProfilesResult {
    let active_profile = active_profile_from_store(&store);
    ModelProfilesResult {
        profiles: store.profiles,
        active_profile_id: store.active_profile_id,
        active_profile,
        test_result,
    }
}

/// Implements the active profile from store operation for Model connection profiles.
fn active_profile_from_store(store: &ModelProfilesFile) -> Option<ModelProfile> {
    let active_id = store.active_profile_id.as_deref()?;
    store.profiles.iter().find(|profile| profile.id == active_id).cloned()
}

/// Implements the read profiles file operation for Model connection profiles.
fn read_profiles_file(app_data_dir: impl AsRef<Path>) -> Result<ModelProfilesFile, String> {
    let path = profiles_path(app_data_dir.as_ref());
    let contents = match fs::read_to_string(path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Ok(ModelProfilesFile::default());
        }
        Err(error) => return Err(error.to_string()),
    };
    let stored: StoredModelProfiles =
        serde_json::from_str(&contents).map_err(|error| error.to_string())?;
    let mut file = match stored {
        StoredModelProfiles::Wrapped(file) => file,
        StoredModelProfiles::Legacy(profiles) => ModelProfilesFile {
            active_profile_id: profiles.first().map(|profile| profile.id.clone()),
            profiles,
        },
    };
    if !active_id_is_valid(&file) {
        file.active_profile_id = file.profiles.first().map(|profile| profile.id.clone());
    }
    Ok(file)
}

/// Implements the write profiles file operation for Model connection profiles.
fn write_profiles_file(
    app_data_dir: impl AsRef<Path>,
    store: &ModelProfilesFile,
) -> Result<(), String> {
    write_json(profiles_path(app_data_dir.as_ref()), store)
}

/// Implements the profiles path operation for Model connection profiles.
pub fn profiles_path(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join("ai").join("model-profiles.json")
}

/// Implements the active id is valid operation for Model connection profiles.
fn active_id_is_valid(store: &ModelProfilesFile) -> bool {
    match store.active_profile_id.as_deref() {
        Some(active_id) => store.profiles.iter().any(|profile| profile.id == active_id),
        None => true,
    }
}
