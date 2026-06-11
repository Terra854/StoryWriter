// Exposes Context entity peek cards operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::context_entity_peek_cards::{EntityPeekCardResponse, ReadEntityPeekCardRequest};

/// Handles the read entity peek card Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn read_entity_peek_card(
    request: ReadEntityPeekCardRequest,
) -> Result<EntityPeekCardResponse, String> {
    crate::services::context::entity_peek_cards::read_entity_peek_card(request)
}
