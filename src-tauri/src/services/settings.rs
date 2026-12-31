// Implements backend service logic for Settings. Service modules own business rules so command
// handlers remain small and predictable.
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

// Serialize whole-file publication and resets across windows. No lock is held over network I/O.
static SETTINGS_LOCK: Mutex<()> = Mutex::new(());

use serde_json::{json, Value};

use crate::models::settings::{default_settings_values, Settings, SettingsResponse};
use crate::services::project_store::app_data::{self, Profile};
use crate::services::project_store::atomic_write::write_new_atomic;
use crate::services::project_store::json_store::write_json;

/// Implements the settings path operation for Settings.
pub fn settings_path(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join("settings.json")
}

/// Implements the get settings operation for Settings.
pub fn get_settings() -> Result<SettingsResponse, String> {
    read_profile(&app_data::profile()?)
}

/// Implements the get settings in operation for Settings.
pub fn get_settings_in(app_data_dir: impl AsRef<Path>) -> Result<SettingsResponse, String> {
    read_profile(&Profile::explicit(app_data_dir))
}

/// Preserve startup warnings when resolving the acknowledged runtime settings.
fn read_profile(profile: &Profile) -> Result<SettingsResponse, String> {
    let _guard = SETTINGS_LOCK.lock().map_err(|_| "Settings storage unavailable.")?;
    let (settings, warnings) = read_settings_file(profile)?;
    Ok(SettingsResponse { settings, warnings })
}

/// Implements the update settings operation for Settings.
pub fn update_settings(settings: Settings) -> Result<SettingsResponse, String> {
    update_profile(&app_data::profile()?, settings)
}

/// Implements the update settings in operation for Settings.
pub fn update_settings_in(
    app_data_dir: impl AsRef<Path>,
    settings: Settings,
) -> Result<SettingsResponse, String> {
    update_profile(&Profile::explicit(app_data_dir), settings)
}

/// Merge a partial update with the same safe defaults used during native startup.
fn update_profile(profile: &Profile, settings: Settings) -> Result<SettingsResponse, String> {
    let _guard = SETTINGS_LOCK.lock().map_err(|_| "Settings storage unavailable.")?;
    // Never replace an unreadable original. Reload under the write lock so partial
    // updates preserve other keys and a missing privacy choice stays fail-closed.
    let (existing, _) = read_settings_file(profile)?;
    let mut next = settings;
    let mut merged = existing.values;
    merged.extend(next.values);
    next.values = merged;
    let (normalized, warnings) = normalize_settings(next);
    write_json(settings_path(&profile.root), &normalized)?;
    Ok(SettingsResponse { settings: normalized, warnings })
}

/// Implements the reset settings group operation for Settings.
pub fn reset_settings_group(group: &str) -> Result<SettingsResponse, String> {
    reset_profile(&app_data::profile()?, group)
}

/// Implements the reset settings group in operation for Settings.
pub fn reset_settings_group_in(
    app_data_dir: impl AsRef<Path>,
    group: &str,
) -> Result<SettingsResponse, String> {
    reset_profile(&Profile::explicit(app_data_dir), group)
}

/// A group reset may only replace the selected group's current values.
fn reset_profile(profile: &Profile, group: &str) -> Result<SettingsResponse, String> {
    let _guard = SETTINGS_LOCK.lock().map_err(|_| "Settings storage unavailable.")?;
    let (mut settings, mut warnings) = read_settings_file(profile)?;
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
    write_json(settings_path(&profile.root), &settings)?;
    Ok(SettingsResponse { settings, warnings })
}

/// Only a genuinely absent file gets first-launch defaults. Permission errors,
/// broken links and corrupt JSON must remain visible and leave original bytes intact.
fn read_settings_file(profile: &Profile) -> Result<(Settings, Vec<String>), String> {
    let path = settings_path(&profile.root);
    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(e)
            if e.kind() == std::io::ErrorKind::NotFound
                && std::fs::symlink_metadata(&path)
                    .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound) =>
        {
            if profile.earlier_temporary {
                // Never trust the old temporary settings or let missing preferences silently
                // enable either automatic manuscript writes or model connections.
                let mut settings = Settings::default();
                settings.values.insert("privacy.localOnly".into(), json!(true));
                settings.values.insert("general.autosave".into(), json!("manual"));
                // TEMP may be cleared before the next launch or even before the next model
                // dispatch. Persist only these fresh defaults, never replace a racing writer.
                let bytes = serde_json::to_vec_pretty(&settings).map_err(|e| e.to_string())?;
                write_new_atomic(&path, &bytes).map_err(|_| {
                    "Could not initialize protected preferences. Check settings.json and retry."
                })?;
                let notice = "Earlier temporary storage may contain StoryWriter data. Nothing was imported. Saving is manual and model connections are blocked. Review Autosave and Privacy in Settings. Reopen projects from their original folders and re-enter any missing model profiles.";
                return Ok((settings, vec![notice.into()]));
            }
            return Ok((Settings::default(), Vec::new()));
        }
        Err(error) => {
            return Err(format!(
                "Could not read app settings. Check file access and retry. {error}"
            ))
        }
    };
    let settings = serde_json::from_slice::<Settings>(&bytes).map_err(|error| {
        format!("Cannot load settings.json. Repair the original file and retry. {error}")
    })?;
    Ok(normalize_settings(settings))
}

/// Re-read the acknowledged privacy choice for each attempt, including retries.
pub fn require_model_access() -> Result<(), String> {
    check_model_access(get_settings())
}

/// An unavailable preference never acts as permission, including for localhost.
pub(crate) fn require_model_access_in(root: &Path) -> Result<(), String> {
    check_model_access(get_settings_in(root))
}

/// Apply the acknowledged privacy choice at the last possible point before a request.
fn check_model_access(loaded: Result<SettingsResponse, String>) -> Result<(), String> {
    let settings = loaded
        .map_err(|_| "Local-only protection blocked the request. Check app settings and retry.")?;
    if settings.settings.values.get("privacy.localOnly").and_then(Value::as_bool) != Some(false) {
        return Err("Local-only mode blocks model connections. Review Privacy in Settings.".into());
    }
    Ok(())
}

/// Implements the normalize settings operation for Settings.
fn normalize_settings(mut settings: Settings) -> (Settings, Vec<String>) {
    let mut warnings = Vec::new();
    let defaults = default_settings_values();
    let mut values = defaults.clone();

    if settings.values.is_empty() {
        values.insert("appearance.theme".to_string(), json!(settings.active_theme.clone()));
    }

    let privacy_valid = settings.values.get("privacy.localOnly").is_some_and(Value::is_boolean);
    values.extend(settings.values);
    if !privacy_valid {
        values.insert("privacy.localOnly".into(), json!(true));
        warnings.push("Missing or invalid 'privacy.localOnly'. Model connections are blocked until you review Privacy.".into());
    }
    for (key, default) in &defaults {
        if default.is_boolean() && !values[key].is_boolean() {
            restore_default(&mut values, key, &mut warnings);
        }
    }
    normalize_select(
        &mut values,
        "appearance.accent",
        &["#d4a24c", "#7aa9d6", "#9b8ad6", "#7fb798", "#d97a64", "#c9a4d6"],
        &mut warnings,
    );
    normalize_select(
        &mut values,
        "backup.snapInterval",
        &["1m", "5m", "15m", "60m", "save"],
        &mut warnings,
    );
    normalize_select(
        &mut values,
        "backup.retain",
        &["7", "30", "90", "365", "forever"],
        &mut warnings,
    );
    normalize_select(
        &mut values,
        "backup.cloud",
        &["off", "icloud", "dropbox", "s3"],
        &mut warnings,
    );
    normalize_select(
        &mut values,
        "editor.dictionary",
        &["en-us", "en-gb", "en-au", "fr", "de", "es", "custom"],
        &mut warnings,
    );
    normalize_select(
        &mut values,
        "adv.logLevel",
        &["error", "warn", "info", "debug", "trace"],
        &mut warnings,
    );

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
    // Corrupt automation settings must not opt the author into project writes.
    if key == "general.autosave" {
        values.insert(key.into(), json!("manual"));
    } else if let Some(default_value) = default_settings_values().remove(key) {
        values.insert(key.to_string(), default_value);
    }
    warnings.push(format!("Invalid setting '{key}' was reset to a safe default."));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Editing an unrelated preference must not silently enable automatic saves or model use
    /// when the earlier version of StoryWriter may have used a temporary directory.
    #[test]
    fn temporary_profile_keeps_manual_and_local_only_until_reviewed() {
        let dir = tempfile::tempdir().unwrap();
        let profile = Profile { root: dir.path().to_owned(), earlier_temporary: true };
        let initial = read_profile(&profile).unwrap();
        assert!(initial.warnings.iter().any(|s| s.contains("Earlier temporary storage")));
        assert_eq!(initial.settings.values["general.autosave"], "manual");
        assert!(check_model_access(read_profile(&profile)).is_err());
        // A second launch after the OS clears old TEMP still sees the protected preferences.
        let reopened = get_settings_in(dir.path()).unwrap();
        assert_eq!(reopened.settings, initial.settings);
        assert!(require_model_access_in(dir.path()).is_err());

        let mut patch = initial.settings;
        patch.values.clear();
        patch.values.insert("editor.fontSize".into(), json!(20));
        let saved = update_profile(&profile, patch).unwrap();
        assert_eq!(saved.settings.values["general.autosave"], "manual");
        assert!(require_model_access_in(dir.path()).is_err());
    }

    /// A profile discovered between inspection and initialization wins without a merge.
    #[test]
    fn temporary_detection_never_replaces_an_established_settings_file() {
        let dir = tempfile::tempdir().unwrap();
        let profile = Profile { root: dir.path().to_owned(), earlier_temporary: true };
        let bytes = br#"{"values":{"privacy.localOnly":false,"general.autosave":"off"}}"#;
        std::fs::write(settings_path(dir.path()), bytes).unwrap();
        let loaded = read_profile(&profile).unwrap();
        assert_eq!(loaded.settings.values["general.autosave"], "off");
        assert_eq!(std::fs::read(settings_path(dir.path())).unwrap(), bytes);
    }

    /// A malformed file cannot silently authorize network use or be replaced on a retry.
    #[test]
    fn privacy_requires_a_valid_saved_choice_and_keeps_unreadable_originals() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        assert!(require_model_access_in(root).is_ok());
        for data in
            [json!({}), json!({"values":{}}), json!({"values":{"privacy.localOnly":"false"}})]
        {
            std::fs::write(settings_path(root), data.to_string()).unwrap();
            let result = get_settings_in(root).unwrap();
            assert_eq!(result.settings.values["privacy.localOnly"], true);
            assert!(result.warnings.iter().any(|s| s.contains("privacy.localOnly")));
            assert!(require_model_access_in(root).is_err());
            let mut settings = result.settings;
            // A second window submits only the keys changed there.
            settings.values.clear();
            settings.values.insert("editor.fontSize".into(), json!(20));
            update_settings_in(root, settings).unwrap();
            assert!(require_model_access_in(root).is_err());
        }
        std::fs::write(settings_path(root), b"{broken").unwrap();
        assert!(get_settings_in(root).is_err());
        assert!(require_model_access_in(root).is_err());
        assert!(update_settings_in(root, Settings::default()).is_err());
        assert_eq!(std::fs::read(settings_path(root)).unwrap(), b"{broken");
    }

    /// Validation runs before acknowledgement and survives a cold reload.
    #[test]
    fn invalid_types_and_retention_cannot_look_acknowledged() {
        let dir = tempfile::tempdir().unwrap();
        let mut settings = Settings::default();
        for (key, value) in [
            ("backup.retain", json!("nonsense")),
            ("appearance.statusBar", json!("yes")),
            ("privacy.localOnly", json!(0)),
            ("general.autosave", json!("fast")),
            ("appearance.accent", json!("#invalid")),
        ] {
            settings.values.insert(key.to_owned(), value);
        }
        let result = update_settings_in(dir.path(), settings).unwrap();
        assert_eq!(result.warnings.len(), 5);
        assert_eq!(result.settings.values["backup.retain"], "90");
        assert_eq!(result.settings.values["privacy.localOnly"], true);
        assert_eq!(result.settings.values["appearance.statusBar"], true);
        assert_eq!(result.settings.values["general.autosave"], "manual");
        assert_eq!(get_settings_in(dir.path()).unwrap().settings, result.settings);
    }
}
