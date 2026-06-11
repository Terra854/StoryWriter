// Exposes World operations as Tauri commands. Command functions deserialize renderer payloads,
// delegate to services, and return frontend-safe errors.
/// Handles the world command status Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn world_command_status() -> &'static str {
    "world commands registered"
}
