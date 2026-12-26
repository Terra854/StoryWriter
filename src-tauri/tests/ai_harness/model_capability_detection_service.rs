// Exercises Model Capability Detection service behavior below the Tauri command layer.
use std::io::Write;
use std::net::TcpListener;
use std::thread;
use std::time::Duration;

use storytelling_ai_canvas_lib::models::ai_harness_model_capability_detection::DetectModelCapabilitiesRequest;
use storytelling_ai_canvas_lib::models::ai_harness_model_connection_profiles::{
    ModelProfileDraft, SaveModelProfileRequest,
};
use storytelling_ai_canvas_lib::models::model_profile::ModelProfile;
use storytelling_ai_canvas_lib::services::ai_harness::model_capability_detection::detect_model_capabilities_in;
use storytelling_ai_canvas_lib::services::ai_harness::model_connection_profiles::{
    fetch_openai_models_with_timeout, list_model_profiles_in, save_model_profile_in,
};

/// Builds a draft fixture used by this test module.
fn draft(name: &str) -> ModelProfileDraft {
    ModelProfileDraft {
        id: None,
        name: name.to_string(),
        model_service_address: "http://localhost:1234/v1".to_string(),
        model_name: "local-model".to_string(),
        request_mode: "chat".to_string(),
        context_limit: 32768,
        api_key: None,
        temperature_defaults: Default::default(),
        decomposition_enabled: false,
        broad_rewrite_strategy: "full_document_markdown".to_string(),
        supports_json_response_format: true,
    }
}

/// Checks that capability detection persists profile capability notes.
#[test]
fn capability_detection_persists_profile_capability_notes() {
    let app_data = tempfile::tempdir().expect("app data");
    let saved = save_model_profile_in(
        app_data.path(),
        SaveModelProfileRequest { profile: draft("Local"), make_active: true },
    )
    .expect("save");
    let profile_id = saved.active_profile_id.expect("active profile");

    let detected = tauri::async_runtime::block_on(detect_model_capabilities_in(
        app_data.path(),
        DetectModelCapabilitiesRequest {
            profile_id: profile_id.clone(),
            mock_models_response: Some(
                r#"{"object":"list","data":[{"id":"local-model"}]}"#.to_string(),
            ),
            mock_chat_response: Some(
                r#"{"context_limit_observed":65536,"structured_output":{"ok":true},"warnings":[]}"#
                    .to_string(),
            ),
        },
    ))
    .expect("detect");

    assert_eq!(detected.capability_result.status, "passed");
    assert_eq!(detected.capability_result.context_limit_claimed, Some(65536));
    assert_eq!(detected.capability_result.context_limit_observed, None);
    assert_eq!(detected.capability_result.structured_output_reliability, "single_trial");
    assert_eq!(detected.capability_result.long_form_suitability, "unknown");

    let reloaded = list_model_profiles_in(app_data.path()).expect("reload");
    let profile = reloaded.active_profile.expect("active profile");
    assert_eq!(profile.context_limit, 32768);
    assert_eq!(profile.structured_output_reliability, "single_trial");
    assert_eq!(profile.long_form_suitability, "unknown");
    assert_eq!(profile.compatibility_status, "passed");
    assert!(profile.capability_warnings.is_empty());
    assert!(profile.capability_notes.iter().any(|note| note.contains("Configured context")));
}

/// Checks that capability detection persists warning reasons.
#[test]
fn capability_detection_persists_warning_reasons() {
    let app_data = tempfile::tempdir().expect("app data");
    let saved = save_model_profile_in(
        app_data.path(),
        SaveModelProfileRequest { profile: draft("Local"), make_active: true },
    )
    .expect("save");
    let profile_id = saved.active_profile_id.expect("active profile");

    let detected = tauri::async_runtime::block_on(detect_model_capabilities_in(
        app_data.path(),
        DetectModelCapabilitiesRequest {
            profile_id,
            mock_models_response: Some(
                r#"{"object":"list","data":[{"id":"local-model"}]}"#.to_string(),
            ),
            mock_chat_response: Some(
                r#"Here is the check: {"context_limit_observed":32768,"structured_output":{"ok":true},"warnings":[]}."#
                    .to_string(),
            ),
        },
    ))
    .expect("detect");

    assert_eq!(detected.capability_result.status, "warning");
    assert!(detected
        .capability_result
        .warnings
        .iter()
        .any(|warning| warning.contains("Recovered capability JSON")));

    let profile = list_model_profiles_in(app_data.path())
        .expect("reload")
        .active_profile
        .expect("active profile");
    assert_eq!(profile.compatibility_status, "warning");
    assert!(profile
        .capability_warnings
        .iter()
        .any(|warning| warning.contains("Recovered capability JSON")));
}

/// Checks that capability probe timeout reports short message.
#[test]
fn capability_probe_timeout_reports_short_message() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind slow endpoint");
    let address = listener.local_addr().expect("local address");
    let server = thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            thread::sleep(Duration::from_millis(150));
            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n{}");
        }
    });
    let profile = ModelProfile {
        id: "profile-timeout".to_string(),
        name: "Slow Local".to_string(),
        model_service_address: format!("http://{address}"),
        model_name: "local-model".to_string(),
        request_mode: "chat".to_string(),
        context_limit: 32768,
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
        created_at: "2026-05-17T00:00:00Z".to_string(),
        updated_at: "2026-05-17T00:00:00Z".to_string(),
        last_tested_at: None,
    };

    let error = tauri::async_runtime::block_on(fetch_openai_models_with_timeout(
        &profile,
        Duration::from_millis(20),
        "Capability check timed out",
    ))
    .expect_err("slow endpoint should time out");

    assert_eq!(error, "Capability check timed out");
    server.join().expect("slow endpoint server");
}
