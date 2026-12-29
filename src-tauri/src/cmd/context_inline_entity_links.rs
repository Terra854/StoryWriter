// Exposes Context inline entity links operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::context_inline_entity_links::{
    BindEntityLinkRequest, BoundEntityLinks, CreateEntityLinkRequest, EntityLinksResponse,
    LinkReviewOwner, ListEntityLinksRequest, RemoveEntityLinkRequest,
};

/// Handles the list entity links Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn list_entity_links(request: ListEntityLinksRequest) -> Result<EntityLinksResponse, String> {
    crate::services::context::inline_entity_links::list_entity_links(request)
}

/// Handles the create entity link Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn create_entity_link(
    request: CreateEntityLinkRequest,
    owner: LinkReviewOwner,
) -> Result<BoundEntityLinks, String> {
    crate::services::context::inline_entity_links::create_reviewed(request, &owner)
}

/// Handles the remove entity link Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn remove_entity_link(
    request: RemoveEntityLinkRequest,
    owner: LinkReviewOwner,
) -> Result<BoundEntityLinks, String> {
    crate::services::context::inline_entity_links::remove_reviewed(request, &owner)
}

/// Bind a saved selection only while the editor's version and original quotation still match.
#[tauri::command]
pub fn bind_entity_link(
    request: BindEntityLinkRequest,
    owner: LinkReviewOwner,
) -> Result<BoundEntityLinks, String> {
    crate::services::context::inline_entity_links::bind_reviewed(request, &owner)
}
