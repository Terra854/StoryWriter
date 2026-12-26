// Implements AI harness behavior for Large task routing. Model output is parsed, repaired,
// traced, or staged so author content is never silently overwritten.
use crate::models::model_profile::ModelProfile;

/// Defines the LARGE DOCUMENT CHARS constant used by Large task routing.
const LARGE_DOCUMENT_CHARS: usize = 3_000;
/// Defines the LARGE CONTEXT TOKENS constant used by Large task routing.
const LARGE_CONTEXT_TOKENS: usize = 12_000;

/// Enumerates the supported Large Task Workflow states for Large task routing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LargeTaskWorkflow {
    AssistantBroadRewrite,
    ContinuityAudit,
    LongFormGeneration,
    StoryQualityEvaluation,
}

/// Serializes large-task workflow identifiers for routing decisions.
impl LargeTaskWorkflow {
    /// Returns the stable string identifier stored in traces and results.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AssistantBroadRewrite => "assistant_broad_rewrite",
            Self::ContinuityAudit => "continuity_audit",
            Self::LongFormGeneration => "long_form_generation",
            Self::StoryQualityEvaluation => "story_quality_evaluation",
        }
    }
}

/// Enumerates the supported Large Task Route Mode states for Large task routing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LargeTaskRouteMode {
    Direct,
    Decomposed,
}

/// Serializes large-task route modes for harness reports.
impl LargeTaskRouteMode {
    /// Returns the stable string identifier stored in traces and results.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Direct => "direct",
            Self::Decomposed => "decomposed",
        }
    }
}

/// Carries Large Task Route Input data across the Large task routing backend boundary.
#[derive(Debug, Clone, Copy)]
pub struct LargeTaskRouteInput<'a> {
    pub workflow: LargeTaskWorkflow,
    pub model_profile: Option<&'a ModelProfile>,
    pub document_chars: usize,
    pub context_tokens: usize,
    pub request_kind: Option<&'a str>,
}

/// Carries Large Task Route Selection data across the Large task routing backend boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LargeTaskRouteSelection {
    pub workflow: String,
    pub route_mode: String,
    pub decomposition_enabled: bool,
    pub large_task: bool,
    pub reason: String,
}

/// Carries Large Task Profile Route Input data across the Large task routing backend boundary.
#[derive(Debug, Clone, Copy)]
pub struct LargeTaskProfileRouteInput<'a> {
    pub decomposition_enabled: bool,
    pub broad_rewrite_strategy: &'a str,
    pub context_limit: usize,
}

/// Implements the select large task route operation for Large task routing.
pub fn select_large_task_route(input: LargeTaskRouteInput<'_>) -> LargeTaskRouteSelection {
    let decomposition_enabled =
        input.model_profile.is_some_and(profile_uses_large_task_decomposition);
    select_large_task_route_with_decomposition(
        input.workflow,
        decomposition_enabled,
        input.document_chars,
        input.context_tokens,
        input.request_kind,
    )
}

/// Resolve fit after the exact target, required pins and minimum output are known.
/// Splitting cannot repair an impossible output cap or an empty input allowance.
pub fn route_by_budget(
    budget: &crate::models::context::TokenBudget,
    allow_split: bool,
) -> Result<LargeTaskRouteMode, String> {
    if budget.shortfall == 0 {
        return Ok(LargeTaskRouteMode::Direct);
    }
    if allow_split
        && budget.preferred >= budget.minimum
        && budget.window.saturating_sub(budget.margin) > budget.minimum
    {
        return Ok(LargeTaskRouteMode::Decomposed);
    }
    budget.require_fit().map(|_| LargeTaskRouteMode::Direct)
}

/// Implements the select large task route for profile operation for Large task routing.
pub fn select_large_task_route_for_profile(
    workflow: LargeTaskWorkflow,
    profile: Option<LargeTaskProfileRouteInput<'_>>,
    document_chars: usize,
    context_tokens: usize,
    request_kind: Option<&str>,
) -> LargeTaskRouteSelection {
    let decomposition_enabled = profile.is_some_and(|profile| {
        profile.decomposition_enabled || profile.broad_rewrite_strategy == "decomposed_sections"
    });
    let effective_context_tokens = context_tokens;
    select_large_task_route_with_decomposition(
        workflow,
        decomposition_enabled,
        document_chars,
        effective_context_tokens,
        request_kind,
    )
}

/// Implements the select large task route with decomposition operation for Large task routing.
fn select_large_task_route_with_decomposition(
    workflow: LargeTaskWorkflow,
    decomposition_enabled: bool,
    document_chars: usize,
    context_tokens: usize,
    request_kind: Option<&str>,
) -> LargeTaskRouteSelection {
    let large_task = workflow == LargeTaskWorkflow::AssistantBroadRewrite
        || document_chars >= LARGE_DOCUMENT_CHARS
        || context_tokens >= LARGE_CONTEXT_TOKENS
        || request_kind.map(request_kind_is_large).unwrap_or(false);
    let route_mode = if decomposition_enabled && large_task {
        LargeTaskRouteMode::Decomposed
    } else {
        LargeTaskRouteMode::Direct
    };
    let reason = if !decomposition_enabled {
        "Model profile has large-task decomposition disabled.".to_string()
    } else if !large_task {
        "Request is small enough for the direct route.".to_string()
    } else {
        format!("Model profile enables large-task decomposition for {}.", workflow.as_str())
    };

    LargeTaskRouteSelection {
        workflow: workflow.as_str().to_string(),
        route_mode: route_mode.as_str().to_string(),
        decomposition_enabled,
        large_task,
        reason,
    }
}

/// Implements the profile uses large task decomposition operation for Large task routing.
pub fn profile_uses_large_task_decomposition(profile: &ModelProfile) -> bool {
    profile.decomposition_enabled || profile.broad_rewrite_strategy == "decomposed_sections"
}

/// Implements the request kind is large operation for Large task routing.
fn request_kind_is_large(kind: &str) -> bool {
    let normalized = kind.trim().to_ascii_lowercase();
    matches!(
        normalized.as_str(),
        "broad_rewrite"
            | "multi_section"
            | "large_continuity_audit"
            | "long_form_generation"
            | "story_quality_evaluation"
    )
}
