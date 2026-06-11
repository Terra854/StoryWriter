// Implements backend service logic for Settings. Service modules own business rules so command
// handlers remain small and predictable.
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::models::settings::{default_settings_values, Settings, SettingsResponse};
use crate::services::project_store::json_store::{read_json, write_json};
use crate::services::project_store::recent_projects::default_app_data_dir;

/// Implements the settings path operation for Settings.
pub fn settings_path(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join("settings.json")
}

/// Implements the get settings operation for Settings.
pub fn get_settings() -> Result<SettingsResponse, String> {
    get_settings_in(default_app_data_dir())
}

/// Implements the get settings in operation for Settings.
pub fn get_settings_in(app_data_dir: impl AsRef<Path>) -> Result<SettingsResponse, String> {
    let (settings, warnings) = read_settings_file(app_data_dir.as_ref())?;
    Ok(SettingsResponse { settings, warnings })
}

/// Implements the update settings operation for Settings.
pub fn update_settings(settings: Settings) -> Result<SettingsResponse, String> {
    update_settings_in(default_app_data_dir(), settings)
}

/// Implements the update settings in operation for Settings.
pub fn update_settings_in(
    app_data_dir: impl AsRef<Path>,
    settings: Settings,
) -> Result<SettingsResponse, String> {
    let app_data_dir = app_data_dir.as_ref();
    let (normalized, warnings) = normalize_settings(settings);
    write_json(settings_path(app_data_dir), &normalized)?;
    Ok(SettingsResponse { settings: normalized, warnings })
}

/// Implements the reset settings group operation for Settings.
pub fn reset_settings_group(group: &str) -> Result<SettingsResponse, String> {
    reset_settings_group_in(default_app_data_dir(), group)
}

/// Implements the reset settings group in operation for Settings.
pub fn reset_settings_group_in(
    app_data_dir: impl AsRef<Path>,
    group: &str,
) -> Result<SettingsResponse, String> {
    let app_data_dir = app_data_dir.as_ref();
    let (mut settings, mut warnings) = read_settings_file(app_data_dir)?;
    let defaults = default_settings_values();
    let prefix = format!("{group}.");
    let default_keys = defaults.keys().cloned().collect::<BTreeSet<_>>();
    let mut reset_count = 0usize;

    settings.values.retain(|key, _| !key.starts_with(&prefix) || default_keys.contains(key));
    for (key, value) in defaults {
        if key.starts_with(&prefix) {
            settings.values.insert(key, value);
            reset_count += 1;
        }
    }

    if reset_count == 0 {
        warnings.push(format!("No settings group named '{group}' exists."));
    }

    let (settings, extra_warnings) = normalize_settings(settings);
    warnings.extend(extra_warnings);
    write_json(settings_path(app_data_dir), &settings)?;
    Ok(SettingsResponse { settings, warnings })
}

/// Implements the read settings file operation for Settings.
fn read_settings_file(app_data_dir: &Path) -> Result<(Settings, Vec<String>), String> {
    let path = settings_path(app_data_dir);
    if !path.exists() {
        return Ok((Settings::default(), Vec::new()));
    }

    let settings = read_json::<Settings>(&path)
        .map_err(|error| format!("Could not read app settings: {error}"))?;
    Ok(normalize_settings(settings))
}

/// Implements the normalize settings operation for Settings.
fn normalize_settings(mut settings: Settings) -> (Settings, Vec<String>) {
    let mut warnings = Vec::new();
    let defaults = default_settings_values();
    let mut values = defaults.clone();

    if settings.values.is_empty() {
        values.insert("appearance.theme".to_string(), json!(settings.active_theme.clone()));
    }

    for (key, value) in settings.values {
        values.insert(key, value);
    }

    normalize_select(
        &mut values,
        "appearance.theme",
        &["dark", "dark-graphite", "dark-vellum", "light", "system"],
        &mut warnings,
    );
    normalize_select(
        &mut values,
        "appearance.density",
        &["compact", "comfortable", "spacious"],
        &mut warnings,
    );
    normalize_select(
        &mut values,
        "editor.proseFont",
        &["source-serif", "spectral", "lora", "iowan", "georgia", "jetbrains"],
        &mut warnings,
    );
    normalize_select(
        &mut values,
        "general.autosave",
        &["off", "after-delay", "focus-change", "manual"],
        &mut warnings,
    );
    normalize_select(&mut values, "general.startup", &["last", "welcome", "empty"], &mut warnings);
    normalize_select(&mut values, "canon.warnLevel", &["low", "medium", "high"], &mut warnings);
    normalize_number(&mut values, "general.recentCount", 0.0, 20.0, &mut warnings);
    normalize_number(&mut values, "appearance.uiScale", 85.0, 130.0, &mut warnings);
    normalize_number(&mut values, "editor.fontSize", 12.0, 24.0, &mut warnings);
    normalize_number(&mut values, "editor.lineHeight", 1.2, 2.2, &mut warnings);
    normalize_number(&mut values, "editor.measure", 50.0, 100.0, &mut warnings);

    settings.active_theme =
        values.get("appearance.theme").and_then(Value::as_str).unwrap_or("dark").to_string();
    settings.values = values;
    (settings, warnings)
}

/// Implements the normalize select operation for Settings.
fn normalize_select(
    values: &mut BTreeMap<String, Value>,
    key: &str,
    allowed: &[&str],
    warnings: &mut Vec<String>,
) {
    let Some(value) = values.get(key).and_then(Value::as_str) else {
        restore_default(values, key, warnings);
        return;
    };
    if !allowed.iter().any(|allowed_value| *allowed_value == value) {
        restore_default(values, key, warnings);
    }
}

/// Implements the normalize number operation for Settings.
fn normalize_number(
    values: &mut BTreeMap<String, Value>,
    key: &str,
    min: f64,
    max: f64,
    warnings: &mut Vec<String>,
) {
    let Some(value) = values.get(key).and_then(Value::as_f64) else {
        restore_default(values, key, warnings);
        return;
    };
    if !(min..=max).contains(&value) {
        restore_default(values, key, warnings);
    }
}

/// Implements the restore default operation for Settings.
fn restore_default(values: &mut BTreeMap<String, Value>, key: &str, warnings: &mut Vec<String>) {
    if let Some(default_value) = default_settings_values().remove(key) {
        values.insert(key.to_string(), default_value);
    }
    warnings.push(format!("Invalid setting '{key}' was reset to a safe default."));
}
