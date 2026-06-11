// Exposes Ai harness instruction packs operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::ai_harness_instruction_packs::{
    InstructionPackDetail, InstructionPackListResult, InstructionPackRequest,
};
use crate::services::ai_harness::instruction_packs;

/// Handles the list instruction packs Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn list_instruction_packs() -> InstructionPackListResult {
    instruction_packs::list_instruction_packs()
}

/// Handles the get instruction pack Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn get_instruction_pack(
    request: InstructionPackRequest,
) -> Result<InstructionPackDetail, String> {
    instruction_packs::get_instruction_pack(request)
}
