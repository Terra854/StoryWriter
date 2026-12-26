// Locks the Tauri command contract for Model Connection Profiles and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::ai_harness_model_connection_profiles::{
    delete_model_profile, list_model_profiles, save_model_profile, set_active_model_profile,
    test_model_profile,
};
use storytelling_ai_canvas_lib::models::ai_harness_model_connection_profiles::{
    DeleteModelProfileRequest, ListModelProfilesRequest, ModelProfileDraft,
    SaveModelProfileRequest, SetActiveModelProfileRequest, TestModelProfileRequest,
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

/// Checks that model profile commands save select and test profiles.
#[test]
fn model_profile_commands_save_select_and_test_profiles() {
    let app_data = tempfile::tempdir().expect("app data");
    std::env::set_var("STORYWRITER_APP_DATA_DIR", app_data.path());

    let saved = tauri::async_runtime::block_on(save_model_profile(
        SaveModelProfileRequest { profile: draft("Local"), make_active: true },
        None,
        None,
    ))
    .expect("save");
    let profile_id = saved.active_profile_id.expect("active profile");

    let listed = tauri::async_runtime::block_on(list_model_profiles(ListModelProfilesRequest {}))
        .expect("list");
    assert_eq!(listed.active_profile_id.as_deref(), Some(profile_id.as_str()));

    let selected =
        tauri::async_runtime::block_on(set_active_model_profile(SetActiveModelProfileRequest {
            profile_id: profile_id.clone(),
        }))
        .expect("select");
    assert_eq!(
        selected.active_profile.as_ref().map(|profile| profile.name.as_str()),
        Some("Local")
    );

    let tested = tauri::async_runtime::block_on(test_model_profile(TestModelProfileRequest {
        profile_id: Some(profile_id.clone()),
        profile: None,
        mock_response: Some(r#"{"object":"list","data":[{"id":"local-model"}]}"#.to_string()),
    }))
    .expect("test");
    assert_eq!(tested.test_result.expect("test result").status, "passed");

    let deleted = tauri::async_runtime::block_on(delete_model_profile(DeleteModelProfileRequest {
        profile_id,
    }))
    .expect("delete");
    assert!(deleted.profiles.is_empty());
    assert!(deleted.active_profile_id.is_none());
}
