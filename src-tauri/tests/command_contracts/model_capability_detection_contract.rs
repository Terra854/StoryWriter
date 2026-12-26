// Locks the Tauri command contract for Model Capability Detection and protects the payload
// shape consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::ai_harness_model_capability_detection::detect_model_capabilities;
use storytelling_ai_canvas_lib::cmd::ai_harness_model_connection_profiles::save_model_profile;
use storytelling_ai_canvas_lib::models::ai_harness_model_capability_detection::DetectModelCapabilitiesRequest;
use storytelling_ai_canvas_lib::models::ai_harness_model_connection_profiles::{
    ModelProfileDraft, SaveModelProfileRequest,
};

/// Builds a draft fixture used by this test module.
fn draft() -> ModelProfileDraft {
    ModelProfileDraft {
        id: None,
        name: "Local".to_string(),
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

/// Checks that model capability detection command updates selected profile.
#[test]
fn model_capability_detection_command_updates_selected_profile() {
    let app_data = tempfile::tempdir().expect("app data");
    std::env::set_var("STORYWRITER_APP_DATA_DIR", app_data.path());
    let saved = tauri::async_runtime::block_on(save_model_profile(
        SaveModelProfileRequest { profile: draft(), make_active: true },
        None,
        None,
    ))
    .expect("save");
    let profile_id = saved.active_profile_id.expect("active profile");

    let result =
        tauri::async_runtime::block_on(detect_model_capabilities(DetectModelCapabilitiesRequest {
            profile_id: profile_id.clone(),
            mock_models_response: Some(
                r#"{"object":"list","data":[{"id":"local-model"}]}"#.to_string(),
            ),
            mock_chat_response: Some(
                r#"{"context_limit_observed":32768,"structured_output":{"ok":true},"warnings":[]}"#
                    .to_string(),
            ),
        }))
        .expect("detect");

    assert_eq!(result.capability_result.model_profile_id, profile_id);
    assert_eq!(result.capability_result.structured_output.valid_trials, 1);
    assert_eq!(
        result
            .profiles
            .iter()
            .find(|profile| profile.id == profile_id)
            .expect("profile")
            .structured_output_reliability,
        "single_trial"
    );
}
