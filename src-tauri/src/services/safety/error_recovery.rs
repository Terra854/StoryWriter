// Implements backend service logic for Error recovery. Service modules own business rules so
// command handlers remain small and predictable.
use crate::models::safety::{RecoverableErrorRequest, RecoverableErrorResponse};

/// Implements the recoverable error guidance operation for Error recovery.
pub fn recoverable_error_guidance(request: RecoverableErrorRequest) -> RecoverableErrorResponse {
    let recovery = match request.code.as_str() {
        "project_missing" => vec![
            "Choose another project folder.".to_string(),
            "Remove the missing project from Recent Projects.".to_string(),
        ],
        "save_failed" => vec![
            "Check that the project folder is writable.".to_string(),
            "Use Save As or copy the project folder if the disk location is unavailable."
                .to_string(),
        ],
        "search_failed" => vec![
            "Save open documents and retry the search.".to_string(),
            "If the index is stale, reopen the project to rebuild it.".to_string(),
        ],
        "model_failed" => vec![
            "Check the selected model profile endpoint.".to_string(),
            "Retry after the model service is ready.".to_string(),
        ],
        _ => vec!["Try the action again after checking the project state.".to_string()],
    };

    RecoverableErrorResponse {
        code: request.code,
        message: request.message,
        recovery,
        severity: "recoverable".to_string(),
    }
}
