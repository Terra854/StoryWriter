// Exposes Ai harness assistant chat operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::ai_harness_assistant_chat::{AssistantChatRequest, AssistantChatResponse};
use tauri::Emitter;
use uuid::Uuid;

/// Rust compatibility wrapper for the ask assistant chat workflow.
pub async fn ask_assistant_chat(
    request: AssistantChatRequest,
) -> Result<AssistantChatResponse, String> {
    crate::services::ai_harness::assistant_chat::ask_assistant_chat(request).await
}

/// Rust compatibility wrapper for the ask assistant chat with progress workflow.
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

/// Public desktop entry points require approval even for callers predating previews.
pub mod ipc {
    use super::*;
    use crate::services::ai_harness::disclosure::Execution;

    /// Revalidate the approved input before the first provider contact.
    #[tauri::command]
    pub async fn ask_assistant_chat(
        window: tauri::Window,
        request: AssistantChatRequest,
        execution: Option<Execution>,
    ) -> Result<AssistantChatResponse, String> {
        crate::cmd::ai_operation::dispatch(
            window,
            "chat",
            request,
            execution,
            super::ask_assistant_chat,
        )
        .await
    }

    /// Revalidate the approved input before the first provider contact.
    #[tauri::command]
    pub async fn ask_assistant_chat_with_progress(
        window: tauri::Window,
        request: AssistantChatRequest,
        execution: Option<Execution>,
    ) -> Result<AssistantChatResponse, String> {
        crate::cmd::ai_operation::dispatch(
            window.clone(),
            "chat",
            request,
            execution,
            move |request| super::ask_assistant_chat_with_progress(window, request),
        )
        .await
    }
}
