//! Local planning of chat's first provider call. Permission, tool checks and transport
//! admission remain separate, and a later repair must pass its own rendered budget.
use super::{
    AssistantAvailableDocument, AssistantChatRequest, ModelProfile, Scope, PLANNING_CHAT,
    PLANNING_SCENE,
};
use crate::models::{context::TokenBudget, project_workspace::ProjectWorkspace};
use crate::services::ai_harness::{
    assistant_chat, assistant_rewrite_decomposition, large_task_routing, memory_scope::Evidence,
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
fn details(budget: &TokenBudget, phase: &str, request: &AssistantChatRequest) -> Value {
    let target = request.loaded_document.as_ref();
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
fn omissions(evidence: &Evidence, retained: &[super::ContextEntryCandidate]) -> Vec<usize> {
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
fn with_render_context<T>(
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
    PLANNING_SCENE.sync_scope(scene, || PLANNING_CHAT.sync_scope(context, render))
}

/// Reuse the frozen target and catalog instead of loading documents again. Only the
/// user-selected route may change the first prompt or its response class.
pub(super) fn plan(
    input: &Value,
    workspace: ProjectWorkspace,
    profile: &ModelProfile,
    scope: &Scope,
    catalog: &[AssistantAvailableDocument],
    evidence: &Evidence,
    guidance: Option<&str>,
    blockers: &mut Vec<String>,
) -> Result<Plan, String> {
    let mut request = AssistantChatRequest::deserialize(input).map_err(|_| "invalid_ai_request")?;
    with_render_context(scope, evidence, guidance, || {
        let mut direct_profile = profile.clone();
        select_direct(&mut direct_profile);
        let (prepared, rewrite_shortfall) = assistant_chat::preview_first_request(
            &mut request,
            workspace,
            catalog,
            &evidence.candidates,
            &direct_profile,
        )?;
        let budget = prepared.context_plan.budget.as_ref().ok_or("budget_exceeded")?;
        let semantic = prepared.workflow == assistant_chat::SEMANTIC_REWRITE_CONTRACT_WORKFLOW;
        let mut direct = details(budget, if semantic { "contract" } else { "chat" }, &request);
        let turns = assistant_chat::selected_conversation_messages(
            &request.conversation_turns,
            profile.context_limit,
        );
        let retained = prepared.messages.len().saturating_sub(2);
        direct["omitted_history"] = json!(turns.len().saturating_sub(retained));
        direct["omitted_evidence"] = json!(omissions(evidence, &prepared.context_candidates));
        let mut result = Plan {
            direct,
            automatic: None,
            sections: 0,
            routes: vec!["direct"],
            default_route: "direct",
        };
        let direct_fits = budget.shortfall == 0 && rewrite_shortfall == 0;
        let legacy_wide = request.creative.is_none()
            && request.selection_attachment.is_none()
            && !matches!(
                request.sampling_mode.as_deref().unwrap_or_default().trim().to_lowercase().as_str(),
                "editing" | "edit" | "ask" | "ask_mode"
            )
            && assistant_chat::question_requests_document_wide_edit(request.question.trim());
        let can_split = large_task_routing::profile_uses_large_task_decomposition(profile)
            && (semantic
                || assistant_rewrite_decomposition::explicit_broad_revision(&request)
                || (legacy_wide && !direct_fits));
        if can_split {
            match assistant_rewrite_decomposition::planned_rewrite_budget(
                &request,
                profile,
                catalog,
                &evidence.candidates,
                guidance,
            ) {
                Ok((sections, first, retained)) if first.shortfall == 0 => {
                    let mut summary = details(&first, "sections", &request);
                    summary["omitted_history"] = json!(turns.len());
                    summary["omitted_evidence"] = json!(omissions(evidence, &retained));
                    result.sections = sections;
                    result.automatic = Some(summary);
                    result.default_route = "automatic";
                    result.routes =
                        if direct_fits { vec!["automatic", "direct"] } else { vec!["automatic"] };
                    return Ok(result);
                }
                Err(error) if matches!(error.as_str(), "cancelled" | "deadline_exceeded") => {
                    return Err(error);
                }
                Err(error) if error.starts_with("attempt_limit") && !direct_fits => {
                    blockers.push("The section plan requires too many calls. Shorten the target or choose a larger context window.".into());
                }
                _ if !direct_fits => {
                    blockers.push("The approved context also exceeds the section plan. Remove a pin or choose a larger context window.".into());
                }
                _ => {}
            }
        }
        if rewrite_shortfall > 0 {
            blockers.push(format!("The rewrite after planning is short by at least {rewrite_shortfall} tokens. Shorten the target or choose a larger context window."));
        } else if budget.shortfall > 0 {
            let base = result.direct["instruction_tokens"].as_u64().unwrap_or_default() as usize;
            let fixed = base.saturating_add(budget.minimum).saturating_add(budget.margin);
            let message = if fixed > profile.context_limit {
                "The chat instructions alone exceed this window. Choose a larger context window or use Ask for advice without edits."
            } else {
                "The first chat request exceeds this window even after optional context was removed. Shorten the target, remove a pin or choose a larger context window."
            };
            blockers.push(message.into());
        }
        Ok(result)
    })
}
