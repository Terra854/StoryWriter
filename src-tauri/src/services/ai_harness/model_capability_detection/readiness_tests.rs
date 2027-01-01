//! Exercise the Settings probe completion boundary without a live endpoint or a real API key.
use super::*;
use crate::models::ai_harness_model_connection_profiles::SaveModelProfileRequest;
use crate::services::ai_harness::model_connection_profiles::{
    profiles_path, save_model_profile_in, update_model_profile_in,
};

/// Establish prior success so a failure must replace actual evidence on disk.
fn checked_profile(root: &Path) -> ModelProfile {
    let profile = serde_json::from_value(serde_json::json!({
        "id":"checked", "name":"Checked", "model_service_address":"http://localhost:1234/v1",
        "model_name":"local", "request_mode":"chat", "context_limit":8192
    }))
    .unwrap();
    save_model_profile_in(root, SaveModelProfileRequest { profile, make_active: true }).unwrap();
    update_model_profile_in(root, "checked", |saved| {
        saved.compatibility_status = "passed".into();
        saved.last_tested_at = Some("2026-01-01T00:00:00Z".into());
        saved.capability_notes = vec!["Prior success".into()];
        saved.structured_output_reliability = "single_trial".into();
    })
    .unwrap();
    model_profile_by_id_in(root, "checked").unwrap()
}

/// A transport failure is a completed check. Return the fresh profile to the UI and persist
/// a safe diagnostic only. A future successful test can make that exact model usable again.
#[test]
fn connection_failure_replaces_a_prior_pass_and_a_later_probe_can_recover() {
    for error in [
        "Model profile test failed. Check the selected destination and connection.",
        "Model request failed. Check the selected destination and connection.",
        "Model profile test failed with status 401 Unauthorized.",
        "Model request failed with status 503 Service Unavailable.",
        CAPABILITY_TIMEOUT_MESSAGE,
    ] {
        let app = tempfile::tempdir().unwrap();
        let tested = checked_profile(app.path());
        let result = finish_probe(app.path(), &tested, Err(error.into())).unwrap();
        assert_eq!(result.capability_result.status, "failed");
        assert_eq!(result.capability_result.structured_output.total_trials, 0);
        assert_eq!(result.active_profile.unwrap().compatibility_status, "failed");
        let failed = model_profile_by_id_in(app.path(), "checked").unwrap();
        assert_eq!(failed.compatibility_status, "failed");
        assert!(failed.capability_notes.is_empty());
        assert_eq!(failed.structured_output_reliability, "unknown");
        assert!(!std::fs::read_to_string(profiles_path(app.path())).unwrap().contains(error));

        let retry = tauri::async_runtime::block_on(detect_model_capabilities_in(
            app.path(),
            DetectModelCapabilitiesRequest {
                profile_id: "checked".into(),
                mock_models_response: Some(r#"{"data":[{"id":"local"}]}"#.into()),
                mock_chat_response: Some(r#"{"structured_output":true,"warnings":[]}"#.into()),
            },
        ))
        .unwrap();
        assert_eq!(retry.capability_result.status, "passed");
        assert_eq!(retry.active_profile.unwrap().compatibility_status, "passed");
    }
}

/// A cancelled, locally blocked or invalid trial must not erase an earlier valid check.
#[test]
fn local_errors_are_not_connection_evidence() {
    let app = tempfile::tempdir().unwrap();
    let tested = checked_profile(app.path());
    let file = profiles_path(app.path());
    let before = std::fs::read(&file).unwrap();
    for reason in ["cancelled", "network_denied", "model_access_disabled", "invalid_response"] {
        assert_eq!(finish_probe(app.path(), &tested, Err(reason.into())).unwrap_err(), reason);
        assert_eq!(std::fs::read(&file).unwrap(), before);
    }
}

/// Guard settings, prior evidence and private credentials, including edits that keep the
/// same endpoint and model ID. A stale result must leave the replacement byte-for-byte intact.
#[test]
fn stale_connection_failure_cannot_override_edited_settings_or_a_newer_test() {
    let app = tempfile::tempdir().unwrap();
    let tested = checked_profile(app.path());
    let file = profiles_path(app.path());
    let stale = |snapshot: &ModelProfile| {
        let before = std::fs::read(&file).unwrap();
        assert!(finish_probe(app.path(), snapshot, Err(CAPABILITY_TIMEOUT_MESSAGE.into()))
            .unwrap_err()
            .contains("Profile changed"));
        assert_eq!(std::fs::read(&file).unwrap(), before);
    };
    let mut old_key = tested.clone();
    old_key.api_key = Some("simulated-previous-key".into());
    stale(&old_key);
    update_model_profile_in(app.path(), "checked", |profile| {
        profile.supports_json_response_format = !profile.supports_json_response_format;
    })
    .unwrap();
    stale(&tested);
    let next = model_profile_by_id_in(app.path(), "checked").unwrap();
    update_model_profile_in(app.path(), "checked", |profile| {
        profile.last_tested_at = Some("2026-01-02T00:00:00Z".into());
    })
    .unwrap();
    stale(&next);
}
