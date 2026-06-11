// Exposes Ai harness model connection profiles operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::ai_harness_model_connection_profiles::{
    DeleteModelProfileRequest, ListModelProfilesRequest, ModelProfilesResult,
    SaveModelProfileRequest, SetActiveModelProfileRequest, TestModelProfileRequest,
};
use crate::services::ai_harness::model_connection_profiles;

/// Handles the list model profiles Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn list_model_profiles(
    _request: ListModelProfilesRequest,
) -> Result<ModelProfilesResult, String> {
    model_connection_profiles::list_model_profiles()
}

/// Handles the save model profile Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn save_model_profile(request: SaveModelProfileRequest) -> Result<ModelProfilesResult, String> {
    model_connection_profiles::save_model_profile(request)
}

/// Handles the set active model profile Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn set_active_model_profile(
    request: SetActiveModelProfileRequest,
) -> Result<ModelProfilesResult, String> {
    model_connection_profiles::set_active_model_profile(request)
}

/// Handles the delete model profile Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn delete_model_profile(
    request: DeleteModelProfileRequest,
) -> Result<ModelProfilesResult, String> {
    model_connection_profiles::delete_model_profile(request)
}

/// Tests a saved model profile and returns the refreshed profile list with probe results.
#[tauri::command]
pub async fn test_model_profile(
    request: TestModelProfileRequest,
) -> Result<ModelProfilesResult, String> {
    model_connection_profiles::test_model_profile(request).await
}
