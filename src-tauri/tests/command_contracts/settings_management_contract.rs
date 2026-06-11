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
