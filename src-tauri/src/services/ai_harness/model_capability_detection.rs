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
    send_chat_completion_with_options_and_timeout, update_model_profile_in, ChatCompletionOptions,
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
    context_limit_observed: usize,
    structured_output: StructuredOutputProbeResult,
    warnings: Vec<String>,
}

/// Detects model capabilities using the default app data directory.
pub async fn detect_model_capabilities(
    request: DetectModelCapabilitiesRequest,
) -> Result<ModelCapabilityDetectionResult, String> {
    detect_model_capabilities_in(default_app_data_dir(), request).await
}

/// Detects model capabilities against a supplied app data directory for tests.
pub async fn detect_model_capabilities_in(
    app_data_dir: impl AsRef<Path>,
    request: DetectModelCapabilitiesRequest,
) -> Result<ModelCapabilityDetectionResult, String> {
    let app_data_dir = app_data_dir.as_ref();
    let profile = model_profile_by_id_in(app_data_dir, &request.profile_id)?;
    let models_text = if let Some(mock_response) = request.mock_models_response {
        mock_response
    } else {
        fetch_openai_models_with_timeout(
            &profile,
            CAPABILITY_MODELS_TIMEOUT,
            CAPABILITY_TIMEOUT_MESSAGE,
        )
        .await?
    };
    let model_count = parse_openai_model_count(&models_text)?;
    let chat_text = if let Some(mock_response) = request.mock_chat_response {
        mock_response
    } else {
        run_structured_output_probe(&profile).await?
    };
    let now = now_rfc3339();
    let probe = parse_probe(&chat_text, profile.context_limit);
    let report = capability_report(&profile, model_count, probe, now);
    let profiles_result = update_model_profile_in(app_data_dir, &profile.id, |stored| {
        stored.context_limit = report.context_limit_observed;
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
            content: format!(
                "Return JSON with keys context_limit_observed, structured_output, warnings. Use context_limit_observed near {}.",
                profile.context_limit
            ),
        },
    ];
    send_chat_completion_with_options_and_timeout(
        profile,
        &messages,
        ChatCompletionOptions::deterministic_analysis(),
        CAPABILITY_CHAT_TIMEOUT,
        CAPABILITY_TIMEOUT_MESSAGE,
    )
    .await
}

/// Implements the capability report operation for Model capability detection.
fn capability_report(
    profile: &ModelProfile,
    model_count: usize,
    probe: CapabilityProbe,
    tested_at: String,
) -> ModelCapabilityReport {
    let structured_output_reliability =
        reliability_label(&probe.structured_output, &probe.warnings);
    let long_form_suitability = long_form_label(probe.context_limit_observed);
    let mut warnings = probe.warnings;
    if model_count == 0 {
        warnings.push("The endpoint responded but did not list any models.".to_string());
    }
    if probe.context_limit_observed < 8192 {
        warnings.push("Observed context is small for long-form writing workflows.".to_string());
    }
    let status = if warnings.is_empty() { "passed" } else { "warning" }.to_string();
    let capability_notes = vec![
        format!("Endpoint listed {} model(s).", model_count),
        format!("Observed context limit: {} tokens.", probe.context_limit_observed),
        format!("Structured output reliability: {}.", structured_output_reliability),
        format!("Long-form suitability: {}.", long_form_suitability),
    ];

    ModelCapabilityReport {
        model_profile_id: profile.id.clone(),
        status,
        context_limit_observed: probe.context_limit_observed,
        structured_output: probe.structured_output,
        structured_output_reliability,
        long_form_suitability,
        capability_notes,
        warnings,
        tested_at,
    }
}

/// Implements the parse probe operation for Model capability detection.
fn parse_probe(raw: &str, fallback_context_limit: usize) -> CapabilityProbe {
    let Some(json_text) = extract_json_object(raw) else {
        return CapabilityProbe {
            context_limit_observed: fallback_context_limit,
            structured_output: StructuredOutputProbeResult {
                valid_trials: 0,
                total_trials: 1,
                recovery_required: 1,
            },
            warnings: vec!["The model did not return parseable capability JSON.".to_string()],
        };
    };
    let recovered = json_text.trim() != raw.trim();
    let parsed: Value = match serde_json::from_str(&json_text) {
        Ok(parsed) => parsed,
        Err(error) => {
            return CapabilityProbe {
                context_limit_observed: fallback_context_limit,
                structured_output: StructuredOutputProbeResult {
                    valid_trials: 0,
                    total_trials: 1,
                    recovery_required: 1,
                },
                warnings: vec![format!("Capability JSON could not be parsed: {error}")],
            };
        }
    };
    let context_limit_observed = parsed
        .get("context_limit_observed")
        .or_else(|| parsed.get("context_limit"))
        .and_then(Value::as_u64)
        .map(|limit| limit as usize)
        .unwrap_or(fallback_context_limit);
    let mut warnings = parsed
        .get("warnings")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::trim)
                .filter(|warning| !warning.is_empty())
                .map(ToString::to_string)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    if recovered {
        warnings.push("Recovered capability JSON from extra model text.".to_string());
    }
    let valid = parsed.get("structured_output").is_some();

    CapabilityProbe {
        context_limit_observed,
        structured_output: StructuredOutputProbeResult {
            valid_trials: usize::from(valid),
            total_trials: 1,
            recovery_required: usize::from(recovered),
        },
        warnings,
    }
}

/// Implements the extract json object operation for Model capability detection.
fn extract_json_object(raw: &str) -> Option<String> {
    let start = raw.find('{')?;
    let end = raw.rfind('}')?;
    (end >= start).then(|| raw[start..=end].to_string())
}

/// Implements the reliability label operation for Model capability detection.
fn reliability_label(
    structured_output: &StructuredOutputProbeResult,
    warnings: &[String],
) -> String {
    if structured_output.valid_trials == structured_output.total_trials
        && structured_output.recovery_required == 0
        && warnings.is_empty()
    {
        return "high".to_string();
    }
    if structured_output.valid_trials > 0 {
        return "medium".to_string();
    }
    "low".to_string()
}

/// Implements the long form label operation for Model capability detection.
fn long_form_label(context_limit: usize) -> String {
    if context_limit >= 32768 {
        "good".to_string()
    } else if context_limit >= 8192 {
        "limited".to_string()
    } else {
        "poor".to_string()
    }
}
