// Exposes World store create world categories operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::world_store_create_world_categories::{
    CreateWorldCategoryRequest, SaveWorldCategoriesRequest, WorldCategoriesResponse,
    WorldCategoryResponse,
};

/// Handles the create world category Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn create_world_category(
    request: CreateWorldCategoryRequest,
) -> Result<WorldCategoryResponse, String> {
    crate::services::world_store::create_world_categories::create_world_category(request)
}

/// Handles the save world categories Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn save_world_categories(
    request: SaveWorldCategoriesRequest,
) -> Result<WorldCategoriesResponse, String> {
    crate::services::world_store::create_world_categories::save_world_categories(request)
}
