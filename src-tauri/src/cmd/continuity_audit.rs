// Exposes Continuity audit operations as Tauri commands. Command functions deserialize
// renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::continuity_audit::{ContinuityAuditRequest, ContinuityAuditResponse};

/// Handles the run continuity audit Tauri command by delegating to the service layer.
#[tauri::command]
pub async fn run_continuity_audit(
    request: ContinuityAuditRequest,
) -> Result<ContinuityAuditResponse, String> {
    crate::services::continuity::continuity_audit::run_continuity_audit(request).await
}
