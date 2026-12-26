// Implements context-selection behavior for Budget awareness projection. These services decide
// which project documents are included while keeping selection traceable.
use crate::models::context::{ContextAssemblyPlan, OutputClass};
use crate::models::context_budget_awareness::{ContextBudgetDocument, ContextBudgetSummary};
use crate::models::context_pin_context_entries::ContextEntryCandidate;
use crate::services::ai_harness::budget::pack_candidates;

/// Defines the DEFAULT CONTEXT LIMIT constant used by Budget awareness projection.
pub const DEFAULT_CONTEXT_LIMIT: usize = 32_768;

/// Implements the estimate context tokens operation for Budget awareness projection.
pub fn estimate_context_tokens(content: &str) -> usize {
    content.len()
}

/// Implements the build budget plan operation for Budget awareness projection.
pub fn build_budget_plan(
    workflow: &str,
    active_document: Option<&ContextBudgetDocument>,
    candidates: &[ContextEntryCandidate],
    limit: usize,
) -> (ContextAssemblyPlan, ContextBudgetSummary, Vec<String>) {
    let input = active_document.map_or(0, |document| estimate_context_tokens(&document.content));
    let active_id = active_document.map(|document| document.document_id.as_str()).unwrap_or("none");
    let class = match workflow {
        "continuity_audit" | "quality_evaluation" => OutputClass::Analysis,
        "rewrite" | "expand" | "condense" => OutputClass::Selection,
        "broad_rewrite" | "stress_test" => OutputClass::Prose,
        _ => OutputClass::Chat,
    };
    let (plan, _) = pack_candidates(active_id, workflow, input, candidates, limit, class);
    let estimated_input_tokens = plan.estimated_input_tokens;
    let reserve = plan.budget.as_ref().unwrap();
    let total =
        estimated_input_tokens.saturating_add(reserve.minimum).saturating_add(reserve.margin);
    let usage_ratio = if limit == 0 { 1.0 } else { total as f64 / limit as f64 };
    let (severity, message, mut warnings) =
        budget_status(total, limit, plan.included.len(), active_document.is_some());
    if let Err(reason) = reserve.require_fit() {
        warnings.push(reason)
    }
    let summary = ContextBudgetSummary {
        included_count: plan.included.len(),
        excluded_count: plan.excluded.len(),
        truncated_count: 0,
        estimated_input_tokens,
        limit,
        usage_ratio,
        severity,
        message,
    };

    (plan, summary, warnings)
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

    if limit > 0 && estimated_input_tokens >= limit.saturating_sub(limit / 5) {
        warnings.push("Context is close to the configured model limit.".to_string());
        return (
            "warning".to_string(),
            "Context is close to the configured model limit.".to_string(),
            warnings,
        );
    }

    ("ok".to_string(), "Context fits within the configured model limit.".to_string(), warnings)
}
