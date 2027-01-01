// Implements AI harness behavior for Model capability detection. Model output is parsed,
// repaired, traced, or staged so author content is never silently overwritten.
use std::path::Path;
use std::time::Duration;

use serde_json::Value;

use crate::models::ai_harness_assistant_chat::AssistantModelMessage;
use crate::models::ai_harness_model_capability_detection::{
    DetectModelCapabilitiesRequest, ModelCapabilityDetectionResult, ModelCapabilityReport,
    StructuredOutputProbeResult,
};
use crate::models::model_profile::ModelProfile;
use crate::services::ai_harness::model_connection_profiles::{
    fetch_openai_models_with_timeout, model_profile_by_id_in, parse_openai_model_count,
    send_chat_completion_with_options_and_timeout, update_tested_profile, ChatCompletionOptions,
};
use crate::services::project_store::project_lifecycle::now_rfc3339;
use crate::services::project_store::recent_projects::default_app_data_dir;

/// Defines the CAPABILITY TIMEOUT MESSAGE constant used by Model capability detection.
const CAPABILITY_TIMEOUT_MESSAGE: &str = "Capability check timed out";
/// Defines the CAPABILITY MODELS TIMEOUT constant used by Model capability detection.
const CAPABILITY_MODELS_TIMEOUT: Duration = Duration::from_secs(10);
/// Defines the CAPABILITY CHAT TIMEOUT constant used by Model capability detection.
const CAPABILITY_CHAT_TIMEOUT: Duration = Duration::from_secs(20);

/// Carries Capability Probe data across the Model capability detection backend boundary.
struct CapabilityProbe {
    claimed: Option<usize>,
    structured_output: StructuredOutputProbeResult,
    warnings: Vec<String>,
}

/// Detects model capabilities using the default app data directory.
pub async fn detect_model_capabilities(
    request: DetectModelCapabilitiesRequest,
) -> Result<ModelCapabilityDetectionResult, String> {
    detect_model_capabilities_in(default_app_data_dir()?, request).await
}

/// Detects model capabilities against a supplied app data directory for tests.
pub async fn detect_model_capabilities_in(
    app_data_dir: impl AsRef<Path>,
    request: DetectModelCapabilitiesRequest,
) -> Result<ModelCapabilityDetectionResult, String> {
    let root = app_data_dir.as_ref().to_path_buf();
    let lookup = root.clone();
    let profile_id = request.profile_id.clone();
    let profile =
        tauri::async_runtime::spawn_blocking(move || model_profile_by_id_in(lookup, &profile_id))
            .await
            .map_err(|_| "Profile lookup failed.")??;
    let result = probe_profile(&profile, request).await;
    tauri::async_runtime::spawn_blocking(move || finish_probe(&root, &profile, result))
        .await
        .map_err(|_| "Profile evidence update failed.")?
}

/// Exercise the model list and one structured trial before recording a completed check.
async fn probe_profile(
    profile: &ModelProfile,
    request: DetectModelCapabilitiesRequest,
) -> Result<ModelCapabilityReport, String> {
    let models_text = if let Some(mock_response) = request.mock_models_response {
        mock_response
    } else {
        fetch_openai_models_with_timeout(
            profile,
            CAPABILITY_MODELS_TIMEOUT,
            CAPABILITY_TIMEOUT_MESSAGE,
        )
        .await?
    };
    let model_count = parse_openai_model_count(&models_text)?;
    let chat_text = if let Some(mock_response) = request.mock_chat_response {
        mock_response
    } else {
        run_structured_output_probe(profile).await?
    };
    let now = now_rfc3339();
    let probe = parse_probe(&chat_text, profile.context_limit);
    Ok(capability_report(profile, model_count, probe, now))
}

/// The transport exposes string errors. Only its own connection, HTTP and timeout diagnostics
/// count as a failed test. Cancellation, privacy policy and local lookup errors are not evidence.
fn connection_failure(error: &str) -> bool {
    matches!(
        error,
        CAPABILITY_TIMEOUT_MESSAGE
            | "Model profile test failed. Check the selected destination and connection."
            | "Model request failed. Check the selected destination and connection."
    ) || error.starts_with("Model profile test failed with status ")
        || error.starts_with("Model request failed with status ")
}

/// Return the refreshed profile list even on a failed connection. Never persist transport
/// details, model output or a synthetic structured trial for a check that did not complete.
fn finish_probe(
    root: &Path,
    profile: &ModelProfile,
    result: Result<ModelCapabilityReport, String>,
) -> Result<ModelCapabilityDetectionResult, String> {
    let report = match result {
        Ok(report) => report,
        Err(error) if connection_failure(&error) => ModelCapabilityReport {
            model_profile_id: profile.id.clone(),
            status: "failed".into(),
            configured_context_limit: profile.context_limit,
            context_limit_claimed: None,
            context_limit_observed: None,
            structured_output: StructuredOutputProbeResult {
                readable_trials: 0,
                declared_support: None,
                valid_trials: 0,
                total_trials: 0,
                recovery_required: 0,
            },
            structured_output_reliability: "unknown".into(),
            long_form_suitability: "unknown".into(),
            capability_notes: vec![],
            warnings: vec!["Connection test failed. Check the service, model name and API key, then test again.".into()],
            tested_at: now_rfc3339(),
        },
        Err(error) => return Err(error),
    };
    let profiles_result = update_tested_profile(root, profile, |stored| {
        stored.structured_output_reliability = report.structured_output_reliability.clone();
        stored.long_form_suitability = report.long_form_suitability.clone();
        stored.capability_notes = report.capability_notes.clone();
        stored.capability_warnings = report.warnings.clone();
        stored.compatibility_status = report.status.clone();
        stored.last_tested_at = Some(report.tested_at.clone());
    })?;

    Ok(ModelCapabilityDetectionResult {
        profiles: profiles_result.profiles,
        active_profile_id: profiles_result.active_profile_id,
        active_profile: profiles_result.active_profile,
        capability_result: report,
    })
}

#[cfg(test)]
mod readiness_tests;

/// Implements the parse capability probe operation for Model capability detection.
pub fn parse_capability_probe(raw: &str, fallback_context_limit: usize) -> ModelCapabilityReport {
    let now = now_rfc3339();
    let probe = parse_probe(raw, fallback_context_limit);
    let synthetic_profile = ModelProfile {
        id: "probe".to_string(),
        name: "Probe".to_string(),
        model_service_address: String::new(),
        model_name: String::new(),
        request_mode: "chat".to_string(),
        context_limit: fallback_context_limit,
        api_key: None,
        temperature_defaults: Default::default(),
        decomposition_enabled: false,
        broad_rewrite_strategy: "full_document_markdown".to_string(),
        supports_json_response_format: true,
        structured_output_reliability: "unknown".to_string(),
        long_form_suitability: "unknown".to_string(),
        capability_notes: Vec::new(),
        capability_warnings: Vec::new(),
        compatibility_status: "untested".to_string(),
        created_at: String::new(),
        updated_at: String::new(),
        last_tested_at: None,
    };
    capability_report(&synthetic_profile, 1, probe, now)
}

/// Sends the structured-output probe used to infer model JSON support.
async fn run_structured_output_probe(profile: &ModelProfile) -> Result<String, String> {
    let messages = vec![
        AssistantModelMessage {
            role: "system".to_string(),
            content: "Return only JSON for a StoryWriter model capability probe.".to_string(),
        },
        AssistantModelMessage {
            role: "user".to_string(),
            content: "Return only a JSON object with structured_output set to true or false and warnings set to an empty list.".into(),
        },
    ];
    send_chat_completion_with_options_and_timeout(
        profile,
        &messages,
        ChatCompletionOptions {
            output_class: crate::models::context::OutputClass::Probe,
            max_tokens: Some(128),
            ..ChatCompletionOptions::deterministic_analysis()
        },
        CAPABILITY_CHAT_TIMEOUT,
        CAPABILITY_TIMEOUT_MESSAGE,
    )
    .await
}

/// Describe the single observed trial without generalizing to long-form reliability.
fn capability_report(
    profile: &ModelProfile,
    model_count: usize,
    probe: CapabilityProbe,
    tested_at: String,
) -> ModelCapabilityReport {
    let mut warnings = probe.warnings;
    if model_count == 0 {
        warnings.push("The endpoint responded but did not list any models.".into());
    }
    let structured_output = probe.structured_output;
    let structured_output_reliability =
        match (structured_output.valid_trials, structured_output.recovery_required) {
            (0, _) => "not_demonstrated",
            (1, 0) => "single_trial",
            _ => "recovered_trial",
        }
        .to_string();
    let claim = probe.claimed.map(|n| n.to_string()).unwrap_or_else(|| "none".into());
    let capability_notes = vec![
        format!("Endpoint listed {model_count} model(s)."),
        format!(
            "Configured context: {} tokens. Model claim: {claim}. Capacity unverified.",
            profile.context_limit
        ),
        format!(
            "Readable JSON: {}/{}. Structured successes: {}/{}. Recoveries: {}.",
            structured_output.readable_trials,
            structured_output.total_trials,
            structured_output.valid_trials,
            structured_output.total_trials,
            structured_output.recovery_required
        ),
        "Long-form performance has not been measured.".into(),
    ];
    ModelCapabilityReport {
        model_profile_id: profile.id.clone(),
        status: if warnings.is_empty() { "passed" } else { "warning" }.into(),
        configured_context_limit: profile.context_limit,
        context_limit_claimed: probe.claimed,
        context_limit_observed: None,
        structured_output,
        structured_output_reliability,
        long_form_suitability: "unknown".into(),
        capability_notes,
        warnings,
        tested_at,
    }
}

/// Accept a boolean declaration or the historical {ok:true} response, never just key presence.
fn parse_probe(raw: &str, _configured: usize) -> CapabilityProbe {
    let object = raw.find('{').zip(raw.rfind('}')).and_then(|(s, e)| raw.get(s..=e));
    let parsed =
        object.and_then(|s| serde_json::from_str::<Value>(s).ok()).filter(Value::is_object);
    let recovered = parsed.is_some() && object != Some(raw.trim());
    let declared_support = parsed
        .as_ref()
        .and_then(|v| v.get("structured_output"))
        .and_then(|v| v.as_bool().or_else(|| v.get("ok")?.as_bool()));
    let claimed = parsed
        .as_ref()
        .and_then(|v| v.get("context_limit_observed").or_else(|| v.get("context_limit")))
        .and_then(Value::as_u64)
        .and_then(|n| usize::try_from(n).ok())
        .filter(|n| *n > 0);
    let mut warnings = Vec::new();
    if parsed.is_none() {
        warnings.push("The model did not return parseable capability JSON.".into());
    } else if declared_support != Some(true) {
        warnings.push("Structured output was denied or not demonstrated.".into());
    }
    if recovered {
        warnings.push("Recovered capability JSON from extra model text.".into());
    }
    // Model-authored warning strings may echo private instructions or credentials.
    if parsed
        .as_ref()
        .and_then(|v| v.get("warnings"))
        .and_then(Value::as_array)
        .is_some_and(|a| !a.is_empty())
    {
        warnings.push("The model supplied additional unverified warnings.".into());
    }
    CapabilityProbe {
        claimed,
        warnings,
        structured_output: StructuredOutputProbeResult {
            readable_trials: usize::from(parsed.is_some()),
            declared_support,
            valid_trials: usize::from(declared_support == Some(true)),
            total_trials: 1,
            recovery_required: usize::from(recovered),
        },
    }
}
