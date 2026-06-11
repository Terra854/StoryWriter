// Implements context-selection behavior for Budget awareness. These services decide which
// project documents are included while keeping selection traceable.
use std::path::Path;

use crate::models::context_budget_awareness::{
    ContextBudgetAwarenessRequest, ContextBudgetAwarenessResponse,
};
use crate::services::project_store::manifest_repository::read_manifest;

use super::budget_awareness_projection::{build_budget_plan, DEFAULT_CONTEXT_LIMIT};

/// Implements the summarize context budget operation for Budget awareness.
pub fn summarize_context_budget(
    request: ContextBudgetAwarenessRequest,
) -> Result<ContextBudgetAwarenessResponse, String> {
    let root = Path::new(&request.project_path);
    read_manifest(root)?;

    let workflow = request.workflow.as_deref().unwrap_or("assistant_chat");
    let limit = request.context_limit.unwrap_or(DEFAULT_CONTEXT_LIMIT);
    let (context_plan, summary, warnings) = build_budget_plan(
        workflow,
        request.active_document.as_ref(),
        &request.context_candidates,
        limit,
    );

    Ok(ContextBudgetAwarenessResponse { summary, context_plan, warnings })
}
