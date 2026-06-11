// Implements context-selection behavior for Budget awareness projection. These services decide
// which project documents are included while keeping selection traceable.
use crate::models::context::{ContextAssemblyPlan, ContextItem};
use crate::models::context_budget_awareness::{ContextBudgetDocument, ContextBudgetSummary};
use crate::models::context_pin_context_entries::ContextEntryCandidate;

/// Defines the DEFAULT CONTEXT LIMIT constant used by Budget awareness projection.
pub const DEFAULT_CONTEXT_LIMIT: usize = 32_768;

/// Implements the estimate context tokens operation for Budget awareness projection.
pub fn estimate_context_tokens(content: &str) -> usize {
    content.len() / 4 + 1
}

/// Implements the build budget plan operation for Budget awareness projection.
pub fn build_budget_plan(
    workflow: &str,
    active_document: Option<&ContextBudgetDocument>,
    candidates: &[ContextEntryCandidate],
    limit: usize,
) -> (ContextAssemblyPlan, ContextBudgetSummary, Vec<String>) {
    let mut estimated_input_tokens =
        active_document.map(|document| estimate_context_tokens(&document.content)).unwrap_or(0);
    let included: Vec<_> = candidates
        .iter()
        .map(|candidate| {
            estimated_input_tokens += estimate_context_tokens(&candidate.content);
            context_item_from_candidate(candidate)
        })
        .collect();
    let usage_ratio = if limit == 0 { 1.0 } else { estimated_input_tokens as f64 / limit as f64 };
    let (severity, message, warnings) =
        budget_status(estimated_input_tokens, limit, included.len(), active_document.is_some());
    let active_id = active_document.map(|document| document.document_id.as_str()).unwrap_or("none");
    let plan = ContextAssemblyPlan {
        id: format!("context_budget_{}_{}", active_id, workflow),
        workflow: workflow.to_string(),
        included,
        excluded: Vec::new(),
        truncated: Vec::new(),
        estimated_input_tokens,
        limit,
    };
    let summary = ContextBudgetSummary {
        included_count: plan.included.len(),
        excluded_count: 0,
        truncated_count: 0,
        estimated_input_tokens,
        limit,
        usage_ratio,
        severity,
        message,
    };

    (plan, summary, warnings)
}

/// Implements the context item from candidate operation for Budget awareness projection.
fn context_item_from_candidate(candidate: &ContextEntryCandidate) -> ContextItem {
    ContextItem {
        item_type: candidate.item_type.clone(),
        id: candidate.id.clone(),
        title: candidate.title.clone(),
        content: candidate.content.clone(),
        reason: candidate.reason.clone(),
        priority: candidate.priority,
    }
}

/// Implements the budget status operation for Budget awareness projection.
fn budget_status(
    estimated_input_tokens: usize,
    limit: usize,
    included_count: usize,
    has_active_document: bool,
) -> (String, String, Vec<String>) {
    let mut warnings = Vec::new();
    if !has_active_document {
        warnings.push("Open a document to estimate active manuscript context.".to_string());
    }
    if included_count == 0 {
        warnings.push("No extra context entries are selected.".to_string());
    }

    if estimated_input_tokens > limit {
        warnings.push(
            "Selected context exceeds the model limit; full documents were not truncated."
                .to_string(),
        );
        return (
            "over_limit".to_string(),
            "Context exceeds the configured model limit.".to_string(),
            warnings,
        );
    }

    if limit > 0 && estimated_input_tokens * 100 >= limit * 80 {
        warnings.push("Context is close to the configured model limit.".to_string());
        return (
            "warning".to_string(),
            "Context is close to the configured model limit.".to_string(),
            warnings,
        );
    }

    ("ok".to_string(), "Context fits within the configured model limit.".to_string(), warnings)
}
