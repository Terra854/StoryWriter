// Exposes Document store responsive workspace panels operations as Tauri commands. Command
// functions deserialize renderer payloads, delegate to services, and return frontend-safe
// errors.
use crate::models::document_store_responsive_workspace_panels::{
    ResponsiveWorkspacePanelsRequest, ResponsiveWorkspacePanelsResponse,
};

/// Handles the responsive workspace panels status Tauri command by validating inputs and
/// delegating to backend services.
#[tauri::command]
pub fn responsive_workspace_panels_status(
    request: ResponsiveWorkspacePanelsRequest,
) -> Result<ResponsiveWorkspacePanelsResponse, String> {
    crate::services::document_store::responsive_workspace_panels::responsive_workspace_panels_status(
        request,
    )
}
