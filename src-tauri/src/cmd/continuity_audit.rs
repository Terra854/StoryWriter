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
