// Exposes Ai harness assistant chat operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::ai_harness_assistant_chat::{AssistantChatRequest, AssistantChatResponse};
use tauri::Emitter;
use uuid::Uuid;

/// Handles the ask assistant chat Tauri command by delegating to the service layer.
#[tauri::command]
pub async fn ask_assistant_chat(
    request: AssistantChatRequest,
) -> Result<AssistantChatResponse, String> {
    crate::services::ai_harness::assistant_chat::ask_assistant_chat(request).await
}

/// Handles the ask assistant chat with progress Tauri command by delegating to the service layer.
#[tauri::command]
pub async fn ask_assistant_chat_with_progress(
    window: tauri::Window,
    request: AssistantChatRequest,
) -> Result<AssistantChatResponse, String> {
    let request_id = Uuid::new_v4().to_string();
    let reporter = crate::services::ai_harness::assistant_chat::AssistantProgressReporter::new(
        &request,
        request_id,
        move |event| {
            let _ = window.emit("storywriter://assistant-chat-progress", event);
        },
    );
    crate::services::ai_harness::assistant_chat::ask_assistant_chat_with_progress(request, reporter)
        .await
}
