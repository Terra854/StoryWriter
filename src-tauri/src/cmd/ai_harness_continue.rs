//! Continue is a reviewed command. The IPC boundary admits only a single approved snapshot.
use crate::{
    models::ai_harness_selection_edit::{ContinueRequest, SelectionEditResponse},
    services::ai_harness::{continue_writing, disclosure::Execution},
};

/// Revalidate the cursor and source projection before any provider call.
#[tauri::command]
pub async fn continue_from_cursor(
    window: tauri::Window,
    request: ContinueRequest,
    execution: Option<Execution>,
) -> Result<SelectionEditResponse, String> {
    super::ai_operation::dispatch(
        window,
        "continue",
        request,
        execution,
        continue_writing::continue_from_cursor,
    )
    .await
}
