// Implements AI harness behavior for Model connection profiles. Model output is parsed,
// repaired, traced, or staged so author content is never silently overwritten.
use crate::models::context::OutputClass;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::credentials::{Binding, CredentialAction, NativeVault, SessionVault, Vault, SESSION};
use crate::models::ai_harness_model_connection_profiles::{
    DeleteModelProfileRequest, ModelProfileDraft, ModelProfileTestResult, ModelProfilesResult,
    SaveModelProfileRequest, SetActiveModelProfileRequest, TestModelProfileRequest,
};
use crate::models::model_profile::{ModelProfile, PublicModelProfile, TemperatureDefaults};
use crate::services::project_store::json_store::write_json;
use crate::services::project_store::project_lifecycle::now_rfc3339;
use crate::services::project_store::recent_projects::default_app_data_dir;

/// Carries Chat Completion Options data across the Model connection profiles backend boundary.
#[derive(Debug, Clone, Copy)]
pub struct ChatCompletionOptions {
    /// Retained when transport options are removed or a response requires repair.
    pub output_class: OutputClass,
    pub temperature: f32,
    pub top_p: Option<f32>,
    pub seed: Option<i64>,
    pub max_tokens: Option<usize>,
    pub json_response: bool,
}

/// Builds reusable chat-completion sampling profiles for different AI workflows.
impl ChatCompletionOptions {
    /// Configures chat options for free-form assistant drafting conversations.
    pub fn assistant_dialog(profile: &ModelProfile) -> Self {
        // The Assistant panel is primarily a drafting surface: continue, brainstorm, and shape prose.
        // Use drafting temperature by default, leave it unseeded so repeated prompts can vary, and
        // reserve enough output budget for multi-hunk rewrites instead of tiny representative patches.
        Self {
            output_class: OutputClass::Chat,
            temperature: profile.temperature_defaults.drafting,
            top_p: None,
            seed: None,
            max_tokens: Some(8_192),
            json_response: true,
        }
    }

    /// Configures chat options for structured broad rewrite phases.
    pub fn broad_rewrite(profile: &ModelProfile) -> Self {
        // Broad decomposition writes prose, but it is still an edit contract with strict semantic
        // constraints. Use the editing temperature for instruction following, constrain nucleus
        // sampling slightly, and leave the seed unset so separate sections do not collapse into the
        // same phrasing.
        Self {
            output_class: OutputClass::Prose,
            temperature: profile.temperature_defaults.editing,
            top_p: Some(0.85),
            seed: None,
            max_tokens: Some(12_288),
            json_response: true,
        }
    }

    /// Configures chat options for full-document markdown rewrite responses.
    pub fn broad_markdown_rewrite(profile: &ModelProfile) -> Self {
        // Full-document broad rewrites ask for prose directly instead of embedding long text in
        // JSON. Leave response_format disabled so remote and llama.cpp endpoints can stream large
        // Markdown outputs without schema-pressure timeouts.
        Self {
            output_class: OutputClass::Prose,
            temperature: profile.temperature_defaults.drafting,
            top_p: None,
            seed: None,
            max_tokens: Some(
                (profile.context_limit / 2).clamp(OutputClass::Prose.minimum(), 32_768),
            ),
            json_response: false,
        }
    }

    /// Configures deterministic options for analysis and rewrite planning.
    pub fn rewrite_planning() -> Self {
        // Analysis and planning should be repeatable enough for debugging and broad enough to avoid
        // missing sections. Low temperature keeps the section plan stable while allowing minor
        // judgment calls when the manuscript structure is ambiguous.
        Self {
            output_class: OutputClass::Analysis,
            temperature: 0.15,
            top_p: Some(1.0),
            seed: Some(42),
            max_tokens: Some(4_096),
            json_response: true,
        }
    }

    /// Configures controlled prose variation for selection-scoped edits.
    pub fn selection_edit(profile: &ModelProfile) -> Self {
        // Selection edits and Assistant Ask mode operate on an attached passage. They need controlled
        // prose variation, so use editing temperature instead of the freer drafting setting. Keep the
        // output budget smaller because this path should not rewrite the whole document.
        Self {
            output_class: OutputClass::Selection,
            temperature: profile.temperature_defaults.editing,
            top_p: None,
            seed: None,
            max_tokens: Some(2_048),
            json_response: true,
        }
    }

    /// Configures higher-variety sampling for first-pass drafting.
    pub fn drafting(profile: &ModelProfile) -> Self {
        // First-pass generation benefits from variety. Leave it unseeded by default so repeated
        // drafting can explore different phrasing and story beats, with room for longer passages.
        Self {
            output_class: OutputClass::Prose,
            temperature: profile.temperature_defaults.drafting,
            top_p: None,
            seed: None,
            max_tokens: Some(8_192),
            json_response: true,
        }
    }

    /// Configures reproducible sampling for audits, probes, and validation.
    pub fn deterministic_analysis() -> Self {
        // Audits and probes are validation tasks, not creative writing. A zero temperature plus
        // full nucleus and a fixed seed makes back-to-back runs reproducible when supported.
        Self {
            output_class: OutputClass::Analysis,
            temperature: 0.0,
            top_p: Some(1.0),
            seed: Some(42),
            max_tokens: Some(4_096),
            json_response: true,
        }
    }
}

/// Carries Chat Completion Result data across the Model connection profiles backend boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatCompletionResult {
    pub content: String,
    pub transport: String,
    pub diagnostics: Vec<String>,
    pub usage: crate::models::harness_execution::TokenUsage,
}

/// Profile metadata on disk contains versioned references, never a new plaintext key.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct ModelProfilesFile {
    #[serde(default)]
    active_profile_id: Option<String>,
    #[serde(default)]
    profiles: Vec<ModelProfile>,
    #[serde(default)]
    credentials: std::collections::BTreeMap<String, Binding>,
}

/// Previous releases also accepted an array without an active-profile selection.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
enum StoredModelProfiles {
    Wrapped(ModelProfilesFile),
    Legacy(Vec<ModelProfile>),
}

/// Serialize metadata transactions, but release ownership before any HTTP operation.
static PROFILE_WRITE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Refuse to proceed after failed in-process ownership rather than publishing stale state.
fn profile_lock() -> Result<std::sync::MutexGuard<'static, ()>, String> {
    PROFILE_WRITE.lock().map_err(|_| "Model profiles are temporarily unavailable.".into())
}

/// A testable instance of the file store and the two credential backends.
pub struct ProfileStore<'a> {
    root: &'a Path,
    native: &'a dyn Vault,
    session: &'a SessionVault,
}

impl<'a> ProfileStore<'a> {
    /// Isolated roots and vaults allow deterministic migration and failure tests.
    pub fn new(root: &'a Path, native: &'a dyn Vault, session: &'a SessionVault) -> Self {
        Self { root, native, session }
    }

    /// Production callers select the real native adapter and shared ephemeral store.
    pub(crate) fn desktop(root: &'a Path) -> Self {
        Self::new(root, &NativeVault, &SESSION)
    }

    /// Choose the recorded backend without ever substituting a missing value.
    fn vault(&self, binding: &Binding) -> &dyn Vault {
        if binding.session {
            self.session
        } else {
            self.native
        }
    }

    /// Imported keys must all verify before the first metadata rewrite. A partial migration
    /// leaves the source untouched and discards the new accounts.
    fn load(&self) -> Result<ModelProfilesFile, String> {
        let original = read_profiles_file(self.root)?;
        if !has_legacy(&original) {
            return Ok(original);
        }
        let mut staged = original.clone();
        let mut accounts = Vec::<String>::new();
        let migrated = (|| -> Result<(), String> {
            for profile in &mut staged.profiles {
                let Some(key) = profile.api_key.take().filter(|key| !key.trim().is_empty()) else {
                    continue;
                };
                let binding =
                    Binding::stage(profile, &key, self.native, self.session, false, false)?;
                accounts.push(binding.account(profile));
                staged.credentials.insert(profile.id.clone(), binding);
            }
            write_profiles_file(self.root, &staged)
        })();
        if migrated.is_err() {
            for account in accounts {
                self.native.remove(&account)?;
            }
            return Ok(original);
        }
        Ok(staged)
    }

    /// Resolve a profile only for the private request path. Legacy keys are migration inputs only.
    fn resolve_from(&self, store: &ModelProfilesFile, id: &str) -> Result<ModelProfile, String> {
        let mut profile = store
            .profiles
            .iter()
            .find(|p| p.id == id)
            .cloned()
            .ok_or("Model profile was not found.")?;
        if profile.api_key.take().is_some_and(|key| !key.trim().is_empty()) {
            profile.api_key=Some(self.session.get(&Binding::pending().account(&profile))?.ok_or("API key migration incomplete. Enter an API key for this session or unlock secure storage.")?);
        } else if let Some(binding) = store.credentials.get(id) {
            profile.api_key = Some(
                self.vault(binding)
                    .get(&binding.account(&profile))?
                    .filter(|v| !v.is_empty())
                    .ok_or(
                        "API key unavailable. Enter a new API key or remove the saved API key.",
                    )?,
            );
        }
        Ok(profile)
    }

    /// Resolve a credential without marking another profile active.
    pub fn resolve(&self, id: &str) -> Result<ModelProfile, String> {
        let _guard = profile_lock()?;
        self.resolve_from(&self.load()?, id)
    }

    /// Return safe fields and credential status for both the list and active selection.
    fn result(
        &self,
        store: ModelProfilesFile,
        test_result: Option<ModelProfileTestResult>,
    ) -> ModelProfilesResult {
        let profiles = store
            .profiles
            .into_iter()
            .map(|profile| {
                let status = if profile.api_key.as_deref().is_some_and(|v| !v.trim().is_empty()) {
                    if self
                        .session
                        .get(&Binding::pending().account(&profile))
                        .ok()
                        .flatten()
                        .is_some()
                    {
                        "session"
                    } else {
                        "migration_pending"
                    }
                } else if let Some(binding) = store.credentials.get(&profile.id) {
                    if self.vault(binding).get(&binding.account(&profile)).ok().flatten().is_none()
                    {
                        "unavailable"
                    } else if binding.session {
                        "session"
                    } else {
                        "native"
                    }
                } else {
                    "none"
                };
                PublicModelProfile::from_profile(profile, status)
            })
            .collect::<Vec<_>>();
        let active_profile =
            profiles.iter().find(|p| Some(&p.id) == store.active_profile_id.as_ref()).cloned();
        ModelProfilesResult {
            profiles,
            active_profile_id: store.active_profile_id,
            active_profile,
            test_result,
        }
    }

    /// Listing attempts migration, returning visible pending state if native verification fails.
    pub fn list(&self) -> Result<ModelProfilesResult, String> {
        let _guard = profile_lock()?;
        Ok(self.result(self.load()?, None))
    }

    /// A failed migration must not let deletion remove the only recoverable source.
    pub fn delete(&self, id: &str) -> Result<ModelProfilesResult, String> {
        let _guard = profile_lock()?;
        let storage = self;
        let mut store = storage.load()?;
        if has_legacy(&store) {
            return Err(
                "API key migration incomplete. Unlock protected storage before deleting a profile."
                    .into(),
            );
        }
        let pos =
            store.profiles.iter().position(|p| p.id == id).ok_or("Model profile was not found.")?;
        let deleted = store.profiles.remove(pos);
        let binding = store.credentials.remove(id);
        if !active_id_is_valid(&store) {
            store.active_profile_id = store.profiles.first().map(|p| p.id.clone());
        }
        write_profiles_file(storage.root, &store)?;
        if let Some(binding) = binding {
            storage.vault(&binding).remove(&binding.account(&deleted))?;
        }
        Ok(storage.result(store, None))
    }

    /// Atomically publish new metadata before retiring any prior credential version.
    pub fn save(
        &self,
        request: SaveModelProfileRequest,
        action: CredentialAction,
        session_only: bool,
    ) -> Result<ModelProfilesResult, String> {
        let _guard = profile_lock()?;
        validate_profile_draft(&request.profile)?;
        if (action == CredentialAction::Replace) != request.profile.api_key.is_some() {
            return Err("Select “Enter a new API key” to replace the saved API key.".into());
        }
        let mut profile = profile_from_draft(request.profile, &now_rfc3339());
        let input = profile.api_key.take();
        if action == CredentialAction::Replace && input.is_none() {
            return Err("Enter a new API key.".into());
        }
        let mut store = self.load()?;
        let previous = store.profiles.iter().find(|p| p.id == profile.id).cloned();
        let old_binding = store.credentials.get(&profile.id).cloned();
        if has_legacy(&store) {
            // A temporary override authorizes only the original destination. Never rewrite
            // an unmigrated file, even to apply an unrelated preference or activation.
            if let (Some(old), Some(key)) = (&previous, &input) {
                if session_only && old.api_key.is_some() && same_target(old, &profile) {
                    self.session.put(&Binding::pending().account(old), key)?;
                    return Ok(self.result(store, None));
                }
            }
            return Err("API key migration incomplete. Unlock secure storage or enter an API key for this session.".into());
        }
        if let Some(old) = &previous {
            profile.created_at = old.created_at.clone();
            if same_target(old, &profile) {
                profile.last_tested_at = old.last_tested_at.clone();
                profile.compatibility_status = old.compatibility_status.clone();
                profile.capability_notes = old.capability_notes.clone();
                profile.capability_warnings = old.capability_warnings.clone();
                profile.structured_output_reliability = old.structured_output_reliability.clone();
                profile.long_form_suitability = old.long_form_suitability.clone();
            } else if old_binding.is_some() && action == CredentialAction::Keep {
                return Err("The destination changed. Replace or remove the saved API key.".into());
            }
        }
        let staged = match action {
            CredentialAction::Keep => None,
            CredentialAction::Clear => {
                store.credentials.remove(&profile.id);
                None
            }
            CredentialAction::Replace => {
                let new = Binding::stage(
                    &profile,
                    input.as_deref().ok_or("Enter a new API key.")?,
                    self.native,
                    self.session,
                    session_only,
                    true,
                )?;
                store.credentials.insert(profile.id.clone(), new.clone());
                Some(new)
            }
        };
        store.profiles.retain(|p| p.id != profile.id);
        store.profiles.push(profile.clone());
        store.profiles.sort_by_key(|p| p.name.to_lowercase());
        if request.make_active || store.active_profile_id.is_none() {
            store.active_profile_id = Some(profile.id.clone());
        }
        if let Err(error) = write_profiles_file(self.root, &store) {
            if let Some(binding) = staged {
                self.vault(&binding).remove(&binding.account(&profile))?;
            }
            return Err(error);
        }
        if action != CredentialAction::Keep {
            if let (Some(old), Some(binding)) = (previous, old_binding) {
                self.vault(&binding).remove(&binding.account(&old))?;
            }
        }
        Ok(self.result(store, None))
    }
}

/// Destination and model identity jointly scope credentials and advisory evidence.
fn same_target(a: &ModelProfile, b: &ModelProfile) -> bool {
    a.model_service_address == b.model_service_address && a.model_name == b.model_name
}

/// No unrelated update may rewrite an unmigrated file.
fn has_legacy(store: &ModelProfilesFile) -> bool {
    store.profiles.iter().any(|p| p.api_key.as_deref().is_some_and(|v| !v.trim().is_empty()))
}

/// List sanitized profiles for the current application.
pub fn list_model_profiles() -> Result<ModelProfilesResult, String> {
    list_model_profiles_in(default_app_data_dir()?)
}
/// List metadata for an explicit application-data location.
pub fn list_model_profiles_in(root: impl AsRef<Path>) -> Result<ModelProfilesResult, String> {
    ProfileStore::desktop(root.as_ref()).list()
}

/// Resolve the active profile and its credential as a single snapshot.
pub fn active_model_profile() -> Result<Option<ModelProfile>, String> {
    let root = default_app_data_dir()?;
    let storage = ProfileStore::desktop(&root);
    let _guard = profile_lock()?;
    let store = storage.load()?;
    store.active_profile_id.as_deref().map(|id| storage.resolve_from(&store, id)).transpose()
}

/// Resolve a specific profile, including its backend-only credential.
pub fn model_profile_by_id(id: &str) -> Result<ModelProfile, String> {
    model_profile_by_id_in(default_app_data_dir()?, id)
}
/// Resolve a profile from an isolated app-data directory.
pub fn model_profile_by_id_in(root: impl AsRef<Path>, id: &str) -> Result<ModelProfile, String> {
    ProfileStore::desktop(root.as_ref()).resolve(id)
}

/// Apply advisory profile metadata using the default application path.
pub fn update_model_profile(
    id: &str,
    update: impl FnOnce(&mut ModelProfile),
) -> Result<ModelProfilesResult, String> {
    update_model_profile_in(default_app_data_dir()?, id, update)
}
/// Apply evidence to the latest settings so a slow check cannot overwrite concurrent edits.
pub fn update_model_profile_in(
    root: impl AsRef<Path>,
    id: &str,
    update: impl FnOnce(&mut ModelProfile),
) -> Result<ModelProfilesResult, String> {
    update_profile(root.as_ref(), id, None, update)
}

/// A completed capability check belongs to one exact configuration, including its private
/// credential and previous test evidence. Compare under the same lock as the disk update.
pub(super) fn update_tested_profile(
    root: &Path,
    tested: &ModelProfile,
    update: impl FnOnce(&mut ModelProfile),
) -> Result<ModelProfilesResult, String> {
    update_profile(root, &tested.id, Some(tested), update)
}

/// Never copy a resolved credential into the persisted metadata while updating evidence.
fn update_profile(
    root: &Path,
    id: &str,
    tested: Option<&ModelProfile>,
    update: impl FnOnce(&mut ModelProfile),
) -> Result<ModelProfilesResult, String> {
    let _guard = profile_lock()?;
    let storage = ProfileStore::desktop(root);
    let mut store = storage.load()?;
    if let Some(snapshot) = tested {
        if &storage.resolve_from(&store, id)? != snapshot {
            return Err("Profile changed during the check. Run a new check.".into());
        }
    }
    let profile =
        store.profiles.iter_mut().find(|p| p.id == id).ok_or("Model profile was not found.")?;
    update(profile);
    write_profiles_file(storage.root, &store)?;
    Ok(storage.result(store, None))
}

/// Legacy Rust saves remain compatible with callers supplying a new transient key.
pub fn save_model_profile(request: SaveModelProfileRequest) -> Result<ModelProfilesResult, String> {
    save_model_profile_in(default_app_data_dir()?, request)
}
/// Absence of a legacy key must never silently clear the existing credential.
pub fn save_model_profile_in(
    root: impl AsRef<Path>,
    request: SaveModelProfileRequest,
) -> Result<ModelProfilesResult, String> {
    let action = if request.profile.api_key.is_some() {
        CredentialAction::Replace
    } else {
        CredentialAction::Keep
    };
    ProfileStore::desktop(root.as_ref()).save(request, action, false)
}

/// Set an active profile without reserializing a private key.
pub fn set_active_model_profile(
    request: SetActiveModelProfileRequest,
) -> Result<ModelProfilesResult, String> {
    set_active_model_profile_in(default_app_data_dir()?, request)
}
/// Validate the selection against the latest profile list under the transaction lock.
pub fn set_active_model_profile_in(
    root: impl AsRef<Path>,
    request: SetActiveModelProfileRequest,
) -> Result<ModelProfilesResult, String> {
    let _guard = profile_lock()?;
    let storage = ProfileStore::desktop(root.as_ref());
    let mut store = storage.load()?;
    if !store.profiles.iter().any(|p| p.id == request.profile_id) {
        return Err("Model profile was not found.".into());
    }
    store.active_profile_id = Some(request.profile_id);
    write_profiles_file(storage.root, &store)?;
    Ok(storage.result(store, None))
}

/// Delete a profile and its credential from the selected backend.
pub fn delete_model_profile(
    request: DeleteModelProfileRequest,
) -> Result<ModelProfilesResult, String> {
    delete_model_profile_in(default_app_data_dir()?, request)
}
/// Release the credential only once its metadata is durably removed.
pub fn delete_model_profile_in(
    root: impl AsRef<Path>,
    request: DeleteModelProfileRequest,
) -> Result<ModelProfilesResult, String> {
    ProfileStore::desktop(root.as_ref()).delete(&request.profile_id)
}

/// Tests a saved model profile and returns the refreshed profile list with probe results.
pub async fn test_model_profile(
    request: TestModelProfileRequest,
) -> Result<ModelProfilesResult, String> {
    test_model_profile_in(default_app_data_dir()?, request).await
}

/// Tests a model profile using an explicit app data directory for isolated tests.
pub async fn test_model_profile_in(
    app_data_dir: impl AsRef<Path>,
    request: TestModelProfileRequest,
) -> Result<ModelProfilesResult, String> {
    let app_data_dir = app_data_dir.as_ref().to_path_buf();
    let root = app_data_dir.clone();
    let profile = tauri::async_runtime::spawn_blocking(move || {
        let storage = ProfileStore::desktop(&root);
        let _guard = profile_lock()?;
        let store = storage.load()?;
        if let Some(draft) = request.profile {
            validate_profile_draft(&draft)?;
            let mut profile = profile_from_draft(draft, &now_rfc3339());
            if profile.api_key.is_none()
                && store.profiles.iter().any(|p| p.id == profile.id && same_target(p, &profile))
            {
                profile.api_key = storage.resolve_from(&store, &profile.id)?.api_key;
            }
            Ok(profile)
        } else {
            storage.resolve_from(
                &store,
                request.profile_id.as_deref().ok_or("Select a profile before testing.")?,
            )
        }
    })
    .await
    .map_err(|_| "API key lookup failed.")??;
    validate_profile(&profile)?;

    let probe_text = if let Some(mock_response) = request.mock_response {
        mock_response
    } else {
        // Explicit app-data roots are used by isolated profile checks.
        crate::services::settings::require_model_access_in(&app_data_dir)?;
        fetch_openai_models(&profile).await?
    };
    let model_count = parse_openai_model_count(&probe_text)?;
    let now = now_rfc3339();
    let warnings = if model_count == 0 {
        vec!["The endpoint responded but did not list any models.".to_string()]
    } else {
        Vec::new()
    };
    let test_result = ModelProfileTestResult {
        profile_id: profile.id.clone(),
        status: "passed".to_string(),
        message: format!("Connected to {} model(s).", model_count),
        tested_at: now.clone(),
        model_count,
        warnings: warnings.clone(),
    };

    tauri::async_runtime::spawn_blocking(move || {
        let storage = ProfileStore::desktop(&app_data_dir);
        let _guard = profile_lock()?;
        let mut store = storage.load()?;
        if let Some(existing) = store
            .profiles
            .iter_mut()
            .find(|existing| existing.id == profile.id && same_target(existing, &profile))
        {
            existing.compatibility_status = "passed".to_string();
            existing.last_tested_at = Some(now);
            existing.capability_notes = vec![test_result.message.clone()];
            existing.capability_warnings = warnings.clone();
            write_profiles_file(&app_data_dir, &store)?;
        }
        Ok(storage.result(store, Some(test_result)))
    })
    .await
    .map_err(|_| "Profile evidence update failed.")?
}

/// Retain the public service surface while transport lives behind one bounded client.
pub use super::model_client::{
    chat_completion_url, fetch_openai_models, fetch_openai_models_with_timeout,
    parse_openai_chat_content, parse_openai_chat_stream_content, parse_openai_model_count,
    send_chat_completion, send_chat_completion_with_options,
    send_chat_completion_with_options_and_timeout,
    send_chat_completion_with_options_and_timeout_detailed, send_chat_completion_with_timeout,
};

/// A destination appears in the preview and must never itself be a credential container.
pub(super) fn validate_address(value: &str) -> Result<(), String> {
    let address =
        reqwest::Url::parse(value.trim()).map_err(|_| "Enter a valid service address.")?;
    if !matches!(address.scheme(), "https" | "http")
        || !address.username().is_empty()
        || address.password().is_some()
        || address.query().is_some()
        || address.fragment().is_some()
    {
        return Err(
            "Use an HTTP or HTTPS address without a username, password, API key, query or fragment."
                .into(),
        );
    }
    Ok(())
}

/// Implements the validate profile draft operation for Model connection profiles.
fn validate_profile_draft(draft: &ModelProfileDraft) -> Result<(), String> {
    if draft.name.trim().is_empty() {
        return Err("Model profile name is required.".to_string());
    }
    if draft.model_service_address.trim().is_empty() {
        return Err("Model service address is required.".to_string());
    }
    validate_address(&draft.model_service_address)?;
    if draft.model_name.trim().is_empty() {
        return Err("Model name is required.".to_string());
    }
    if draft.context_limit < 1024 {
        return Err("Context limit must be at least 1024 tokens.".to_string());
    }
    validate_temperature_default(draft.temperature_defaults.drafting, "Drafting temperature")?;
    validate_temperature_default(draft.temperature_defaults.editing, "Editing temperature")?;
    validate_temperature_default(draft.temperature_defaults.analysis, "Analysis temperature")?;
    validate_legacy_broad_rewrite_strategy(&draft.broad_rewrite_strategy)?;
    Ok(())
}

/// Implements the validate profile operation for Model connection profiles.
fn validate_profile(profile: &ModelProfile) -> Result<(), String> {
    if profile.model_service_address.trim().is_empty() {
        return Err("Model service address is required.".to_string());
    }
    if profile.model_name.trim().is_empty() {
        return Err("Model name is required.".to_string());
    }
    Ok(())
}

/// Implements the profile from draft operation for Model connection profiles.
fn profile_from_draft(draft: ModelProfileDraft, now: &str) -> ModelProfile {
    ModelProfile {
        id: draft.id.unwrap_or_else(|| format!("profile_{}", Uuid::new_v4())),
        name: draft.name.trim().to_string(),
        model_service_address: draft.model_service_address.trim().trim_end_matches('/').to_string(),
        model_name: draft.model_name.trim().to_string(),
        request_mode: if draft.request_mode.trim().is_empty() {
            "chat".to_string()
        } else {
            draft.request_mode.trim().to_string()
        },
        context_limit: draft.context_limit,
        api_key: draft.api_key.and_then(|key| {
            let trimmed = key.trim().to_string();
            (!trimmed.is_empty()).then_some(trimmed)
        }),
        temperature_defaults: normalize_temperature_defaults(draft.temperature_defaults),
        decomposition_enabled: draft.decomposition_enabled
            || draft.broad_rewrite_strategy.trim() == "decomposed_sections",
        broad_rewrite_strategy: "full_document_markdown".to_string(),
        supports_json_response_format: draft.supports_json_response_format,
        structured_output_reliability: "unknown".to_string(),
        long_form_suitability: "unknown".to_string(),
        capability_notes: Vec::new(),
        capability_warnings: Vec::new(),
        compatibility_status: "untested".to_string(),
        created_at: now.to_string(),
        updated_at: now.to_string(),
        last_tested_at: None,
    }
}

/// Implements the validate legacy broad rewrite strategy operation for Model connection
/// profiles.
fn validate_legacy_broad_rewrite_strategy(value: &str) -> Result<(), String> {
    match value.trim() {
        "" | "full_document_markdown" | "decomposed_sections" => Ok(()),
        _ => Err(
            "Broad rewrite strategy is a legacy field and must be full_document_markdown or decomposed_sections."
                .to_string(),
        ),
    }
}

/// Implements the validate temperature default operation for Model connection profiles.
fn validate_temperature_default(value: f32, label: &str) -> Result<(), String> {
    if !value.is_finite() || !(0.0..=2.0).contains(&value) {
        return Err(format!("{label} must be between 0 and 2."));
    }
    Ok(())
}

/// Implements the normalize temperature defaults operation for Model connection profiles.
fn normalize_temperature_defaults(defaults: TemperatureDefaults) -> TemperatureDefaults {
    TemperatureDefaults {
        drafting: round_temperature(defaults.drafting),
        editing: round_temperature(defaults.editing),
        analysis: round_temperature(defaults.analysis),
    }
}

/// Implements the round temperature operation for Model connection profiles.
fn round_temperature(value: f32) -> f32 {
    (value * 100.0).round() / 100.0
}

/// Implements the read profiles file operation for Model connection profiles.
fn read_profiles_file(app_data_dir: impl AsRef<Path>) -> Result<ModelProfilesFile, String> {
    let path = profiles_path(app_data_dir.as_ref());
    let contents = match fs::read_to_string(path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Ok(ModelProfilesFile::default());
        }
        Err(error) => return Err(error.to_string()),
    };
    let stored: StoredModelProfiles =
        serde_json::from_str(&contents).map_err(|error| error.to_string())?;
    let mut file = match stored {
        StoredModelProfiles::Wrapped(file) => file,
        StoredModelProfiles::Legacy(profiles) => ModelProfilesFile {
            active_profile_id: profiles.first().map(|profile| profile.id.clone()),
            profiles,
            credentials: Default::default(),
        },
    };
    let mut ids = std::collections::HashSet::new();
    for profile in &file.profiles {
        validate_address(&profile.model_service_address)?;
        if profile.id.trim().is_empty() || !ids.insert(&profile.id) {
            return Err(
                "Invalid or duplicate profile identity. Repair the original settings file.".into(),
            );
        }
        if profile.api_key.as_deref().is_some_and(|s| !s.trim().is_empty())
            && file.credentials.contains_key(&profile.id)
        {
            return Err(
                "The saved and legacy API keys conflict. Review the original settings file.".into(),
            );
        }
    }
    if !active_id_is_valid(&file) {
        file.active_profile_id = file.profiles.first().map(|profile| profile.id.clone());
    }
    Ok(file)
}

/// Implements the write profiles file operation for Model connection profiles.
fn write_profiles_file(
    app_data_dir: impl AsRef<Path>,
    store: &ModelProfilesFile,
) -> Result<(), String> {
    if has_legacy(store) {
        return Err("API key migration incomplete. No settings were rewritten.".into());
    }
    write_json(profiles_path(app_data_dir.as_ref()), store)
}

/// Implements the profiles path operation for Model connection profiles.
pub fn profiles_path(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join("ai").join("model-profiles.json")
}

/// Implements the active id is valid operation for Model connection profiles.
fn active_id_is_valid(store: &ModelProfilesFile) -> bool {
    match store.active_profile_id.as_deref() {
        Some(active_id) => store.profiles.iter().any(|profile| profile.id == active_id),
        None => true,
    }
}
