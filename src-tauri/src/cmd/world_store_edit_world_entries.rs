// Exposes World store edit world entries operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::world_store_edit_world_entries::{
    ApplyWorldEntryEditProposalRequest, ReadWorldEntryRequest, RejectWorldEntryEditProposalRequest,
    UpdateWorldEntryRequest, WorldEntryDetailsResponse, WorldEntryEditProposalRequest,
    WorldEntryEditProposalResponse,
};

/// Handles the read world entry Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn read_world_entry(
    request: ReadWorldEntryRequest,
) -> Result<WorldEntryDetailsResponse, String> {
    crate::services::world_store::edit_world_entries::read_world_entry(request)
}

/// Handles the update world entry Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn update_world_entry(
    request: UpdateWorldEntryRequest,
) -> Result<WorldEntryDetailsResponse, String> {
    crate::services::world_store::edit_world_entries::update_world_entry(request)
}

/// Handles the propose world entry edit Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn propose_world_entry_edit(
    request: WorldEntryEditProposalRequest,
) -> Result<WorldEntryEditProposalResponse, String> {
    crate::services::world_store::edit_world_entries::propose_world_entry_edit(request)
}

/// Handles the accept world entry edit proposal Tauri command by validating inputs and
/// delegating to backend services.
#[tauri::command]
pub fn accept_world_entry_edit_proposal(
    request: ApplyWorldEntryEditProposalRequest,
) -> Result<WorldEntryDetailsResponse, String> {
    crate::services::world_store::edit_world_entries::accept_world_entry_edit_proposal(request)
}

/// Handles the reject world entry edit proposal Tauri command by validating inputs and
/// delegating to backend services.
#[tauri::command]
pub fn reject_world_entry_edit_proposal(
    request: RejectWorldEntryEditProposalRequest,
) -> Result<WorldEntryEditProposalResponse, String> {
    crate::services::world_store::edit_world_entries::reject_world_entry_edit_proposal(request)
}
