// Exposes App shell command palette operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::app_shell_command_palette::{CommandPaletteRequest, CommandPaletteResponse};

/// Handles the command palette items Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn command_palette_items(
    request: CommandPaletteRequest,
) -> Result<CommandPaletteResponse, String> {
    Ok(crate::services::app_shell::command_palette::command_palette_items(request))
}
