// Locks the Tauri command contract for Settings Management and protects the payload shape
// consumed by the TypeScript frontend.
use std::sync::Mutex;

use serde_json::json;
use storytelling_ai_canvas_lib::cmd::settings::{
    get_settings, reset_settings_group, update_settings,
};
use storytelling_ai_canvas_lib::models::settings::Settings;

/// Shares ENV LOCK across tests that need serialized access to global process state.
static ENV_LOCK: Mutex<()> = Mutex::new(());

/// Checks that settings commands persist and reset app preferences.
#[test]
fn settings_commands_persist_and_reset_app_preferences() {
    let _guard = ENV_LOCK.lock().expect("env lock");
    let app_data = tempfile::tempdir().expect("app data");
    std::env::set_var("STORYWRITER_APP_DATA_DIR", app_data.path());

    let mut settings = get_settings().expect("get settings").settings;
    settings.values.insert("appearance.theme".to_string(), json!("light"));
    settings.values.insert("appearance.density".to_string(), json!("compact"));

    let saved = update_settings(settings).expect("update settings");
    assert_eq!(
        saved.settings.values.get("appearance.theme").and_then(|value| value.as_str()),
        Some("light")
    );
    assert_eq!(saved.settings.active_theme, "light");

    let loaded = get_settings().expect("reload settings");
    assert_eq!(
        loaded.settings.values.get("appearance.density").and_then(|value| value.as_str()),
        Some("compact")
    );

    let reset = reset_settings_group("appearance".to_string()).expect("reset appearance");
    assert_eq!(
        reset.settings.values.get("appearance.theme").and_then(|value| value.as_str()),
        Some("dark")
    );
    assert_eq!(
        reset.settings.values.get("appearance.density").and_then(|value| value.as_str()),
        Some("comfortable")
    );

    std::env::remove_var("STORYWRITER_APP_DATA_DIR");
}

/// Checks that settings command returns warnings for invalid values.
#[test]
fn settings_command_returns_warnings_for_invalid_values() {
    let _guard = ENV_LOCK.lock().expect("env lock");
    let app_data = tempfile::tempdir().expect("app data");
    std::env::set_var("STORYWRITER_APP_DATA_DIR", app_data.path());

    let mut settings = Settings::default();
    settings.values.insert("appearance.theme".to_string(), json!("broken"));

    let saved = update_settings(settings).expect("update invalid settings");
    assert_eq!(
        saved.settings.values.get("appearance.theme").and_then(|value| value.as_str()),
        Some("dark")
    );
    assert!(saved.warnings.iter().any(|warning| warning.contains("appearance.theme")));

    std::env::remove_var("STORYWRITER_APP_DATA_DIR");
}

/// The real admission boundary must run before either simulated transport or profile discovery.
#[tokio::test]
async fn local_only_blocks_model_attempts_and_discovery_before_any_contact() {
    use std::sync::Arc;
    use storytelling_ai_canvas_lib::services::ai_harness::{
        execution::{AttemptProvider, AttemptRequest, ProviderEvent},
        model_client::{fetch_openai_models, send_chat_completion, with_provider},
    };
    /// Any call to observe_request also counts as a disclosure to the transport.
    struct Denied;
    impl AttemptProvider for Denied {
        fn observe_request(&mut self, _: &serde_json::Value) {
            panic!("provider saw content")
        }
        fn provide(&mut self, _: &AttemptRequest) -> Result<Vec<ProviderEvent>, String> {
            panic!("unexpected dispatch")
        }
    }
    let _guard = ENV_LOCK.lock().unwrap();
    let tmp = tempfile::tempdir().unwrap();
    std::env::set_var("STORYWRITER_APP_DATA_DIR", tmp.path());
    let mut settings = Settings::default();
    settings.values.insert("privacy.localOnly".into(), json!(true));
    update_settings(settings).unwrap();
    let profile:storytelling_ai_canvas_lib::models::model_profile::ModelProfile=serde_json::from_value(json!({
        "id":"test","name":"Test","model_service_address":"http://127.0.0.1:8080/v1","context_limit":32768,
        "request_mode":"chat","model_name":"unused"
    })).unwrap();
    let messages =
        vec![serde_json::from_value(json!({"role":"user","content":"Synthetic"})).unwrap()];
    with_provider(profile.clone(), Arc::new(Mutex::new(Denied)), async {
        for corrupt in [false, true] {
            if corrupt {
                std::fs::write(tmp.path().join("settings.json"), "{").unwrap();
            }
            for error in [
                send_chat_completion(&profile, &messages).await.unwrap_err(),
                fetch_openai_models(&profile).await.unwrap_err(),
            ] {
                assert!(error.contains("Local-only"), "{error}");
            }
        }
    })
    .await;
    std::env::remove_var("STORYWRITER_APP_DATA_DIR");
}
