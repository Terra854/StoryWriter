// Defines serialized Rust models for Settings. These serde types are part of the JSON boundary
// between TypeScript, project files, and backend services.
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Carries Settings data across the Settings backend boundary.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct Settings {
    #[serde(default = "default_ai_endpoint_url")]
    pub ai_endpoint_url: String,
    #[serde(default = "default_active_theme")]
    pub active_theme: String,
    #[serde(default)]
    pub last_project_path: Option<String>,
    // Deserialization must distinguish a legacy missing privacy key from first launch.
    #[serde(default)]
    pub values: BTreeMap<String, Value>,
}

/// Supplies persisted application settings when no settings file exists.
impl Default for Settings {
    /// Returns the default endpoint, theme, and settings values for first launch.
    fn default() -> Self {
        Self {
            ai_endpoint_url: default_ai_endpoint_url(),
            active_theme: default_active_theme(),
            last_project_path: None,
            values: default_settings_values(),
        }
    }
}

/// Carries Settings Response data across the Settings backend boundary.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SettingsResponse {
    pub settings: Settings,
    #[serde(default)]
    pub warnings: Vec<String>,
}

/// Implements the default ai endpoint url operation for Settings.
pub fn default_ai_endpoint_url() -> String {
    "http://localhost:8080".to_string()
}

/// Implements the default active theme operation for Settings.
pub fn default_active_theme() -> String {
    "dark".to_string()
}

/// Implements the default settings values operation for Settings.
pub fn default_settings_values() -> BTreeMap<String, Value> {
    BTreeMap::from([
        ("general.autosave".to_string(), json!("after-delay")),
        ("general.confirmDelete".to_string(), json!(true)),
        ("general.recentCount".to_string(), json!(8)),
        ("general.startup".to_string(), json!("last")),
        ("general.checkUpdates".to_string(), json!(true)),
        ("appearance.theme".to_string(), json!("dark")),
        ("appearance.accent".to_string(), json!("#d4a24c")),
        ("appearance.density".to_string(), json!("comfortable")),
        ("appearance.uiScale".to_string(), json!(100)),
        ("appearance.statusBar".to_string(), json!(true)),
        ("appearance.minimap".to_string(), json!(false)),
        ("editor.proseFont".to_string(), json!("source-serif")),
        ("editor.fontSize".to_string(), json!(18)),
        ("editor.lineHeight".to_string(), json!(1.75)),
        ("editor.measure".to_string(), json!(84)),
        ("editor.typewriter".to_string(), json!(false)),
        ("editor.lineNumbers".to_string(), json!(true)),
        ("editor.sceneMarkers".to_string(), json!(true)),
        ("editor.invisibles".to_string(), json!(false)),
        ("editor.smartQuotes".to_string(), json!(true)),
        ("editor.emDash".to_string(), json!(true)),
        ("editor.wikiLinks".to_string(), json!(true)),
        ("editor.spellcheck".to_string(), json!(true)),
        ("editor.dictionary".to_string(), json!("en-us")),
        ("ai.inlineSuggestions".to_string(), json!(true)),
        ("ai.canonLock".to_string(), json!(true)),
        ("ai.styleFingerprint".to_string(), json!(true)),
        ("ai.showContext".to_string(), json!(false)),
        ("canon.autoAudit".to_string(), json!(true)),
        ("canon.inlineWarnings".to_string(), json!(true)),
        ("canon.warnLevel".to_string(), json!("medium")),
        ("canon.honorEra".to_string(), json!(true)),
        ("canon.promoteOnAccept".to_string(), json!(false)),
        ("backup.local".to_string(), json!(true)),
        ("backup.snapInterval".to_string(), json!("5m")),
        ("backup.retain".to_string(), json!("90")),
        ("backup.git".to_string(), json!(false)),
        ("backup.cloud".to_string(), json!("off")),
        ("privacy.telemetry".to_string(), json!(false)),
        ("privacy.crash".to_string(), json!(true)),
        ("privacy.localOnly".to_string(), json!(false)),
        ("adv.devTools".to_string(), json!(false)),
        ("adv.experimental".to_string(), json!(false)),
        ("adv.logLevel".to_string(), json!("info")),
    ])
}
