// Exposes World store create world categories operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::world_store_create_world_categories::{
    CreateWorldCategoryRequest, SaveWorldCategoriesRequest, WorldCategoriesResponse,
    WorldCategoryResponse,
};

/// Keep the direct native API for internal callers. Desktop edits require a reviewed guard.
pub fn create_world_category(
    request: CreateWorldCategoryRequest,
) -> Result<WorldCategoryResponse, String> {
    crate::services::world_store::create_world_categories::create_world_category(request)
}

/// Bind the desktop mutation to the project and file version shown to the author.
#[tauri::command(rename = "create_world_category")]
pub fn create_world_category_checked(
    request: CreateWorldCategoryRequest,
    guard: crate::models::document_store_edit_manuscript_text::SaveGuard,
) -> Result<WorldCategoryResponse, String> {
    crate::services::world_store::create_world_categories::create_world_category_guarded(
        request,
        Some(&guard),
    )
}

/// Keep the direct native API for internal callers. Desktop edits require a reviewed guard.
pub fn save_world_categories(
    request: SaveWorldCategoriesRequest,
) -> Result<WorldCategoriesResponse, String> {
    crate::services::world_store::create_world_categories::save_world_categories(request)
}

/// Bind the desktop mutation to the project and file version shown to the author.
#[tauri::command(rename = "save_world_categories")]
pub fn save_world_categories_checked(
    request: SaveWorldCategoriesRequest,
    guard: crate::models::document_store_edit_manuscript_text::SaveGuard,
) -> Result<WorldCategoriesResponse, String> {
    crate::services::world_store::create_world_categories::save_world_categories_guarded(
        request,
        Some(&guard),
    )
}
