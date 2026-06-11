// Exercises Model Connection Profiles service behavior below the Tauri command layer.
use std::fs;

use storytelling_ai_canvas_lib::models::ai_harness_model_connection_profiles::{
    DeleteModelProfileRequest, ModelProfileDraft, SaveModelProfileRequest,
    SetActiveModelProfileRequest,
};
use storytelling_ai_canvas_lib::services::ai_harness::model_connection_profiles::{
    delete_model_profile_in, list_model_profiles_in, save_model_profile_in,
    set_active_model_profile_in,
};

/// Builds a draft fixture used by this test module.
fn draft(name: &str, endpoint: &str, model: &str) -> ModelProfileDraft {
    ModelProfileDraft {
        id: None,
        name: name.to_string(),
        model_service_address: endpoint.to_string(),
        model_name: model.to_string(),
        request_mode: "chat".to_string(),
        context_limit: 32768,
        api_key: None,
        temperature_defaults: Default::default(),
        decomposition_enabled: false,
        broad_rewrite_strategy: "full_document_markdown".to_string(),
        supports_json_response_format: true,
    }
}

/// Checks that model profiles persist and switch active profile.
#[test]
fn model_profiles_persist_and_switch_active_profile() {
    let app_data = tempfile::tempdir().expect("app data");

    let local = save_model_profile_in(
        app_data.path(),
        SaveModelProfileRequest {
            profile: ModelProfileDraft {
                decomposition_enabled: true,
                ..draft("Local", "http://localhost:1234/v1", "local-model")
            },
            make_active: true,
        },
    )
    .expect("save local");
    let local_id = local.active_profile_id.expect("active id");

    let hosted = save_model_profile_in(
        app_data.path(),
        SaveModelProfileRequest {
            profile: draft("Hosted", "https://api.example.test/v1", "hosted-model"),
            make_active: false,
        },
    )
    .expect("save hosted");
    let hosted_id =
        hosted.profiles.iter().find(|profile| profile.name == "Hosted").expect("hosted").id.clone();

    assert_eq!(hosted.profiles.len(), 2);
    assert_eq!(hosted.active_profile_id.as_deref(), Some(local_id.as_str()));
    assert!(
        hosted
            .profiles
            .iter()
            .find(|profile| profile.id == local_id)
            .expect("local")
            .decomposition_enabled
    );
    let hosted_profile =
        hosted.profiles.iter().find(|profile| profile.id == hosted_id).expect("hosted profile");
    assert_eq!(hosted_profile.broad_rewrite_strategy, "full_document_markdown");
    assert!(hosted_profile.supports_json_response_format);

    let switched = set_active_model_profile_in(
        app_data.path(),
        SetActiveModelProfileRequest { profile_id: hosted_id.clone() },
    )
    .expect("set active");

    assert_eq!(switched.active_profile_id.as_deref(), Some(hosted_id.as_str()));
    assert_eq!(
        list_model_profiles_in(app_data.path())
            .expect("reload")
            .active_profile
            .expect("active")
            .model_name,
        "hosted-model"
    );
}

/// Checks that model profiles persist behavior settings.
#[test]
fn model_profiles_persist_behavior_settings() {
    let app_data = tempfile::tempdir().expect("app data");

    let saved = save_model_profile_in(
        app_data.path(),
        SaveModelProfileRequest {
            profile: ModelProfileDraft {
                broad_rewrite_strategy: "decomposed_sections".to_string(),
                supports_json_response_format: false,
                ..draft("Local", "http://localhost:1234/v1", "local-model")
            },
            make_active: true,
        },
    )
    .expect("save behavior settings");

    let profile = saved.active_profile.expect("active profile");
    assert!(profile.decomposition_enabled);
    assert_eq!(profile.broad_rewrite_strategy, "full_document_markdown");
    assert!(!profile.supports_json_response_format);

    let reloaded = list_model_profiles_in(app_data.path()).expect("reload profiles");
    let profile = reloaded.active_profile.expect("reloaded active profile");
    assert!(profile.decomposition_enabled);
    assert_eq!(profile.broad_rewrite_strategy, "full_document_markdown");
    assert!(!profile.supports_json_response_format);
}

/// Checks that model profiles delete and repair active profile.
#[test]
fn model_profiles_delete_and_repair_active_profile() {
    let app_data = tempfile::tempdir().expect("app data");

    let first = save_model_profile_in(
        app_data.path(),
        SaveModelProfileRequest {
            profile: draft("First", "http://localhost:1234/v1", "first-model"),
            make_active: true,
        },
    )
    .expect("save first");
    let first_id = first.active_profile_id.expect("first active");

    let second = save_model_profile_in(
        app_data.path(),
        SaveModelProfileRequest {
            profile: draft("Second", "http://localhost:1235/v1", "second-model"),
            make_active: true,
        },
    )
    .expect("save second");
    let second_id = second.active_profile_id.expect("second active");

    let deleted = delete_model_profile_in(
        app_data.path(),
        DeleteModelProfileRequest { profile_id: second_id },
    )
    .expect("delete active");

    assert_eq!(deleted.profiles.len(), 1);
    assert_eq!(deleted.active_profile_id.as_deref(), Some(first_id.as_str()));
    assert_eq!(
        list_model_profiles_in(app_data.path())
            .expect("reload")
            .profiles
            .first()
            .expect("remaining")
            .name,
        "First"
    );
}

/// Checks that model profiles require endpoint and model name.
#[test]
fn model_profiles_require_endpoint_and_model_name() {
    let app_data = tempfile::tempdir().expect("app data");

    let error = save_model_profile_in(
        app_data.path(),
        SaveModelProfileRequest { profile: draft("Broken", "", ""), make_active: true },
    )
    .expect_err("validation error");

    assert!(error.contains("Model service address is required"));
}

/// Checks that model profiles ignore project local profile files.
#[test]
fn model_profiles_ignore_project_local_profile_files() {
    let app_data = tempfile::tempdir().expect("app data");
    let project = tempfile::tempdir().expect("project");
    let project_profile_dir = project.path().join("ai");
    fs::create_dir_all(&project_profile_dir).expect("profile dir");
    fs::write(
        project_profile_dir.join("model-profiles.json"),
        r#"{"active_profile_id":"project-profile","profiles":[{"id":"project-profile","name":"Project Local","model_service_address":"http://localhost:1234/v1","model_name":"project-model","request_mode":"chat","context_limit":32768,"api_key":null,"temperature_defaults":{"drafting":0.8,"editing":0.45,"analysis":0.2},"structured_output_reliability":"unknown","long_form_suitability":"unknown","capability_notes":[],"compatibility_status":"passed","created_at":"2026-05-17T00:00:00Z","updated_at":"2026-05-17T00:00:00Z","last_tested_at":null}]}"#,
    )
    .expect("project profile file");

    let listed = list_model_profiles_in(app_data.path()).expect("list app profiles");

    assert!(listed.profiles.is_empty());
    assert!(listed.active_profile_id.is_none());
}
