// Exercises the Settings backend feature through its command contracts and service tests.
/// Includes command-contract tests for Settings Management.
#[path = "command_contracts/settings_management_contract.rs"]
mod settings_management_contract;

#[cfg(test)]
/// Keeps direct settings-service tests close to the command contract coverage.
mod tests {
    use serde_json::json;
    use storytelling_ai_canvas_lib::models::settings::Settings;
    use storytelling_ai_canvas_lib::services::settings::{
        get_settings_in, reset_settings_group_in, update_settings_in,
    };

    /// Verifies settings defaults match the persisted settings contract.
    #[test]
    fn test_settings_defaults() {
        let settings = Settings::default();
        assert_eq!(settings.ai_endpoint_url, "http://localhost:8080");
        assert_eq!(settings.active_theme, "dark");
        assert_eq!(
            settings.values.get("appearance.density").and_then(|value| value.as_str()),
            Some("comfortable")
        );
    }

    /// Verifies settings persist inside the configured app data directory.
    #[test]
    fn settings_persist_in_app_data_dir() {
        let app_data = tempfile::tempdir().expect("app data");
        let mut settings = Settings::default();
        settings.values.insert("appearance.density".to_string(), json!("compact"));
        settings.values.insert("editor.fontSize".to_string(), json!(20));

        update_settings_in(app_data.path(), settings).expect("save settings");
        let loaded = get_settings_in(app_data.path()).expect("load settings");

        assert!(loaded.warnings.is_empty());
        assert_eq!(
            loaded.settings.values.get("appearance.density").and_then(|value| value.as_str()),
            Some("compact")
        );
        assert_eq!(
            loaded.settings.values.get("editor.fontSize").and_then(|value| value.as_i64()),
            Some(20)
        );
    }

    /// Verifies resetting one settings group restores that group only.
    #[test]
    fn settings_reset_group_restores_group_defaults() {
        let app_data = tempfile::tempdir().expect("app data");
        let mut settings = Settings::default();
        settings.values.insert("appearance.density".to_string(), json!("compact"));
        settings.values.insert("editor.fontSize".to_string(), json!(20));
        update_settings_in(app_data.path(), settings).expect("save settings");

        let reset = reset_settings_group_in(app_data.path(), "appearance").expect("reset group");

        assert_eq!(
            reset.settings.values.get("appearance.density").and_then(|value| value.as_str()),
            Some("comfortable")
        );
        assert_eq!(
            reset.settings.values.get("editor.fontSize").and_then(|value| value.as_i64()),
            Some(20)
        );
    }

    /// Verifies invalid persisted settings fall back to safe defaults.
    #[test]
    fn settings_invalid_values_fall_back_to_safe_defaults() {
        let app_data = tempfile::tempdir().expect("app data");
        let mut settings = Settings::default();
        settings.values.insert("appearance.density".to_string(), json!("microscopic"));
        settings.values.insert("editor.fontSize".to_string(), json!(200));
        settings.values.insert("editor.proseFont".to_string(), json!("papyrus"));

        let saved = update_settings_in(app_data.path(), settings).expect("save settings");

        assert_eq!(
            saved.settings.values.get("appearance.density").and_then(|value| value.as_str()),
            Some("comfortable")
        );
        assert_eq!(
            saved.settings.values.get("editor.fontSize").and_then(|value| value.as_i64()),
            Some(18)
        );
        assert_eq!(
            saved.settings.values.get("editor.proseFont").and_then(|value| value.as_str()),
            Some("source-serif")
        );
        assert_eq!(saved.warnings.len(), 3);
    }
}
