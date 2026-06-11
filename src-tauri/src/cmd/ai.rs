// Exposes Ai operations as Tauri commands. Command functions deserialize renderer payloads,
// delegate to services, and return frontend-safe errors.
use crate::services::ai::test_llama_connection;
use serde_json::Value;

/// Tests a configured llama-compatible endpoint through the Tauri command boundary.
#[tauri::command]
pub async fn test_llama_connection_cmd(url: String) -> Result<Value, String> {
    test_llama_connection(&url).await
}
