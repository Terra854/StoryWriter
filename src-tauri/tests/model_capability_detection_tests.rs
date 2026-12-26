// Exercises the Model Capability Detection backend feature through its command contracts and service tests.
/// Includes command-contract tests for Model Capability Detection.
#[path = "command_contracts/model_capability_detection_contract.rs"]
mod model_capability_detection_contract;

/// Includes parser recovery tests for Model Capability Detection.
#[path = "ai_harness/model_capability_detection_parser.rs"]
mod model_capability_detection_parser;

/// Includes service-level tests for Model Capability Detection.
#[path = "ai_harness/model_capability_detection_service.rs"]
mod model_capability_detection_service;

/// A readable negative claim is not proof of structured support or context capacity.
#[test]
fn negative_probe_preserves_settings_and_invalidates_destination_evidence() {
    use storytelling_ai_canvas_lib::models::ai_harness_model_capability_detection::DetectModelCapabilitiesRequest;
    use storytelling_ai_canvas_lib::models::ai_harness_model_connection_profiles::{
        ModelProfileDraft, SaveModelProfileRequest,
    };
    use storytelling_ai_canvas_lib::services::ai_harness::{
        model_capability_detection::detect_model_capabilities_in,
        model_connection_profiles::{list_model_profiles_in, save_model_profile_in},
    };
    let root = tempfile::tempdir().unwrap();
    let mut draft: ModelProfileDraft = serde_json::from_value(serde_json::json!({
        "id":"audit", "name":"Probe", "model_service_address":"http://localhost:1111/v1",
        "model_name":"simulated", "request_mode":"chat", "context_limit":4096
    }))
    .unwrap();
    let save = |profile| {
        save_model_profile_in(root.path(), SaveModelProfileRequest { profile, make_active: true })
            .unwrap()
    };
    save(draft.clone());
    let detected = tauri::async_runtime::block_on(detect_model_capabilities_in(root.path(),
        DetectModelCapabilitiesRequest {
            profile_id:"audit".into(),
            mock_models_response:Some(r#"{"data":[{"id":"simulated"}]}"#.into()),
            mock_chat_response:Some(r#"{"structured_output":false,"context_limit_observed":999999,"warnings":["never-persist-provider-text"]}"#.into()),
        })).unwrap();
    let evidence = detected.capability_result;
    let persisted = list_model_profiles_in(root.path()).unwrap().active_profile.unwrap();
    assert_eq!(persisted.context_limit, 4096);
    assert_eq!(evidence.structured_output.valid_trials, 0);
    let report = serde_json::to_value(&evidence).unwrap();
    assert_eq!(report["structured_output"]["readable_trials"], 1);
    assert_eq!(report["structured_output"]["total_trials"], 1);
    assert_eq!(report["structured_output"]["declared_support"], false);
    assert_eq!(report["context_limit_claimed"], 999999);
    assert!(report["context_limit_observed"].is_null());
    assert_eq!(evidence.long_form_suitability, "unknown");
    assert!(!serde_json::to_string(&persisted).unwrap().contains("never-persist-provider-text"));

    draft.model_service_address = "http://localhost:2222/v1".into();
    let changed = save(draft).active_profile.unwrap();
    assert_eq!(changed.compatibility_status, "untested");
    assert!(changed.last_tested_at.is_none());
    assert!(changed.capability_notes.is_empty());
}
