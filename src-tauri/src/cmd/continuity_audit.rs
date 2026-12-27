// Exposes Continuity audit operations as Tauri commands. Command functions deserialize
// renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::continuity_audit::{ContinuityAuditRequest, ContinuityAuditResponse};

/// Rust compatibility wrapper for the run continuity audit workflow.
pub async fn run_continuity_audit(
    request: ContinuityAuditRequest,
) -> Result<ContinuityAuditResponse, String> {
    crate::services::continuity::continuity_audit::run_continuity_audit(request).await
}

/// Public desktop entry points require approval even for callers predating previews.
pub mod ipc {
    use super::*;
    use crate::services::ai_harness::disclosure::Execution;

    /// Revalidate the approved input before the first provider contact.
    #[tauri::command]
    pub async fn run_continuity_audit(
        window: tauri::Window,
        request: ContinuityAuditRequest,
        execution: Option<Execution>,
    ) -> Result<ContinuityAuditResponse, String> {
        crate::cmd::ai_operation::dispatch(
            window,
            "continuity",
            request,
            execution,
            super::run_continuity_audit,
        )
        .await
    }
}

/// Tauri constructs the IPC future on the window thread, even for a rejected approval.
/// Inspect the type without creating a webview, reading a project or contacting a model.
#[test]
fn continuity_ipc_keeps_provider_state_off_the_window_stack() {
    use crate::services::ai_harness::disclosure::Execution;
    fn future_bytes<F>(
        _: fn(tauri::Window, ContinuityAuditRequest, Option<Execution>) -> F,
    ) -> usize {
        std::mem::size_of::<F>()
    }
    let bytes = future_bytes(ipc::run_continuity_audit);
    eprintln!("Continuity IPC future: {bytes} bytes");
    assert!(bytes < 32 * 1024, "Large continuity future ({bytes} bytes) reaches the window thread");
}
