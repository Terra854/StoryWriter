//! Render the initial request before issuing an approval. Only aggregate costs and local
//! omission indices cross this boundary. Later repairs and follow-ups are budgeted separately.
use super::{
    chat_budget, AssistantAvailableDocument, ContextEntryCandidate, ContinueRequest,
    ContinuityAuditRequest, ModelProfile, Scope, SelectionEditRequest, WorldEntry, PLANNING_RENDER,
    PLANNING_SCENE,
};
use crate::models::{
    ai_harness_assistant_chat::AssistantLoadedDocument,
    context::{ContextAssemblyPlan, TokenBudget},
    project_workspace::ProjectWorkspace,
};
use crate::services::{
    ai_harness::{budget::required, continue_writing, memory_scope::Evidence, selection_edit},
    continuity::continuity_audit::first_call,
};
use serde::Deserialize;
use serde_json::{json, Value};

/// Formatting inputs only. This temporary scope does not grant document access.
pub(super) struct RenderContext {
    pub guidance: Option<String>,
    pub selection: Option<(usize, String)>,
    pub confirmed_only: bool,
}

/// Retain cost and omission counts, never another copy of the rendered prompt.
pub(super) struct Plan {
    pub direct: Value,
    pub automatic: Option<Value>,
    pub sections: usize,
    pub routes: Vec<&'static str>,
    pub default_route: &'static str,
}

/// Charge message roles and framing, system policy, catalog, evidence formatting and all
/// user text. The estimate is the same conservative byte bound used by the transport.
pub(super) fn details(
    budget: &TokenBudget,
    phase: &str,
    target: Option<&AssistantLoadedDocument>,
) -> Value {
    let instructions = budget
        .components
        .iter()
        .filter(|part| part.origin == "instructions")
        .map(|part| part.tokens)
        .sum::<usize>();
    json!({
        "estimated":true, "input_tokens":budget.input, "output_tokens":budget.granted,
        "minimum_output":budget.minimum,"preferred_output":budget.preferred,
        "margin":budget.margin, "shortfall":budget.shortfall, "phase":phase,
        "target":target.map(|row|json!({"story_id":row.story_id,"document_id":row.document_id,"title":row.title})),
        "instruction_tokens":instructions,
    })
}

/// Apply the same route narrowing during local planning and after final authorization.
pub(super) fn select_direct(profile: &mut ModelProfile) {
    profile.decomposition_enabled = false;
    profile.broad_rewrite_strategy = "full_document_markdown".into();
}

/// Mark only omitted excerpts by local preview index. A later pass may still use a
/// reviewed source, so keep all approved source text visible to the author.
pub(super) fn omissions(evidence: &Evidence, retained: &[ContextEntryCandidate]) -> Vec<usize> {
    let kept: std::collections::HashSet<_> =
        retained.iter().map(|c| (&c.item_type, &c.id, &c.content)).collect();
    evidence
        .candidates
        .iter()
        .enumerate()
        .filter_map(|(index, c)| {
            (!kept.contains(&(&c.item_type, &c.id, &c.content))).then_some(index)
        })
        .collect()
}

/// Simulate formatting for this synchronous render only. No profile, catalog or tool
/// permissions are installed in the operation-local authorization slot.
pub(super) fn with_render_context<T>(
    scope: &Scope,
    evidence: &Evidence,
    guidance: Option<&str>,
    render: impl FnOnce() -> T,
) -> T {
    let context = RenderContext {
        selection: evidence.selection.as_ref().map(|s| (s.bytes(), s.excerpt.clone())),
        guidance: guidance.map(str::to_owned),
        confirmed_only: scope.confirmed_only,
    };
    let scene = scope.temporal.clone().unwrap_or_default();
    PLANNING_SCENE.sync_scope(scene, || PLANNING_RENDER.sync_scope(context, render))
}

/// Return the final reserve after optional evidence is dropped. A required source can
/// block submission but must never silently turn into an omission.
fn describe(
    phase: &str,
    target: Option<&AssistantLoadedDocument>,
    context: &ContextAssemblyPlan,
    retained: &[ContextEntryCandidate],
    evidence: &Evidence,
) -> Result<Value, String> {
    let budget = context.budget.as_ref().ok_or("budget_unknown")?;
    let omitted = omissions(evidence, retained);
    if omitted.iter().any(|index| required(&evidence.candidates[*index])) {
        return Err("budget_exceeded: a required source could not be included".into());
    }
    let mut value = details(budget, phase, target);
    value["omitted_evidence"] = json!(omitted);
    Ok(value)
}

/// Only offer a route when its exact first prompt and minimum response can coexist.
/// Keep a blocked direct estimate visible if the profile has no usable alternative.
#[allow(clippy::too_many_arguments)]
pub(super) fn plan(
    workflow: &str,
    input: &Value,
    workspace: ProjectWorkspace,
    profile: &ModelProfile,
    scope: &Scope,
    catalog: &[AssistantAvailableDocument],
    world: &[WorldEntry],
    evidence: &Evidence,
    guidance: Option<&str>,
    blockers: &mut Vec<String>,
) -> Result<Plan, String> {
    if workflow == "chat" {
        return chat_budget::plan(
            input, workspace, profile, scope, catalog, evidence, guidance, blockers,
        );
    }
    with_render_context(scope, evidence, guidance, || {
        let mut automatic = None;
        let mut sections = 0;
        let mut too_many = false;
        let direct = if workflow == "continuity" {
            let request =
                ContinuityAuditRequest::deserialize(input).map_err(|_| "invalid_ai_request")?;
            let target = request.loaded_document.as_ref();
            let preview = first_call::preview(&request, profile, world, &evidence.candidates)?;
            let direct = describe(
                "continuity",
                target,
                &preview.direct.context_plan,
                &preview.direct.context_candidates,
                evidence,
            )?;
            match preview.automatic {
                Ok(Some((count, first))) => {
                    let mut summary = describe(
                        "continuity_section",
                        target,
                        &first.context_plan,
                        &first.context_candidates,
                        evidence,
                    )?;
                    if summary["shortfall"] == 0 {
                        summary["section_count"] = json!(count);
                        sections = count;
                        automatic = Some(summary);
                    }
                }
                Ok(None) => {}
                Err(reason) if reason.starts_with("attempt_limit") => too_many = true,
                Err(reason) if reason.starts_with("budget_exceeded") => {}
                Err(reason) => return Err(reason),
            }
            direct
        } else {
            let prepared = if workflow == "continue" {
                let request =
                    ContinueRequest::deserialize(input).map_err(|_| "invalid_ai_request")?;
                continue_writing::prepare(&request, profile, &evidence.candidates)?
            } else {
                let request =
                    SelectionEditRequest::deserialize(input).map_err(|_| "invalid_ai_request")?;
                selection_edit::preview_first_request(
                    &request,
                    workspace,
                    catalog,
                    &evidence.candidates,
                    profile,
                )?
            };
            // An insertion may disclose no title. Never widen an excerpt's visible scope
            // solely to give a budget a document label.
            describe(
                workflow,
                None,
                &prepared.context_plan,
                &prepared.context_candidates,
                evidence,
            )?
        };
        let fits = direct["shortfall"] == 0;
        let (default_route, routes) = if automatic.is_some() {
            ("automatic", if fits { vec!["automatic", "direct"] } else { vec!["automatic"] })
        } else {
            if !fits {
                blockers.push(if too_many {
                    "The audit requires too many sections. Shorten the target or choose a larger context window."
                } else if evidence.candidates.iter().any(required) {
                    "Required pins and instructions leave too little room for the first request. Remove a pin or choose a larger context window."
                } else {
                    "The first request exceeds this window after optional context was removed. Shorten the target or choose a larger context window."
                }.into());
            }
            ("direct", vec!["direct"])
        };
        Ok(Plan { direct, automatic, sections, routes, default_route })
    })
}
