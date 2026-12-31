//! Window-owned AI disclosure and capture commands. Keep filesystem and vault work off the UI thread.
use crate::services::ai_harness::operations::{OperationOwner, REGISTRY};
use crate::services::ai_harness::{
    disclosure::{self, Execution, PrepareRequest},
    trace_writer,
};
use serde::{de::DeserializeOwned, Serialize};
use std::future::Future;
use tauri::Emitter;

/// Revoke both pending previews and admitted work. Never wait for a remote disconnect.
#[tauri::command]
pub fn cancel_ai_operation(window: tauri::Window, operation_id: uuid::Uuid) -> String {
    let status = REGISTRY.cancel(window.label(), operation_id);
    disclosure::PREVIEWS.revoke(window.label(), Some(&operation_id.to_string()));
    status.to_owned()
}

/// Inspect the selected destination and scope locally without contacting the provider.
#[tauri::command]
pub async fn prepare_ai_operation(
    window: tauri::Window,
    request: PrepareRequest,
) -> Result<serde_json::Value, String> {
    let owner = window.label().to_owned();
    let id = request.operation_id.clone();
    let guard = REGISTRY.preflight(&owner, &id)?;
    tauri::async_runtime::spawn_blocking(move || {
        let result = guard.inspect(|| disclosure::prepare(&owner, request));
        if result.as_ref().err().is_some_and(|error| error == "cancelled") {
            // Cancellation may have raced issuance after the window's first revocation.
            disclosure::PREVIEWS.revoke(&owner, Some(&id));
        }
        result
    })
    .await
    .map_err(|_| "preview_unavailable")?
}

/// Only explicit opt-in enables time-limited diagnostic content.
#[tauri::command]
pub async fn manage_ai_capture(
    project_path: String,
    action: String,
    ttl_seconds: Option<u64>,
) -> Result<trace_writer::CaptureStatus, String> {
    tauri::async_runtime::spawn_blocking(move || {
        trace_writer::manage_capture(std::path::Path::new(&project_path), &action, ttl_seconds)
    })
    .await
    .map_err(|_| "capture_unavailable")?
}

/// All interactive commands pass through this one admission boundary, including legacy callers.
pub(crate) async fn dispatch<T, R, F, Fut>(
    window: tauri::Window,
    workflow: &'static str,
    request: T,
    execution: Option<Execution>,
    work: F,
) -> Result<R, String>
where
    T: Serialize + DeserializeOwned + Send + 'static,
    F: FnOnce(T) -> Fut,
    Fut: Future<Output = Result<R, String>>,
{
    let owner = window.label().to_string();
    let guard =
        REGISTRY.preflight(&owner, &execution.as_ref().ok_or("preview_required")?.operation_id)?;
    let (guard, result) = tauri::async_runtime::spawn_blocking(move || {
        let result = guard.inspect(|| disclosure::authorize(&owner, workflow, request, execution));
        (guard, result)
    })
    .await
    .map_err(|_| "preview_unavailable")?;
    let (approved, request) = result?;
    // The project queue already waited before authorization. A different window cannot
    // keep an approved request parked here without observing the original editor drafts.
    let _slot = crate::services::ai_harness::operations::reserve_server(
        &approved.profile.model_service_address,
    )?;
    let owner = OperationOwner {
        operation_id: uuid::Uuid::parse_str(&approved.operation_id)
            .map_err(|_| "invalid_operation")?,
        window: window.label().to_owned(),
        session_id: approved.session_id.clone(),
        target_id: approved.target_id.clone(),
    };
    let operation =
        REGISTRY.register(owner, approved.expires_ms, approved.section_targets, move |event| {
            // Events may contain provisional prose. Only the authorizing window may see them.
            let _ = window.emit_to(window.label(), "storywriter://ai-operation", event);
        })?;
    // The registry checks cancellation with the same lock used by window teardown.
    drop(guard);
    // Keep the provider state machine out of the IPC future constructed on the
    // Windows main stack. Allocate only after admission and keep the same task-local
    // scopes, so Stop and deadlines still drop the in-flight provider future.
    let provider = Box::pin(work(request));
    operation.run(disclosure::within(approved, provider)).await
}
