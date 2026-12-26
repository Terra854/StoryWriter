//! Confirm a pinned llama.cpp identity before any operator inference or structural retry.
use super::reference_runtime::{verify_reference, ReferenceManifest};
use crate::{
    models::{
        ai_harness_assistant_chat::AssistantModelMessage, model_profile::ModelProfile,
        stress_runner_long_form_generation::RunnerExecution,
    },
    services::ai_harness::{
        execution::{AttemptRequest, ProviderEvent},
        model_client,
        model_connection_profiles::{model_profile_by_id, ChatCompletionOptions},
        operations,
    },
};
use serde_json::{json, Value};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

/// The trusted configuration is supplied by the operator, never derived from server paths.
pub struct LiveProvider {
    profile: ModelProfile,
    approved: String,
    manifest: PathBuf,
    weights: PathBuf,
    identity: ReferenceManifest,
    contacts: u64,
    started: Instant,
}

impl LiveProvider {
    /// Verify both ends before run allocation, so a bad reference cannot become a synthetic run.
    pub fn new(options: &RunnerExecution) -> Result<Self, String> {
        let started = Instant::now();
        let profile = model_profile_by_id(options.profile.as_deref().ok_or("profile_required")?)
            .map_err(|_| "profile_unavailable")?;
        let approved = options.confirm_endpoint.clone().ok_or("confirmation_required")?;
        let manifest = PathBuf::from(options.runtime_manifest.as_ref().ok_or("manifest_required")?);
        let weights = PathBuf::from(options.model_file.as_ref().ok_or("model_file_required")?);
        let identity = tauri::async_runtime::block_on(verify_reference(
            &approved,
            &profile.model_service_address,
            &profile.model_name,
            &manifest,
            &weights,
        ))?;
        Ok(Self { profile, approved, manifest, weights, identity, contacts: 2, started })
    }

    /// Do not expose local paths, credentials or raw prompts in reports.
    pub fn runtime(&self) -> Value {
        let m = &self.identity;
        json!({"runtime":m.runtime,"model_alias":m.model_alias,"build_info":m.build_info,
            "context_per_slot":m.context_per_slot,"effective_window":self.profile.context_limit.min(m.context_per_slot),
            "revision":m.revision,"quantization":m.quantization,"total_slots":m.total_slots,
            "profile_revision": crate::services::ai_harness::request_identity::fingerprint(&self.profile).ok(),
            "settings":{"temperature":0.0,"top_p":0.85,"seed":41,"stream":false,"response_format":"chapter_schema_v1",
                "context_limit":self.profile.context_limit, "decomposition_enabled":self.profile.decomposition_enabled},
            "sha256":m.sha256,"placement":null,"preflight_contacts":self.contacts,"counting_contacts":0})
    }

    /// Keep one network send per journaled attempt. Errors before dispatch never count as calls.
    pub fn provide(
        &mut self,
        _attempt: &AttemptRequest,
        prompt: &str,
    ) -> Result<Vec<ProviderEvent>, String> {
        self.provide_with_intent(prompt, || Ok(()))
    }

    /// A failed identity check or rejected budget must never leave a phantom uncertain send.
    pub(super) fn provide_with_intent(
        &mut self,
        prompt: &str,
        record_intent: impl FnOnce() -> Result<(), String>,
    ) -> Result<Vec<ProviderEvent>, String> {
        operations::checkpoint()?;
        let mut profile =
            model_profile_by_id(&self.profile.id).map_err(|_| "profile_unavailable")?;
        if profile != self.profile {
            return Err("profile_changed".into());
        }
        let checked = tauri::async_runtime::block_on(super::reference_runtime::verify_counted(
            &self.approved,
            &profile.model_service_address,
            &profile.model_name,
            &self.manifest,
            &self.weights,
            &mut self.contacts,
        ))?;
        if checked != self.identity {
            return Err("runtime_mismatch".into());
        }
        profile.context_limit = profile.context_limit.min(checked.context_per_slot);
        // Only the coordinator selects a structural repair or an uncertain retry.
        let content = prompt.to_owned();
        let messages = [AssistantModelMessage { role: "user".into(), content }];
        let mut options = ChatCompletionOptions::broad_rewrite(&profile);
        options.seed = Some(41);
        options.temperature = 0.0;
        let remaining = Duration::from_secs(1800)
            .checked_sub(self.started.elapsed())
            .ok_or("deadline_exceeded")?;
        if remaining.is_zero() {
            return Err("deadline_exceeded".into());
        }
        let (body, estimated_input) =
            model_client::reference_chapter_body(&profile, &messages, options)?;
        operations::checkpoint()?;
        record_intent()?;
        let started = Instant::now();
        let mut sent = false;
        let result = tauri::async_runtime::block_on(model_client::single_reference_attempt(
            &profile,
            &body,
            estimated_input,
            remaining.min(Duration::from_secs(300)),
            &mut sent,
        ));
        let elapsed_ms = started.elapsed().as_millis() as u64;
        let event = |event| ProviderEvent { elapsed_ms, event };
        match result {
            Ok(reply) => Ok(vec![
                event(json!({"kind":"frame","text":reply.content})),
                event(json!({"kind":"end","usage":{"input_tokens":reply.usage.input_tokens,
                    "output_tokens":reply.usage.output_tokens}})),
            ]),
            Err(reason) if !sent => Err(reason),
            Err(reason) => {
                let kind = match reason.as_str() {
                    "cancelled" => "cancel",
                    "truncated" => "length",
                    "refused" => "refusal",
                    "rejection" => "rejection",
                    "deadline_exceeded" => "timeout",
                    _ => "disconnect",
                };
                Ok(vec![event(json!({"kind":kind}))])
            }
        }
    }
}
