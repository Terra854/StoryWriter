// Exposes Ai harness model connection profiles operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::ai_harness_model_connection_profiles::{
    DeleteModelProfileRequest, ListModelProfilesRequest, ModelProfilesResult,
    SaveModelProfileRequest, SetActiveModelProfileRequest, TestModelProfileRequest,
};
use crate::services::ai_harness::{
    credentials::CredentialAction,
    model_connection_profiles::{self, ProfileStore},
};
use crate::services::project_store::recent_projects::default_app_data_dir;

/// Keep blocking OS keyring calls and metadata transactions off the window thread.
async fn blocking(
    job: impl FnOnce() -> Result<ModelProfilesResult, String> + Send + 'static,
) -> Result<ModelProfilesResult, String> {
    tauri::async_runtime::spawn_blocking(job).await.map_err(|_| "Profile management failed.")?
}

/// Handles the list model profiles Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub async fn list_model_profiles(
    _request: ListModelProfilesRequest,
) -> Result<ModelProfilesResult, String> {
    blocking(model_connection_profiles::list_model_profiles).await
}

/// Handles the save model profile Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub async fn save_model_profile(
    request: SaveModelProfileRequest,
    credential_action: Option<CredentialAction>,
    session_only: Option<bool>,
) -> Result<ModelProfilesResult, String> {
    blocking(move || {
        ProfileStore::desktop(&default_app_data_dir()?).save(
            request,
            credential_action.unwrap_or(CredentialAction::Keep),
            session_only.unwrap_or(false),
        )
    })
    .await
}

/// Handles the set active model profile Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub async fn set_active_model_profile(
    request: SetActiveModelProfileRequest,
) -> Result<ModelProfilesResult, String> {
    blocking(move || model_connection_profiles::set_active_model_profile(request)).await
}

/// Handles the delete model profile Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub async fn delete_model_profile(
    request: DeleteModelProfileRequest,
) -> Result<ModelProfilesResult, String> {
    blocking(move || model_connection_profiles::delete_model_profile(request)).await
}

/// Tests a saved model profile and returns the refreshed profile list with probe results.
#[tauri::command]
pub async fn test_model_profile(
    request: TestModelProfileRequest,
) -> Result<ModelProfilesResult, String> {
    model_connection_profiles::test_model_profile(request).await
}
