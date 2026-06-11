// Implements AI harness behavior for Context selection transparency. Model output is parsed,
// repaired, traced, or staged so author content is never silently overwritten.
use crate::models::ai_harness_context_selection_transparency::{
    ContextSelectionTransparencyRequest, ContextSelectionTransparencyResponse,
};

/// Implements the summarize context selection operation for Context selection transparency.
pub fn summarize_context_selection(
    request: ContextSelectionTransparencyRequest,
) -> ContextSelectionTransparencyResponse {
    let included_count = request.context_plan.included.len();
    let truncated_count = request.context_plan.truncated.len();
    let excluded_count = request.context_plan.excluded.len();

    ContextSelectionTransparencyResponse {
        summary: format!(
            "{included_count} included · {truncated_count} truncated · {excluded_count} excluded · {} / {} tokens",
            request.context_plan.estimated_input_tokens,
            request.context_plan.limit
        ),
        included_count,
        truncated_count,
        excluded_count,
        context_plan: request.context_plan,
    }
}
