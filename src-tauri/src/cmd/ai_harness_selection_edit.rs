// Exposes Ai harness selection edit operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::ai_harness_selection_edit::{SelectionEditRequest, SelectionEditResponse};

/// Rust compatibility wrapper for the rewrite selection workflow.
pub async fn rewrite_selection(
    request: SelectionEditRequest,
) -> Result<SelectionEditResponse, String> {
    crate::services::ai_harness::selection_edit::rewrite_selection(request).await
}

/// Rust compatibility wrapper for the expand selection workflow.
pub async fn expand_selection(
    request: SelectionEditRequest,
) -> Result<SelectionEditResponse, String> {
    crate::services::ai_harness::selection_edit::expand_selection(request).await
}

/// Rust compatibility wrapper for the condense selection workflow.
pub async fn condense_selection(
    request: SelectionEditRequest,
) -> Result<SelectionEditResponse, String> {
    crate::services::ai_harness::selection_edit::condense_selection(request).await
}

/// Public desktop entry points require approval even for callers predating previews.
pub mod ipc {
    use super::*;
    use crate::services::ai_harness::disclosure::Execution;

    /// Revalidate the approved input before the first provider contact.
    #[tauri::command]
    pub async fn rewrite_selection(
        window: tauri::Window,
        request: SelectionEditRequest,
        execution: Option<Execution>,
    ) -> Result<SelectionEditResponse, String> {
        crate::cmd::ai_operation::dispatch(
            window,
            "rewrite",
            request,
            execution,
            super::rewrite_selection,
        )
        .await
    }

    /// Revalidate the approved input before the first provider contact.
    #[tauri::command]
    pub async fn expand_selection(
        window: tauri::Window,
        request: SelectionEditRequest,
        execution: Option<Execution>,
    ) -> Result<SelectionEditResponse, String> {
        crate::cmd::ai_operation::dispatch(
            window,
            "expand",
            request,
            execution,
            super::expand_selection,
        )
        .await
    }

    /// Revalidate the approved input before the first provider contact.
    #[tauri::command]
    pub async fn condense_selection(
        window: tauri::Window,
        request: SelectionEditRequest,
        execution: Option<Execution>,
    ) -> Result<SelectionEditResponse, String> {
        crate::cmd::ai_operation::dispatch(
            window,
            "condense",
            request,
            execution,
            super::condense_selection,
        )
        .await
    }
}
