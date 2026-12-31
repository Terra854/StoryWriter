// Implements continuity-review behavior for Continuity audit. Findings and suggested edits
// stay reviewable instead of mutating manuscript files directly.
mod citation_repair;
use super::finding_evidence;
use super::record_disputes::review_record_disputes;
use super::section_evidence::{direct_comparisons, Ledger, SceneMemory};
use std::collections::HashMap;
use std::path::Path;
use std::time::Instant;

use serde_json::{json, Value};

use crate::models::ai_harness_assistant_chat::{
    AssistantActiveDocument, AssistantContextDocumentRequest, AssistantLoadedDocument,
    AssistantModelMessage, AssistantRetrievalStep,
};
use crate::models::ai_harness_structured_responses::{
    StructuredResponseInterpretRequest, StructuredResponseInterpretResult,
};
use crate::models::context::{ContextAssemblyPlan, OutputClass};
use crate::models::context_pin_context_entries::ContextEntryCandidate;
use crate::models::continuity_audit::{
    empty_continuity_metadata, AuditCitation, AuditCoverage, ContinuityAuditPhaseTrace,
    ContinuityAuditRequest, ContinuityAuditResponse, ContinuityPreparedRequest,
    ContinuityWorldbuildingCatalogItem,
};
use crate::models::continuity_issue::{
    ContinuityIssue, ContinuityIssueRange, ContinuityIssueSuggestedEdit,
};
use crate::models::model_profile::ModelProfile;
use crate::models::project_workspace::{ProjectDocumentContent, ProjectWorkspace};
use crate::models::structured_response::StructuredResponse;
use crate::models::world_category::WorldCategory;
use crate::models::world_entry::WorldEntry;
use crate::models::world_store_edit_world_entries::ReadWorldEntryRequest;
use crate::services::ai_harness::assistant_chat::{
    apply_requested_context_documents, build_document_catalog, checked_context_requests,
};
use crate::services::ai_harness::budget::{estimate_messages, plan_budget};
use crate::services::ai_harness::budget::{fit_rendered, pack_candidates, rendered_budget};
use crate::services::ai_harness::context_assembly::DEFAULT_CONTEXT_LIMIT;
use crate::services::ai_harness::document_sections::{
    bounded_sections, detect_document_sections, read_only_overlap, DocumentSection,
};
use crate::services::ai_harness::instruction_packs::instruction_pack_for_workflow;
use crate::services::ai_harness::model_connection_profiles::{
    active_model_profile, send_chat_completion_with_options, ChatCompletionOptions,
};
use crate::services::ai_harness::response_recovery::{
    interpret_structured_response, recovery_trace,
};
use crate::services::ai_harness::structured_responses::contract_for_workflow;
use crate::services::ai_harness::text_edit::{
    find_unique_text_range, resolve_text_edit_for_content, slice_by_utf16_range,
    text_edit_ranges_overlap,
};
use crate::services::ai_harness::trace_writer::write_trace;
use crate::services::ai_harness::{disclosure, model_client, operations};
use crate::services::context::pin_context_entries_projection::project_pinned_context_entries;
use crate::services::continuity::continuity_issue_state::{
    apply_persisted_issue_states, decision_key,
};
use crate::services::project_store::project_lifecycle;
use crate::services::world_store::create_world_categories::read_world_categories;
use crate::services::world_store::create_world_entries::read_world_entries;
use crate::services::world_store::edit_world_entries::read_world_entry;

/// Defines the WORKFLOW constant used by Continuity audit.
const WORKFLOW: &str = "continuity_audit";
/// Defines the DEFAULT MAX AUDIT MODEL PASSES constant used by Continuity audit.
const DEFAULT_MAX_AUDIT_MODEL_PASSES: usize = 5;
/// Defines the OPEN EDITOR BLANK CONTEXT constant used by Continuity audit.
const OPEN_EDITOR_BLANK_CONTEXT: &str = "[Open editor version is blank.]";
/// Defines the DOCUMENT BLANK CONTEXT constant used by Continuity audit.
const DOCUMENT_BLANK_CONTEXT: &str = "[Document is blank.]";

/// Use the same prepared catalog and draft snapshots for preview admission and dispatch.
pub fn planned_audit_targets(
    request: &ContinuityAuditRequest,
    profile: &ModelProfile,
    entries: &[WorldEntry],
) -> Result<usize, String> {
    let root = Path::new(&request.project_path);
    let document = read_active_manuscript_document(root, request)?;
    if document.content.trim().is_empty() {
        return Ok(0);
    }
    let catalog = build_worldbuilding_catalog(entries, &read_world_categories(root)?, true);
    let candidates = build_context_candidates(root, request, entries, &request.context_documents)?;
    Ok(audit_targets(&document, profile, &chapter_catalog(request), &catalog, &candidates)?.len())
}

/// Preview authorization must budget the same ranked excerpts used at dispatch.
pub fn planned_audit_targets_with_candidates(
    request: &ContinuityAuditRequest,
    profile: &ModelProfile,
    entries: &[WorldEntry],
    candidates: &[ContextEntryCandidate],
) -> Result<usize, String> {
    let root = Path::new(&request.project_path);
    let document = read_active_manuscript_document(root, request)?;
    if document.content.trim().is_empty() {
        return Ok(0);
    }
    let catalog = build_worldbuilding_catalog(entries, &[], false);
    Ok(audit_targets(&document, profile, &chapter_catalog(request), &catalog, candidates)?.len())
}

/// Leave enough space for a bounded evidence ledger, neighbors, target labels and output.
pub fn audit_section_allowance(window: usize, fixed_bytes: usize) -> usize {
    let base = plan_budget(window, 0, OutputClass::Analysis, None);
    let fixed = fixed_bytes
        .saturating_add((window / 12).min(2048))
        .saturating_add(2 * (window / 128).min(96))
        .saturating_add(192 + SECTION_REPAIR.len());
    window.saturating_sub(base.margin + base.minimum).saturating_sub(fixed)
}

/// Only the approved projected request can contribute additional chapter names.
/// Bound the optional title list separately from required evidence and target prose.
fn chapter_catalog(request: &ContinuityAuditRequest) -> String {
    let mut list = String::new();
    for doc in &request.loaded_context_documents {
        if doc.story_id == "world-entry"
            || !disclosure::permits(&doc.story_id, &doc.document_id)
            || (Some(&doc.story_id) == request.story_id.as_ref()
                && Some(&doc.document_id) == request.document_id.as_ref())
        {
            continue;
        }
        let line = format!("\n- manuscript/{}/{} | {}", doc.story_id, doc.document_id, doc.title);
        if list.len() + line.len() > 2048 {
            break;
        }
        list.push_str(&line);
    }
    list
}

/// Empty targets mean the direct path fits. When splitting is authorized, measure the
/// same section wrapper and required pins used by actual dispatch before setting limits.
fn audit_targets(
    document: &ProjectDocumentContent,
    profile: &ModelProfile,
    chapters: &str,
    catalog: &[ContinuityWorldbuildingCatalogItem],
    candidates: &[ContextEntryCandidate],
) -> Result<Vec<DocumentSection>, String> {
    use crate::services::ai_harness::large_task_routing::profile_uses_large_task_decomposition;
    let window = profile.context_limit;
    let (plan, selected) = build_context_plan(document, candidates, window);
    let direct = build_prepared_request(
        document,
        catalog.to_vec(),
        plan,
        selected,
        chapters,
        Some(profile),
        None,
    )?;
    let budget = direct.context_plan.budget.ok_or("budget_unknown")?;
    if !profile_uses_large_task_decomposition(profile) {
        budget.require_fit()?;
        return Ok(vec![]);
    }
    if budget.shortfall == 0 && detect_document_sections(&document.content).len() < 2 {
        return Ok(vec![]);
    }
    let empty = ProjectDocumentContent { content: String::new(), ..document.clone() };
    let pins = candidates
        .iter()
        .filter(|c| crate::services::ai_harness::budget::required(c))
        .cloned()
        .collect::<Vec<_>>();
    let (plan, selected) = build_context_plan(&empty, &pins, window);
    let base = build_prepared_request(
        &empty,
        catalog.to_vec(),
        plan,
        selected,
        chapters,
        Some(profile),
        Some(SECTION_INSTRUCTION),
    )?;
    let fixed = estimate_messages(&base.messages)?;
    let allowance = audit_section_allowance(window, fixed);
    if allowance == 0 {
        let required = fixed
            .saturating_add((window / 12).min(2048))
            .saturating_add(2 * (window / 128).min(96))
            .saturating_add(193 + SECTION_REPAIR.len());
        plan_budget(window, required, OutputClass::Analysis, None).require_fit()?;
    }
    let sections = bounded_sections(&document.content, allowance)?;
    if sections.len() > 128 {
        return Err("attempt_limit: choose a smaller manuscript range or larger window".into());
    }
    Ok(sections)
}

/// Bounded replies must cite exact spans. They may not edit the read-only source ledger.
const SECTION_INSTRUCTION: &str = "For each issue, copy the disputed value from the current target into current_fact. No explicit value here means no issue. Compare it with prior descriptions of that same property and with loaded records. Omit unrelated record disputes.";

/// Reserve this bounded correction in section planning, including the smallest windows.
const SECTION_REPAIR: &str = "Recheck this same target. Return the complete JSON review. Use success for a completed review even when sources conflict. Cite the exact current wording with section_id CURRENT in every issue. Omit earlier-only findings. Never invent evidence.";

/// A missing body is an incomplete audit, never a reason to resend the same prompt.
enum FollowUp {
    Finished,
    Continue,
    Missing(&'static str),
}

/// Resolve only catalog IDs from the original disclosure. Fit the complete next
/// prompt before recording a successful retrieval or disclosing any further text.
#[allow(clippy::too_many_arguments)]
fn resolve_follow_up(
    request: &ContinuityAuditRequest,
    workspace: &ProjectWorkspace,
    active: &ProjectDocumentContent,
    response: &StructuredResponse,
    pass: usize,
    can_continue: bool,
    working: &mut Vec<AssistantContextDocumentRequest>,
    candidates: &mut Vec<ContextEntryCandidate>,
    steps: &mut Vec<AssistantRetrievalStep>,
    prepare: impl FnOnce(&[ContextEntryCandidate]) -> Result<ContinuityPreparedRequest, String>,
) -> Result<FollowUp, String> {
    operations::checkpoint()?;
    // A malformed or denied member must block the whole batch. Sending only its
    // valid siblings would let the model report success without essential evidence.
    let Ok(requests) = checked_context_requests(&response.proposed_actions) else {
        return Ok(FollowUp::Missing(
            "A requested source is invalid or outside the approved scope.",
        ));
    };
    if requests.is_empty() {
        return Ok(FollowUp::Finished);
    }
    let mut proposed = working.clone();
    let (step, count) = apply_requested_context_documents(
        pass,
        requests,
        &build_document_catalog(workspace),
        &mut proposed,
        &active.story_id,
        &active.document_id,
    );
    let Some(mut step) = step else { return Ok(FollowUp::Missing("No eligible request.")) };
    // Do not echo an out-of-scope identifier or model-supplied rationale back to the review.
    for document in &mut step.requested_documents {
        if document.resolution == "not_found" {
            document.document_id.clear();
            document.story_id.clear();
            document.title.clear();
            document.reason = None;
        }
    }
    steps.push(step);
    let step = steps.last_mut().expect("step was just recorded");
    let blocked = step.requested_documents.iter().find(|d| d.resolution != "added");
    if let Some(blocked) = blocked {
        return Ok(FollowUp::Missing(match blocked.resolution.as_str() {
            "active_document" | "already_in_context" => {
                "The same evidence was requested more than once."
            }
            "over_budget" => "The requested source exceeds the available context.",
            "empty_source" => "The requested source is blank.",
            _ => "The requested source is unavailable in the approved scope.",
        }));
    }
    if !can_continue || count == 0 {
        return Ok(FollowUp::Missing("The audit reached its evidence request limit."));
    }
    let mut next = candidates.clone();
    let mut required = Vec::new();
    for document in &proposed[working.len()..] {
        operations::checkpoint()?;
        if !disclosure::permits(&document.story_id, &document.document_id)
            || (disclosure::pinned_catalog().is_some()
                && loaded_document_for_reference(
                    request,
                    &document.story_id,
                    &document.document_id,
                )
                .is_none())
        {
            return Ok(FollowUp::Missing(
                "The requested source is unavailable in the approved scope.",
            ));
        }
        let Ok(candidate) =
            read_context_document_candidate(Path::new(&request.project_path), request, document)
        else {
            return Ok(FollowUp::Missing("The requested source could not be read."));
        };
        if matches!(candidate.content.as_str(), OPEN_EDITOR_BLANK_CONTEXT | DOCUMENT_BLANK_CONTEXT)
        {
            return Ok(FollowUp::Missing("The requested source is blank."));
        }
        if next.iter().any(|c| {
            c.id == candidate.id
                && c.item_type == candidate.item_type
                && c.content == candidate.content
        }) {
            return Ok(FollowUp::Missing("The same evidence was requested more than once."));
        }
        required.push((candidate.item_type.clone(), candidate.id.clone()));
        upsert_context_candidate(&mut next, candidate);
    }
    let prepared = prepare(&next)?;
    if required.iter().any(|(kind, id)| {
        !prepared.context_candidates.iter().any(|c| c.item_type == *kind && c.id == *id)
    }) || prepared.context_plan.budget.as_ref().is_none_or(|b| b.shortfall > 0)
    {
        for doc in &mut step.requested_documents {
            doc.resolution = "over_budget".into();
        }
        return Ok(FollowUp::Missing("The requested source exceeds the available context."));
    }
    step.continued = true;
    *working = proposed;
    *candidates = next;
    Ok(FollowUp::Continue)
}

/// Runs the continuity audit workflow against manuscript and world context.
pub async fn run_continuity_audit(
    request: ContinuityAuditRequest,
) -> Result<ContinuityAuditResponse, String> {
    let started_at = Instant::now();
    let root = Path::new(&request.project_path);
    let active_document = read_active_manuscript_document(root, &request)?;
    operations::checkpoint()?;
    let model_profile = match model_client::pinned_profile() {
        Some(profile) => Some(profile),
        None if request.model_response.is_some() || !request.model_responses.is_empty() => None,
        None => active_model_profile()?,
    };
    let context_limit = model_profile
        .as_ref()
        .map(|profile| profile.context_limit)
        .unwrap_or(DEFAULT_CONTEXT_LIMIT);
    let route_mode = "direct".to_string();
    let route_reason = "A single audit fits the chosen profile.".to_string();
    let phase_trace = Vec::new();
    // A legacy single-reply fixture represents a single pass. Multi-pass providers
    // must supply each requested reply, including repairs, without look-ahead.
    let max_passes = if request.model_response.is_some() && request.model_responses.is_empty() {
        1
    } else {
        request
            .max_passes
            .unwrap_or(DEFAULT_MAX_AUDIT_MODEL_PASSES)
            .clamp(1, DEFAULT_MAX_AUDIT_MODEL_PASSES)
    };
    let mut mock_responses = request.model_responses.clone();
    if mock_responses.is_empty() {
        if let Some(model_response) = request.model_response.clone() {
            mock_responses.push(model_response);
        }
    }
    let mut working_context_documents = request.context_documents.clone();
    let mut retrieval_steps = Vec::new();
    let mut repair_instruction: Option<String> = None;
    let mut repair_attempted_warning: Option<String> = None;

    operations::checkpoint()?;
    let workspace = project_lifecycle::read_workspace(root)?;
    // Only the frozen category ID belongs to the approved source. A directory
    // read after authorization could introduce renamed labels into a later pass.
    let (mut entries, categories) = match disclosure::pinned_world() {
        Some(entries) => (entries, None),
        None => (read_world_entries(root)?, Some(read_world_categories(root)?)),
    };
    entries.retain(|entry| disclosure::permits("world-entry", &entry.id));
    let worldbuilding_catalog = build_worldbuilding_catalog(
        &entries,
        categories.as_deref().unwrap_or_default(),
        categories.is_some(),
    );
    let chapters = chapter_catalog(&request);
    let mut context_candidates = match disclosure::approved_candidates() {
        Some(approved) => approved,
        None => build_context_candidates(root, &request, &entries, &working_context_documents)?,
    };
    for pass_index in 0..max_passes {
        operations::checkpoint()?;
        if pass_index == 0 && !active_document.content.trim().is_empty() {
            if let Some(profile) = model_profile.as_ref() {
                let targets = audit_targets(
                    &active_document,
                    profile,
                    &chapters,
                    &worldbuilding_catalog,
                    &context_candidates,
                )?;
                if !targets.is_empty() {
                    return audit_sections(
                        &request,
                        max_passes,
                        root,
                        &active_document,
                        workspace,
                        Some(profile),
                        &mock_responses,
                        worldbuilding_catalog,
                        context_candidates,
                        context_limit,
                        phase_trace,
                        targets,
                        "The selected profile permits bounded audit targets.".into(),
                        started_at,
                    )
                    .await;
                }
            }
        }
        let (context_plan, selected) =
            build_context_plan(&active_document, &context_candidates, context_limit);
        let mut prepared_request = build_prepared_request(
            &active_document,
            worldbuilding_catalog.clone(),
            context_plan,
            selected,
            &chapters,
            model_profile.as_ref(),
            repair_instruction.as_deref(),
        )?;
        if active_document.content.trim().is_empty() {
            let parsed_response = StructuredResponse {
                workflow: WORKFLOW.into(),
                status: "not_run".into(),
                user_visible_text: "The open manuscript is empty.".into(),
                proposed_actions: vec![],
                metadata: json!({}),
                warnings: vec![],
                errors: vec![],
            };
            return Ok(ContinuityAuditResponse {
                parsed_response,
                prepared_request,
                retrieval_steps,
                issues: vec![],
                route_mode,
                route_reason,
                coverage: None,
                phase_trace,
                workspace,
            });
        }
        let raw_response = model_response_for_pass(
            pass_index,
            &mock_responses,
            model_profile.as_ref(),
            &prepared_request,
            None,
        )
        .await?;
        operations::checkpoint()?;
        let mut interpretation = interpret_continuity_audit_response(&raw_response)?;
        if let Err(reason) = write_continuity_recovery_trace(root, &raw_response, &interpretation) {
            interpretation.response.warnings.push(reason);
        }
        let mut parsed_response = interpretation.response;
        let follow_up = resolve_follow_up(
            &request,
            &workspace,
            &active_document,
            &parsed_response,
            pass_index + 1,
            pass_index + 1 < max_passes,
            &mut working_context_documents,
            &mut context_candidates,
            &mut retrieval_steps,
            |next| {
                let (plan, selected) = build_context_plan(&active_document, next, context_limit);
                build_prepared_request(
                    &active_document,
                    worldbuilding_catalog.clone(),
                    plan,
                    selected,
                    &chapters,
                    model_profile.as_ref(),
                    repair_instruction.as_deref(),
                )
            },
        )?;
        let gap = match follow_up {
            FollowUp::Continue => continue,
            FollowUp::Missing(reason) => Some(reason),
            FollowUp::Finished if parsed_response.status == "needs_context" => {
                Some("The model requested evidence without a valid source.")
            }
            FollowUp::Finished => None,
        };
        if let Some(reason) = gap {
            parsed_response.status = "partial".into();
            parsed_response.user_visible_text = format!("Incomplete manuscript review. {reason}");
            parsed_response.warnings.push(reason.into());
            parsed_response
                .proposed_actions
                .retain(|a| action_type(a) == "create_continuity_issue");
        }

        review_record_disputes(&prepared_request, &mut parsed_response);
        let mut citation_attempted = false;
        if gap.is_none() && pass_index + 1 < max_passes && repair_instruction.is_none() {
            if let Some(mut amended) = citation_repair::retry(
                root,
                &parsed_response,
                &mut prepared_request,
                pass_index + 1,
                &mock_responses,
                model_profile.as_ref(),
                None,
            )
            .await?
            {
                citation_attempted = true;
                review_record_disputes(&prepared_request, &mut amended);
                parsed_response = amended;
            }
        }
        let mut build_result = continuity_issues_from_response(
            &active_document,
            &mut parsed_response,
            &workspace,
            &prepared_request,
        );
        let mut issues = build_result.issues;

        if gap.is_none()
            && !citation_attempted
            && !build_result.edit_problems.is_empty()
            && can_request_model_repair(
                pass_index,
                max_passes,
                &mock_responses,
                model_profile.as_ref(),
            )
        {
            repair_instruction = Some(invalid_diff_repair_instruction(&build_result.edit_problems));
            repair_attempted_warning = Some(
                "Requested corrected continuity suggested diffs after invalid or conflicting diff proposals."
                    .to_string(),
            );
            continue;
        }

        if let Some(warning) = repair_attempted_warning.as_deref() {
            if !parsed_response.warnings.iter().any(|item| item == warning) {
                parsed_response.warnings.push(warning.to_string());
            }
        }

        if issues.is_empty() && summary_claims_continuity_issues(&parsed_response.user_visible_text)
        {
            // A narrative summary supplies no stable finding or span. Do not promote
            // it into an issue, invent severity or ask the model to manufacture evidence.
            parsed_response.status = "partial".to_string();
            parsed_response.proposed_actions.clear();
            parsed_response.metadata = json!({"verification":"unverified"});
            parsed_response.warnings.push(
                "Unverified summary. The model supplied no source-backed findings or edits."
                    .to_string(),
            );
        }
        let unresolved = apply_persisted_issue_states(
            root,
            &workspace,
            &active_document.story_id,
            &active_document.document_id,
            &mut issues,
        )?;
        if let Some(coverage) = build_result.coverage.as_mut() {
            qualify_findings(&mut issues, coverage, &mut parsed_response.warnings);
            parsed_response.proposed_actions =
                sanitized_actions_for_current_issues(&parsed_response.proposed_actions, &issues);
        }
        if !unresolved.is_empty() || gap.is_some() {
            let coverage = build_result.coverage.get_or_insert_with(Default::default);
            coverage.unresolved_decisions = unresolved;
            if let Some(reason) = gap {
                coverage.missing.push("manuscript".into());
                coverage.gaps.insert("manuscript".into(), reason.into());
            }
        }
        operations::checkpoint()?;
        return Ok(ContinuityAuditResponse {
            parsed_response,
            prepared_request,
            retrieval_steps,
            issues,
            route_mode,
            route_reason,
            coverage: build_result.coverage,
            phase_trace,
            workspace,
        });
    }

    Err("Continuity audit could not complete after context retrieval.".to_string())
}

/// Verify a citation against one unambiguous occurrence in an approved source section.
/// The model does not decide absolute offsets or move an edit across section boundaries.
pub(super) fn verified_citation(section: &DocumentSection, quote: &str) -> Option<AuditCitation> {
    verified_quote(&section.text, quote, &section.id, section.utf16_start)
}

/// Resolve evidence in the authorized snapshot, converting local offsets to editor positions.
pub(super) fn verified_quote(
    text: &str,
    quote: &str,
    source: &str,
    offset: usize,
) -> Option<AuditCitation> {
    if quote.trim().is_empty() {
        return None;
    }
    let (start, end, _) = find_unique_text_range(text, quote, "Audit evidence").ok()?;
    Some(AuditCitation { section_id: source.to_owned(), start: offset + start, end: offset + end })
}

/// Accept a unique local quote even when the provider omitted the section label.
/// An explicit world source or unknown section must never be mapped into the draft.
fn linked_sources(
    action: &Value,
    target: &DocumentSection,
    earlier: &[DocumentSection],
) -> Vec<AuditCitation> {
    let mut citations = Vec::new();
    for item in action["evidence"].as_array().into_iter().flatten() {
        if finding_evidence::external(item) {
            continue;
        }
        let Some(quote) = item["quote"].as_str().or_else(|| item.as_str()) else { continue };
        let id = item["section_id"].as_str().or_else(|| item["sectionId"].as_str());
        let section = match id {
            None | Some("CURRENT" | "current") => target,
            Some(id) if id == target.id => target,
            Some(id) => {
                let Some(source) = earlier.iter().find(|s| s.id == id) else { continue };
                source
            }
        };
        citations.extend(verified_citation(section, quote));
    }
    if !citations.iter().any(|c| c.section_id == target.id) {
        if let Some(quote) = action["original_text"].as_str() {
            citations.extend(verified_citation(target, quote));
        }
    }
    citations
}

/// Validate a complete provider reply before crediting coverage. The generic parser
/// can recover missing envelope fields, which alone cannot prove a completed review.
fn section_response(root: &Path, raw: &str) -> Result<StructuredResponse, &'static str> {
    let mut interpretation =
        interpret_continuity_audit_response(raw).map_err(|_| "invalid JSON")?;
    if let Err(error) = write_continuity_recovery_trace(root, raw, &interpretation) {
        interpretation.response.warnings.push(error);
    }
    let response = interpretation.response;
    let envelope: Value = serde_json::from_str(raw).map_err(|_| "invalid envelope")?;
    if interpretation.safe_failure
        || envelope["workflow"] != WORKFLOW
        || envelope["status"] != "success"
        || response.status != "success"
        || !response.errors.is_empty()
        || envelope["proposed_actions"].as_array().map(Vec::len)
            != Some(response.proposed_actions.len())
        || response.proposed_actions.iter().any(|a| action_type(a) != "create_continuity_issue")
    {
        return Err("incomplete review or invalid actions");
    }
    if response.proposed_actions.is_empty()
        && summary_claims_continuity_issues(&response.user_visible_text)
    {
        return Err("summary without findings");
    }
    Ok(response)
}

/// Check the actual words at a verified absolute location, including after non-BMP text.
fn citation_contains(section: &DocumentSection, citation: &AuditCitation, fact: &str) -> bool {
    citation.section_id == section.id
        && !fact.is_empty()
        && slice_by_utf16_range(
            &section.text,
            citation.start - section.utf16_start,
            citation.end - section.utf16_start,
        )
        .is_some_and(|text| text.contains(fact))
}

/// Build a tentative batch. A correction replaces this batch, so stale findings
/// from an incomplete pass never leak into the assembled review.
#[allow(clippy::too_many_arguments)]
fn section_findings(
    document: &ProjectDocumentContent,
    workspace: &ProjectWorkspace,
    prepared: &ContinuityPreparedRequest,
    doc: &ProjectDocumentContent,
    target: &DocumentSection,
    earlier: &[DocumentSection],
    ledger: &Ledger<'_>,
    response: &mut StructuredResponse,
    coverage: &AuditCoverage,
) -> Result<Vec<(ContinuityIssue, Vec<AuditCitation>)>, &'static str> {
    let mut found = Vec::new();
    for action in &response.proposed_actions {
        let mut issue =
            continuity_issue_from_action(doc, action, &mut response.warnings, &mut Vec::new())
                .ok_or("invalid finding")?;
        if issue.document_id != doc.document_id {
            return Err("different document");
        }
        let mut citations = linked_sources(action, target, earlier);
        if let Some(edit) = issue.suggested_edit.as_mut() {
            if let Some(anchor) = verified_citation(target, &edit.original_text) {
                edit.range = Some(ContinuityIssueRange { start: anchor.start, end: anchor.end });
                if !citations.iter().any(|c| c.section_id == target.id) {
                    citations.push(anchor);
                }
            } else {
                issue.suggested_edit = None;
            }
        }
        citations.sort_by_key(|c| (c.start, c.end));
        citations.dedup();
        if !citations.iter().any(|c| c.section_id == target.id) {
            // Reworded historical findings are the same warning when they only
            // point into an already reported passage. Distinct local facts survive.
            if !citations.is_empty()
                && citations.iter().all(|old| {
                    coverage.evidence.values().flatten().any(|known| {
                        known.section_id == old.section_id
                            && text_edit_ranges_overlap(known.start, known.end, old.start, old.end)
                    })
                })
            {
                continue;
            }
            return Err("no unique current manuscript quote");
        }
        // An earlier overlap can identify a repeat but never establish a new
        // cross-scene claim unless this pass received the cited source excerpt.
        if citations.iter().any(|c| c.section_id != target.id && !ledger.includes(c)) {
            return Err("earlier quote outside supplied evidence");
        }
        issue.range = citations
            .iter()
            .find(|c| {
                c.section_id == target.id
                    && issue
                        .suggested_edit
                        .as_ref()
                        .and_then(|edit| edit.range.as_ref())
                        .is_none_or(|at| c.start <= at.start && at.end <= c.end)
                    && issue
                        .current_fact
                        .as_ref()
                        .is_none_or(|fact| citation_contains(target, c, fact))
            })
            .or_else(|| citations.iter().find(|c| c.section_id == target.id))
            .map(|a| ContinuityIssueRange { start: a.start, end: a.end });
        // New replies identify the disputed phrase separately from the surrounding
        // sentence. A nearby sentence about the same character is insufficient.
        let claim = if let Some(fact) = action["current_fact"].as_str() {
            let fact = fact.trim();
            if !citations.iter().any(|c| citation_contains(target, c, fact)) {
                // A provider can pad a repeated warning with an unrelated sentence.
                // Suppress it only when the disputed value belongs to a previously
                // reported passage that was also supplied and cited on this pass.
                let repeated = citations.iter().any(|old| {
                    let Some(source) = earlier.iter().find(|s| s.id == old.section_id) else {
                        return false;
                    };
                    citation_contains(source, old, fact)
                        && coverage.evidence.values().flatten().any(|known| {
                            known.start <= old.start
                                && old.end <= known.end
                                && known.section_id == old.section_id
                        })
                });
                if repeated {
                    continue;
                }
                return Err("disputed detail absent from quote");
            }
            // Paraphrasing an explanation doesn't create a second warning for
            // the same source passages, disputed value and linked facts.
            format!("{fact}|{:?}|{:?}", issue.related_entry_ids, issue.related_fact_ids)
        } else {
            issue.message.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
        };
        finding_evidence::bind(&mut issue, action, &citations, document, workspace, prepared);
        // Keep the old temporary key until legacy state lookup. Only the final
        // projection exposes source-qualified IDs to the renderer.
        let mut identity = format!("{}|{claim}|{:?}", doc.document_id, citations);
        if issue.evidence.iter().any(|a| {
            a.source.kind != "manuscript"
                || a.source.document_id != doc.document_id
                || a.source.story_id.as_deref() != Some(&doc.story_id)
        }) {
            identity.push_str(&format!("|{:?}", issue.evidence));
        }
        issue.id = format!("finding_{}", stable_fnv1a64(&identity));
        found.push((issue, citations));
    }
    Ok(found)
}

/// Perform real bounded requests. The last prompt is returned for local inspection, while
/// the response and coverage describe the union of all successfully validated targets.
#[allow(clippy::too_many_arguments)]
async fn audit_sections(
    request: &ContinuityAuditRequest,
    max_passes: usize,
    root: &Path,
    doc: &ProjectDocumentContent,
    workspace: ProjectWorkspace,
    profile: Option<&ModelProfile>,
    mock_responses: &[String],
    catalog: Vec<ContinuityWorldbuildingCatalogItem>,
    candidates: Vec<ContextEntryCandidate>,
    window: usize,
    mut phase_trace: Vec<ContinuityAuditPhaseTrace>,
    sections: Vec<DocumentSection>,
    route_reason: String,
    started: Instant,
) -> Result<ContinuityAuditResponse, String> {
    let class = OutputClass::Analysis;
    let ledger_bytes = (window / 12).min(2048);
    let overlap = (window / 128).min(96);
    let mut coverage = AuditCoverage::default();
    let mut issues = Vec::new();
    let chapters = chapter_catalog(request);
    let mut memory = SceneMemory::default();
    let mut retrieval_steps = Vec::new();
    let mut pass = 0;
    let mut citation_attempted = false;
    let mut warnings = Vec::new();
    let mut last = None;
    push_audit_phase(
        &mut phase_trace,
        "catalog",
        "success",
        "Prepared bounded audit targets.",
        0,
        None,
        started,
    );
    'targets: for (index, target) in sections.iter().enumerate() {
        operations::checkpoint()?;
        if let Some(run) = operations::current() {
            run.publish(
                "progress",
                "continuity_section",
                json!({"section":index+1,"total":sections.len()}),
            );
        }
        let (prior, next) = read_only_overlap(&sections, index, overlap);
        let ledger = memory.relevant(target, ledger_bytes);
        let local = ProjectDocumentContent { content: target.text.clone(), ..doc.clone() };
        let mut accepted = None;
        let mut working = request.context_documents.clone();
        let mut selected_candidates = candidates.clone();
        let mut attempt = 0;
        let mut target_pass = 0;
        loop {
            target_pass += 1;
            operations::checkpoint()?;
            let repair = if attempt == 0 { "" } else { SECTION_REPAIR };
            let instruction = format!(
                "{SECTION_INSTRUCTION}\nCurrent target id: {}. Read-only overlap before: {prior}\nRead-only overlap after: {next}\nEarlier manuscript evidence, read only:\n{}\n{repair}",
                target.id, ledger.render()
            );
            let (plan, selected) = build_context_plan(&local, &selected_candidates, window);
            let prepared = build_prepared_request(
                &local,
                catalog.clone(),
                plan,
                selected,
                &chapters,
                profile,
                Some(&instruction),
            )?;
            let cost = estimate_messages(&prepared.messages)?;
            plan_budget(window, cost, class, None).require_fit()?;
            let result = model_response_for_pass(
                pass,
                mock_responses,
                profile,
                &prepared,
                Some(target.id.clone()),
            )
            .await;
            pass += 1;
            operations::checkpoint()?;
            let prepared = last.insert(prepared);
            let raw = match result {
                Ok(value) => value,
                Err(error)
                    if ["cancelled", "deadline_exceeded", "attempt_limit", "scope_changed"]
                        .iter()
                        .any(|reason| error.contains(reason)) =>
                {
                    return Err(error)
                }
                Err(_) => {
                    // An uncertain transport is never a license to resend the draft.
                    for missing in &sections[index..] {
                        coverage.missing.push(missing.id.clone());
                        coverage
                            .gaps
                            .insert(missing.id.clone(), "The review was interrupted.".into());
                    }
                    warnings.push(format!("No complete reply for {}.", target.id));
                    break 'targets;
                }
            };
            if let Ok(parsed) = interpret_continuity_audit_response(&raw) {
                match resolve_follow_up(
                    request,
                    &workspace,
                    &local,
                    &parsed.response,
                    pass,
                    target_pass < max_passes,
                    &mut working,
                    &mut selected_candidates,
                    &mut retrieval_steps,
                    |next| {
                        let (plan, selected) = build_context_plan(&local, next, window);
                        build_prepared_request(
                            &local,
                            catalog.clone(),
                            plan,
                            selected,
                            &chapters,
                            profile,
                            Some(&instruction),
                        )
                    },
                )? {
                    FollowUp::Continue => continue,
                    FollowUp::Missing(reason) => {
                        coverage.missing.push(target.id.clone());
                        coverage.gaps.insert(target.id.clone(), reason.into());
                        warnings.push(format!("{}: {reason}", target.id));
                        break;
                    }
                    FollowUp::Finished => {}
                }
            }
            let review = section_response(root, &raw).and_then(|mut response| {
                review_record_disputes(prepared, &mut response);
                let found = section_findings(
                    doc,
                    &workspace,
                    prepared,
                    &local,
                    target,
                    &sections[..index],
                    &ledger,
                    &mut response,
                    &coverage,
                )?;
                Ok((response, found))
            });
            match review {
                Ok((mut response, mut found)) => {
                    // Keep the original review if a citation retry goes outside the
                    // target or earlier excerpts actually supplied to this section.
                    if !citation_attempted && attempt == 0 && target_pass < max_passes {
                        if let Some(mut amended) = citation_repair::retry(
                            root,
                            &response,
                            prepared,
                            pass,
                            mock_responses,
                            profile,
                            Some(target.id.clone()),
                        )
                        .await?
                        {
                            pass += 1;
                            citation_attempted = true;
                            review_record_disputes(prepared, &mut amended);
                            if let Ok(updated) = section_findings(
                                doc,
                                &workspace,
                                prepared,
                                &local,
                                target,
                                &sections[..index],
                                &ledger,
                                &mut amended,
                                &coverage,
                            ) {
                                response = amended;
                                found = updated;
                            }
                        }
                    }
                    for (issue, citations) in found {
                        if !coverage.evidence.contains_key(&issue.id) {
                            coverage.evidence.insert(issue.id.clone(), citations);
                            issues.push(issue);
                        }
                    }
                    coverage.completed.push(target.id.clone());
                    accepted = Some(response);
                    push_audit_phase(
                        &mut phase_trace,
                        "validate_findings",
                        "success",
                        "Validated target and source links.",
                        pass,
                        Some(target.id.clone()),
                        started,
                    );
                    break;
                }
                Err(reason) if attempt == 0 && target_pass < max_passes => {
                    attempt += 1;
                    push_audit_phase(
                        &mut phase_trace,
                        "repair_section",
                        "retry",
                        &format!("Rechecking target: {reason}."),
                        pass,
                        Some(target.id.clone()),
                        started,
                    );
                }
                Err(reason) => {
                    coverage.missing.push(target.id.clone());
                    warnings.push(format!(
                        "{} remained incomplete after recheck: {reason}.",
                        target.id
                    ));
                    coverage.gaps.insert(target.id.clone(), reason.into());
                    break;
                }
            }
        }
        memory.remember(target, accepted.as_ref());
        if let Some(response) = accepted {
            warnings.extend(response.warnings);
        }
    }
    let complete = coverage.missing.is_empty() && coverage.completed.len() == sections.len();
    let status = if complete { "success" } else { "partial" };
    let summary = if complete {
        format!("Reviewed {} sections and found {} issue(s).", sections.len(), issues.len())
    } else {
        format!("Incomplete coverage. Missing {}.", coverage.missing.join(", "))
    };
    if !complete {
        warnings.push(summary.clone());
    }
    let overlaps = overlapping_suggested_edit_problems(&issues);
    hide_overlapping_suggested_edits(&mut issues, &overlaps, &mut warnings);
    operations::checkpoint()?;
    coverage.unresolved_decisions = apply_persisted_issue_states(
        root,
        &workspace,
        &doc.story_id,
        &doc.document_id,
        &mut issues,
    )?;
    qualify_findings(&mut issues, &mut coverage, &mut warnings);
    push_audit_phase(
        &mut phase_trace,
        "assemble",
        status,
        &summary,
        coverage.completed.len(),
        None,
        started,
    );
    let parsed_response = StructuredResponse {
        workflow: WORKFLOW.into(),
        status: status.into(),
        user_visible_text: summary,
        proposed_actions: issues.iter().map(continuity_issue_to_action).collect(),
        metadata: json!({"coverage":&coverage}),
        warnings,
        errors: vec![],
    };
    Ok(ContinuityAuditResponse {
        parsed_response,
        prepared_request: last.ok_or("not_run")?,
        retrieval_steps,
        issues,
        route_mode: "decomposed".into(),
        route_reason,
        phase_trace,
        coverage: Some(coverage),
        workspace,
    })
}

/// Implements the push audit phase operation for Continuity audit.
fn push_audit_phase(
    phase_trace: &mut Vec<ContinuityAuditPhaseTrace>,
    phase: &str,
    status: &str,
    summary: &str,
    pass_number: usize,
    bounded_target: Option<String>,
    started_at: Instant,
) {
    let elapsed = started_at.elapsed().as_secs();
    phase_trace.push(ContinuityAuditPhaseTrace {
        phase: phase.to_string(),
        status: status.to_string(),
        summary: summary.to_string(),
        pass_number,
        bounded_target,
        task_elapsed_seconds: elapsed,
        overall_elapsed_seconds: elapsed,
    });
}

/// Implements the parse continuity audit response operation for Continuity audit.
pub fn parse_continuity_audit_response(raw: &str) -> Result<StructuredResponse, String> {
    interpret_continuity_audit_response(raw).map(|interpretation| interpretation.response)
}

/// Implements the interpret continuity audit response operation for Continuity audit.
pub fn interpret_continuity_audit_response(
    raw: &str,
) -> Result<StructuredResponseInterpretResult, String> {
    let mut interpretation = interpret_structured_response(StructuredResponseInterpretRequest {
        workflow: WORKFLOW.to_string(),
        raw_response: raw.to_string(),
    })?;

    if interpretation.response.proposed_actions.is_empty() {
        if let Some(actions) = recover_context_request_actions(raw) {
            interpretation.response.status = "needs_context".to_string();
            interpretation.response.user_visible_text =
                "Requesting source documents for continuity audit.".to_string();
            interpretation.response.proposed_actions = actions;
            interpretation.response.warnings.push(
                "Recovered model context request from a non-standard tool-call response."
                    .to_string(),
            );
            interpretation
                .recovery_notes
                .push("Recovered continuity context request action.".to_string());
            interpretation.recovered = true;
            interpretation.safe_failure = false;
            interpretation.contract = contract_for_workflow(WORKFLOW)?;
        }
    }

    let normalized_actions =
        canonical_continuity_actions(&interpretation.response.proposed_actions);
    if normalized_actions != interpretation.response.proposed_actions {
        interpretation.response.proposed_actions = normalized_actions;
        if !interpretation
            .response
            .warnings
            .iter()
            .any(|warning| warning.contains("canonical continuity audit response schema"))
        {
            interpretation.response.warnings.push(
                "Normalized recovered actions to the canonical continuity audit response schema."
                    .to_string(),
            );
        }
        interpretation
            .recovery_notes
            .push("Normalized continuity audit proposed actions.".to_string());
        interpretation.recovered = true;
    }
    if interpretation
        .response
        .proposed_actions
        .iter()
        .any(|action| action_type(action) == "request_context_documents")
        && !interpretation
            .response
            .proposed_actions
            .iter()
            .any(|action| action_type(action) == "create_continuity_issue")
    {
        interpretation.response.status = "needs_context".to_string();
    }

    Ok(interpretation)
}

/// Implements the read active manuscript document operation for Continuity audit.
fn read_active_manuscript_document(
    root: &Path,
    request: &ContinuityAuditRequest,
) -> Result<ProjectDocumentContent, String> {
    if let Some(loaded_document) = request.loaded_document.as_ref() {
        if loaded_document.story_id == "world-entry" {
            return Err("Open a manuscript document before running a continuity audit.".to_string());
        }
        return loaded_document_content(request, loaded_document);
    }

    match (request.story_id.as_deref(), request.document_id.as_deref()) {
        (Some("world-entry"), _) => {
            Err("Open a manuscript document before running a continuity audit.".to_string())
        }
        (Some(story_id), Some(document_id)) => {
            project_lifecycle::read_document(root, story_id, document_id)
        }
        (None, None) => project_lifecycle::read_active_document(root)?.ok_or_else(|| {
            "Open a manuscript document before running a continuity audit.".to_string()
        }),
        _ => Err("Story id and document id are both required for continuity audit.".to_string()),
    }
}

/// Implements the loaded document content operation for Continuity audit.
fn loaded_document_content(
    request: &ContinuityAuditRequest,
    loaded_document: &AssistantLoadedDocument,
) -> Result<ProjectDocumentContent, String> {
    let request_story_id = request.story_id.as_deref().unwrap_or(&loaded_document.story_id);
    let request_document_id =
        request.document_id.as_deref().unwrap_or(&loaded_document.document_id);

    if loaded_document.story_id != request_story_id
        || loaded_document.document_id != request_document_id
    {
        return Err(
            "Loaded continuity audit document did not match the requested document.".to_string()
        );
    }

    Ok(project_document_content_from_loaded(loaded_document))
}

/// Implements the project document content from loaded operation for Continuity audit.
fn project_document_content_from_loaded(
    loaded_document: &AssistantLoadedDocument,
) -> ProjectDocumentContent {
    ProjectDocumentContent {
        disk_version: None,
        story_id: loaded_document.story_id.clone(),
        document_id: loaded_document.document_id.clone(),
        title: loaded_document.title.clone(),
        content: loaded_document.content.clone(),
        word_count: loaded_document.word_count,
        scene_count: loaded_document.scene_count,
        entity_links: Vec::new(),
        last_saved_at: None,
    }
}

/// Implements the build worldbuilding catalog operation for Continuity audit.
fn build_worldbuilding_catalog(
    entries: &[WorldEntry],
    categories: &[WorldCategory],
    legacy_summary: bool,
) -> Vec<ContinuityWorldbuildingCatalogItem> {
    let category_names = categories
        .iter()
        .map(|category| (category.id.as_str(), category.name.as_str()))
        .collect::<HashMap<_, _>>();
    let mut catalog = entries
        .iter()
        .map(|entry| ContinuityWorldbuildingCatalogItem {
            id: format!("world-entry:{}", entry.id),
            entry_id: entry.id.clone(),
            title: entry.name.clone(),
            category_id: entry.category_id.clone(),
            category_name: category_names
                .get(entry.category_id.as_str())
                .map(|name| (*name).to_string()),
            status: entry.status.clone(),
            aliases: entry.aliases.clone(),
            // An approved open-note summary may contain the first lines of unsent prose.
            // Standalone local diagnostics preserve their existing saved summaries.
            summary: if legacy_summary { entry.summary.clone() } else { String::new() },
            pinned: entry.pinned,
            timeline_hints: Vec::new(),
        })
        .collect::<Vec<_>>();
    catalog.sort_by(|left, right| {
        left.title
            .to_lowercase()
            .cmp(&right.title.to_lowercase())
            .then(left.entry_id.cmp(&right.entry_id))
    });
    catalog
}

/// Implements the build context candidates operation for Continuity audit.
fn build_context_candidates(
    root: &Path,
    request: &ContinuityAuditRequest,
    entries: &[WorldEntry],
    context_documents: &[AssistantContextDocumentRequest],
) -> Result<Vec<ContextEntryCandidate>, String> {
    let mut candidates = hydrate_pinned_candidates_with_documents(
        root,
        request,
        project_pinned_context_entries(entries),
    )?;

    for context_document in context_documents {
        if !crate::services::ai_harness::disclosure::permits(
            &context_document.story_id,
            &context_document.document_id,
        ) {
            return Err("scope_changed".into());
        }
        let candidate = read_context_document_candidate(root, request, context_document)?;
        upsert_context_candidate(&mut candidates, candidate);
    }

    Ok(candidates)
}

/// Implements the hydrate pinned candidates with documents operation for Continuity audit.
fn hydrate_pinned_candidates_with_documents(
    root: &Path,
    request: &ContinuityAuditRequest,
    candidates: Vec<ContextEntryCandidate>,
) -> Result<Vec<ContextEntryCandidate>, String> {
    candidates
        .into_iter()
        .map(|candidate| hydrate_world_entry_candidate(root, request, candidate))
        .collect()
}

/// Implements the hydrate world entry candidate operation for Continuity audit.
fn hydrate_world_entry_candidate(
    root: &Path,
    request: &ContinuityAuditRequest,
    mut candidate: ContextEntryCandidate,
) -> Result<ContextEntryCandidate, String> {
    if let Some(loaded_document) =
        loaded_document_for_reference(request, "world-entry", &candidate.id)
    {
        candidate.title = loaded_document.title.clone();
        candidate.content = prompt_document_text(&loaded_document.content, true);
        if !candidate.reason.contains("open editor version") {
            candidate.reason = format!("{}; using open editor version", candidate.reason);
        }
        return Ok(candidate);
    }

    let document = read_target_world_entry(root, &candidate.id)?;
    candidate.title = document.title;
    candidate.content = prompt_document_text(&document.content, false);
    Ok(candidate)
}

/// Implements the read context document candidate operation for Continuity audit.
fn read_context_document_candidate(
    root: &Path,
    request: &ContinuityAuditRequest,
    context_document: &AssistantContextDocumentRequest,
) -> Result<ContextEntryCandidate, String> {
    let story_id =
        required_text(&context_document.story_id, "Context document story id is required.")?;
    let document_id =
        required_text(&context_document.document_id, "Context document id is required.")?;
    let used_open_document =
        loaded_document_for_reference(request, &story_id, &document_id).is_some();
    let document = read_context_document(root, request, &story_id, &document_id)?;
    let source = context_document
        .source
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("requested");
    let reason = context_document
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| {
            if source == "pinned" {
                "Pinned document"
            } else {
                "Requested by continuity audit model"
            }
        });
    let reason = if used_open_document && !reason.contains("open editor version") {
        format!("{reason}; using open editor version")
    } else {
        reason.to_string()
    };
    let priority = context_document.priority.unwrap_or(if source == "pinned" { 0 } else { 10 });
    let item_type = if story_id == "world-entry" { "world_entry" } else { "document" };
    let id =
        if story_id == "world-entry" { document_id } else { format!("{story_id}:{document_id}") };

    Ok(ContextEntryCandidate {
        item_type: item_type.to_string(),
        id,
        title: document.title,
        content: prompt_document_text(&document.content, used_open_document),
        reason,
        priority,
        source: source.to_string(),
        inclusion: if source == "pinned" { "guaranteed" } else { "selected" }.to_string(),
    })
}

/// Implements the read context document operation for Continuity audit.
fn read_context_document(
    root: &Path,
    request: &ContinuityAuditRequest,
    story_id: &str,
    document_id: &str,
) -> Result<ProjectDocumentContent, String> {
    if let Some(loaded_document) = loaded_document_for_reference(request, story_id, document_id) {
        return Ok(project_document_content_from_loaded(loaded_document));
    }

    if story_id == "world-entry" {
        return read_target_world_entry(root, document_id);
    }

    project_lifecycle::read_document(root, story_id, document_id)
}

/// Implements the read target world entry operation for Continuity audit.
fn read_target_world_entry(root: &Path, entry_id: &str) -> Result<ProjectDocumentContent, String> {
    let details = read_world_entry(ReadWorldEntryRequest {
        project_path: root.to_string_lossy().to_string(),
        entry_id: entry_id.to_string(),
    })?;

    Ok(ProjectDocumentContent {
        disk_version: None,
        story_id: "world-entry".to_string(),
        document_id: details.entry.id,
        title: details.entry.name,
        content: details.notes.clone(),
        word_count: count_words(&details.notes),
        scene_count: count_scenes(&details.notes),
        entity_links: Vec::new(),
        last_saved_at: None,
    })
}

/// Implements the loaded document for reference operation for Continuity audit.
fn loaded_document_for_reference<'a>(
    request: &'a ContinuityAuditRequest,
    story_id: &str,
    document_id: &str,
) -> Option<&'a AssistantLoadedDocument> {
    request.loaded_document.iter().chain(request.loaded_context_documents.iter()).find(
        |loaded_document| {
            loaded_document.story_id == story_id && loaded_document.document_id == document_id
        },
    )
}

/// Implements the upsert context candidate operation for Continuity audit.
fn upsert_context_candidate(
    candidates: &mut Vec<ContextEntryCandidate>,
    candidate: ContextEntryCandidate,
) {
    if let Some(existing) = candidates
        .iter_mut()
        .find(|existing| existing.item_type == candidate.item_type && existing.id == candidate.id)
    {
        *existing = candidate;
        return;
    }

    candidates.push(candidate);
}

/// Implements the build context plan operation for Continuity audit.
fn build_context_plan(
    document: &ProjectDocumentContent,
    candidates: &[ContextEntryCandidate],
    context_limit: usize,
) -> (ContextAssemblyPlan, Vec<ContextEntryCandidate>) {
    pack_candidates(
        &document.document_id,
        WORKFLOW,
        document.content.len(),
        candidates,
        context_limit,
        OutputClass::Analysis,
    )
}

/// Implements the build prepared request operation for Continuity audit.
fn build_prepared_request(
    document: &ProjectDocumentContent,
    worldbuilding_catalog: Vec<ContinuityWorldbuildingCatalogItem>,
    mut context_plan: ContextAssemblyPlan,
    mut context_candidates: Vec<ContextEntryCandidate>,
    chapters: &str,
    model_profile: Option<&ModelProfile>,
    repair_instruction: Option<&str>,
) -> Result<ContinuityPreparedRequest, String> {
    let instruction_pack = instruction_pack_for_workflow(WORKFLOW)?;
    for candidate in &mut context_candidates {
        candidate.reason =
            format!("{}; source_id {}", candidate.reason, finding_evidence::label(candidate));
    }
    let active_document = AssistantActiveDocument {
        story_id: document.story_id.clone(),
        document_id: document.document_id.clone(),
        title: document.title.clone(),
        excerpt: active_manuscript_prompt_text(&document.content),
        word_count: document.word_count,
        scene_count: document.scene_count,
    };
    let mut catalog_block = worldbuilding_catalog
        .iter()
        .map(|entry| {
            let category = entry.category_name.as_deref().unwrap_or(&entry.category_id);
            let aliases = if entry.aliases.is_empty() {
                "none".to_string()
            } else {
                entry.aliases.join(", ")
            };
            format!(
                "- {} | {} | category {} | status {} | aliases {} | pinned {} | summary {}",
                entry.id, entry.title, category, entry.status, aliases, entry.pinned, entry.summary
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    if !chapters.is_empty() {
        catalog_block.push_str("\nAdditional chapters available by qualified ID:");
        catalog_block.push_str(chapters);
    }
    let retrieval = if catalog_block.is_empty() {
        "No sources are available for follow-up. Use loaded evidence only."
    } else {
        "Request missing evidence using request_context_documents and a listed document ID in a separate pass without findings."
    };
    let mut messages = vec![AssistantModelMessage {
        role: "system".into(),
        content: if repair_instruction.is_some_and(|s| s.starts_with(SECTION_INSTRUCTION)) {
            include_str!("../../../prompts/audit/continuity-section.md").into()
        } else {
            instruction_pack.system_prompt
        },
    }];
    fit_rendered(
        &mut context_plan,
        &mut messages,
        &mut context_candidates,
        OutputClass::Analysis,
        ChatCompletionOptions::deterministic_analysis().max_tokens,
        |context_block| {
            // Section boundaries are decided locally. A bounded prompt must not request
            // a whole-manuscript conclusion or authorize edits to read-only neighbors.
            if let Some(target) = repair_instruction.filter(|s| s.starts_with(SECTION_INSTRUCTION))
            {
                return format!(
                    "Manuscript title:\n{}\n\nCurrent audit target:\n{}\n\nRead-only catalog:\n{}\n{retrieval}\n\nLoaded sources:\n{}\n\n{}",
                    active_document.title, active_document.excerpt, catalog_block, context_block, target
                );
            }
            let mut user_content=format!(
            "Active manuscript title:\n{}\n\nActive manuscript text (complete document; audit all of it, including the end):\n{}\n\nApproved catalog:\n{}\n\nLoaded worldbuilding context and chapter evidence:\n{}\n\n{retrieval} After checking loaded facts, return one create_continuity_issue action for every distinct continuity issue across the complete active manuscript. Keep user_visible_text to a one-sentence summary; do not put issue details only in the summary.",
            active_document.title,active_document.excerpt,
            if catalog_block.is_empty(){"None"}else{catalog_block.as_str()},context_block);
            user_content.push_str("\n\nCheck internal contradictions first. Then check each worldbuilding fact. Distinguish a clear contradiction against one entry from a Warning about two conflicting worldbuilding entries. For the latter include both titles and verbatim values in conflicting_records.");
            if let Some(instruction) = repair_instruction {
                user_content.push_str("\n\nCorrection required:\n");
                user_content.push_str(instruction);
            }
            user_content
        },
    );
    // Use only spare capacity after fitting all source documents and the full output
    // reserve. Optional comparisons must never displace evidence or force a split.
    if repair_instruction.is_none() {
        if let Some(budget) = context_plan.budget.as_mut() {
            let spare =
                budget.window.saturating_sub(budget.input + budget.margin + budget.preferred);
            let hints = direct_comparisons(&active_document.excerpt, spare.min(1536));
            if !hints.is_empty() {
                messages.last_mut().unwrap().content.push_str(&hints);
                let mut updated = rendered_budget(
                    budget.window,
                    &messages,
                    OutputClass::Analysis,
                    Some(budget.preferred),
                )?;
                updated
                    .components
                    .extend(budget.components.drain(..).filter(|c| c.omitted.is_some()));
                context_plan.estimated_input_tokens = updated.input;
                *budget = updated;
            }
        }
    }
    Ok(ContinuityPreparedRequest {
        workflow: WORKFLOW.to_string(),
        instruction_template_id: if repair_instruction
            .is_some_and(|s| s.starts_with(SECTION_INSTRUCTION))
        {
            "continuity-section-v1".into()
        } else {
            instruction_pack.template.id
        },
        model_profile_id: model_profile.map(|profile| profile.id.clone()),
        model_profile_name: model_profile.map(|profile| profile.name.clone()),
        model_name: model_profile.map(|profile| profile.model_name.clone()),
        active_document,
        worldbuilding_catalog,
        context_plan,
        context_candidates,
        messages,
    })
}

/// Requests one model pass while preserving transport errors for repair logic.
async fn model_response_for_pass(
    pass_index: usize,
    mock_responses: &[String],
    model_profile: Option<&ModelProfile>,
    prepared_request: &ContinuityPreparedRequest,
    section: Option<String>,
) -> Result<String, String> {
    let granted =
        prepared_request.context_plan.budget.as_ref().ok_or("budget_unknown")?.require_fit()?;
    if !mock_responses.is_empty() {
        return mock_responses.get(pass_index).cloned().ok_or_else(|| "replay_exhausted".into());
    }

    match model_profile {
        Some(profile) => {
            model_client::phase(
                if section.is_some() { "continuity_section" } else { "continuity_audit" },
                section,
                send_chat_completion_with_options(
                    profile,
                    &prepared_request.messages,
                    ChatCompletionOptions {
                        max_tokens: Some(granted),
                        ..ChatCompletionOptions::deterministic_analysis()
                    },
                ),
            )
            .await
        }
        None => Ok(default_local_response(prepared_request)),
    }
}

/// Implements the can request model repair operation for Continuity audit.
fn can_request_model_repair(
    pass_index: usize,
    max_passes: usize,
    mock_responses: &[String],
    model_profile: Option<&ModelProfile>,
) -> bool {
    if pass_index + 1 >= max_passes {
        return false;
    }

    !mock_responses.is_empty() || model_profile.is_some()
}

/// Implements the invalid diff repair instruction operation for Continuity audit.
fn invalid_diff_repair_instruction(problems: &[ContinuityEditValidationProblem]) -> String {
    let problem_lines = problems
        .iter()
        .map(|problem| format!("- Issue `{}`: {}", problem.issue_id, problem.message))
        .collect::<Vec<_>>()
        .join("\n");

    format!(
        "Your previous continuity audit response returned suggested diffs that cannot all be safely applied. Return the complete continuity_audit JSON response again. Keep each continuity issue as its own create_continuity_issue action, but correct or omit unsafe suggested_edit fields. Every suggested_edit.original_text must be one exact contiguous substring copied from the active manuscript, must appear only once, and any range must exactly span that text. Suggested edit ranges must not overlap each other; if two fixes need the same text span, combine them into one suggested edit or leave one as suggested_action only.\n\nProblems:\n{problem_lines}"
    )
}

/// Implements the default local response operation for Continuity audit.
fn default_local_response(request: &ContinuityPreparedRequest) -> String {
    let text = format!(
        "Continuity audit prepared with {} catalog item(s) and {} loaded context item(s).",
        request.worldbuilding_catalog.len(),
        request.context_candidates.len()
    );
    let response = StructuredResponse {
        workflow: WORKFLOW.to_string(),
        status: "not_run".to_string(),
        user_visible_text: format!("No model is configured. The audit did not run. {text}"),
        proposed_actions: Vec::new(),
        metadata: empty_continuity_metadata("Prepared continuity audit locally"),
        warnings: Vec::new(),
        errors: Vec::new(),
    };
    serde_json::to_string(&response).unwrap_or_else(|_| "{}".to_string())
}

/// Implements the continuity issues from response operation for Continuity audit.
fn continuity_issues_from_response(
    active_document: &ProjectDocumentContent,
    response: &mut StructuredResponse,
    workspace: &ProjectWorkspace,
    prepared: &ContinuityPreparedRequest,
) -> ContinuityIssuesBuildResult {
    let mut issues = Vec::new();
    let mut coverage = AuditCoverage::default();
    let mut edit_problems = Vec::new();

    for action in &response.proposed_actions {
        if let Some(mut issue) = continuity_issue_from_action(
            active_document,
            action,
            &mut response.warnings,
            &mut edit_problems,
        ) {
            if issue.document_id != active_document.document_id {
                response.warnings.push("Ignored finding for a different target.".into());
                continue;
            }
            let citations = direct_citations(&active_document.content, action, &issue);
            issue.range = citations
                .iter()
                .find(|c| {
                    issue
                        .suggested_edit
                        .as_ref()
                        .and_then(|edit| edit.range.as_ref())
                        .is_none_or(|at| c.start <= at.start && at.end <= c.end)
                        && issue.current_fact.as_ref().is_none_or(|fact| {
                            slice_by_utf16_range(&active_document.content, c.start, c.end)
                                .is_some_and(|q| q.contains(fact))
                        })
                })
                .or_else(|| citations.first())
                .map(|c| ContinuityIssueRange { start: c.start, end: c.end });
            // Keep identical descriptions in distinct passages independently selectable.
            if action.get("id").is_none() || coverage.evidence.contains_key(&issue.id) {
                issue.id = deterministic_continuity_issue_id(
                    &issue.document_id,
                    issue.range.as_ref(),
                    &issue.message,
                );
            }
            finding_evidence::bind(
                &mut issue,
                action,
                &citations,
                active_document,
                workspace,
                prepared,
            );
            coverage.evidence.entry(issue.id.clone()).or_insert(citations);
            issues.push(issue);
        }
    }

    deduplicate_continuity_issues(&mut issues, &mut response.warnings);
    let overlap_problems = overlapping_suggested_edit_problems(&issues);
    if !overlap_problems.is_empty() {
        edit_problems.extend(overlap_problems.clone());
        hide_overlapping_suggested_edits(&mut issues, &overlap_problems, &mut response.warnings);
    }

    response.proposed_actions =
        sanitized_actions_for_current_issues(&response.proposed_actions, &issues);
    coverage.evidence.retain(|id, _| issues.iter().any(|issue| &issue.id == id));
    if response.status == "success" {
        coverage.completed.push("manuscript".into());
    }
    let coverage = (!issues.is_empty()).then_some(coverage);
    ContinuityIssuesBuildResult { issues, edit_problems, coverage }
}

/// Prefer all quoted passages. Older responses may only provide an exact edit target.
/// A model-supplied number alone cannot establish what text the model meant.
fn direct_citations(text: &str, action: &Value, issue: &ContinuityIssue) -> Vec<AuditCitation> {
    let mut citations = action["evidence"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|item| {
            !finding_evidence::external(item)
                && item["section_id"]
                    .as_str()
                    .is_none_or(|s| matches!(s, "manuscript" | "CURRENT" | "current"))
        })
        .filter_map(|item| item["quote"].as_str().or_else(|| item.as_str()))
        .filter_map(|quote| verified_quote(text, quote, "manuscript", 0))
        .collect::<Vec<_>>();
    if citations.is_empty() && action["evidence"].as_array().is_none_or(Vec::is_empty) {
        if let Some(original) = action["original_text"].as_str() {
            citations.extend(verified_quote(text, original, "manuscript", 0));
        }
        if let Some(edit) = &issue.suggested_edit {
            citations.extend(verified_quote(text, &edit.original_text, "manuscript", 0));
        }
    }
    citations.sort_by_key(|c| (c.start, c.end));
    citations.dedup();
    citations
}

/// Replace temporary provider and legacy keys only after old decisions have been
/// resolved. Two claims with indistinguishable evidence must never inherit one another.
fn qualify_findings(
    issues: &mut [ContinuityIssue],
    coverage: &mut AuditCoverage,
    warnings: &mut Vec<String>,
) {
    let keys = issues.iter().map(decision_key).collect::<Vec<_>>();
    let mut counts = HashMap::new();
    for key in keys.iter().flatten() {
        *counts.entry(key).or_insert(0usize) += 1;
    }
    let mut ranges = std::mem::take(&mut coverage.evidence);
    for (issue, key) in issues.iter_mut().zip(&keys) {
        let citations = ranges.remove(&issue.id).unwrap_or_default();
        if let Some(key) = key {
            if counts[key] == 1 {
                issue.id = format!("finding_{key}");
            } else {
                issue.verification = "unverified".into();
                issue.suggested_edit = None;
                issue.status = "open".into();
                let reason =
                    "Several claims share the same evidence. Review each claim separately.";
                if !warnings.iter().any(|w| w == reason) {
                    warnings.push(reason.into());
                }
            }
        }
        coverage.evidence.insert(issue.id.clone(), citations);
    }
}

/// Implements the deduplicate continuity issues operation for Continuity audit.
fn deduplicate_continuity_issues(issues: &mut Vec<ContinuityIssue>, warnings: &mut Vec<String>) {
    let mut seen = HashMap::<String, String>::new();
    let mut deduped = Vec::new();
    for issue in issues.drain(..) {
        let key = continuity_issue_dedupe_key(&issue);
        if let Some(existing_id) = seen.get(&key) {
            let warning =
                format!("Merged duplicate continuity issue `{}` into `{}`.", issue.id, existing_id);
            if !warnings.contains(&warning) {
                warnings.push(warning);
            }
            continue;
        }
        seen.insert(key, issue.id.clone());
        deduped.push(issue);
    }

    *issues = deduped;
}

/// Implements the continuity issue dedupe key operation for Continuity audit.
fn continuity_issue_dedupe_key(issue: &ContinuityIssue) -> String {
    if issue.current_fact.is_some() {
        if let Some(key) = decision_key(issue) {
            return key;
        }
    }
    let range = issue
        .range
        .as_ref()
        .map(|range| format!("{}..{}", range.start, range.end))
        .unwrap_or_else(|| "unranged".to_string());
    format!("{}|{}|{}", issue.document_id, range, issue.message.trim().to_ascii_lowercase())
}

/// Carries Continuity Issues Build Result data across the Continuity audit backend boundary.
#[derive(Debug, Clone)]
struct ContinuityIssuesBuildResult {
    issues: Vec<ContinuityIssue>,
    edit_problems: Vec<ContinuityEditValidationProblem>,
    coverage: Option<AuditCoverage>,
}

/// Carries Continuity Edit Validation Problem data across the Continuity audit backend
/// boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ContinuityEditValidationProblem {
    issue_id: String,
    message: String,
}

/// Implements the sanitized actions for current issues operation for Continuity audit.
fn sanitized_actions_for_current_issues(
    original_actions: &[Value],
    issues: &[ContinuityIssue],
) -> Vec<Value> {
    let mut actions = original_actions
        .iter()
        .filter(|action| {
            !continuity_issue_action_payload(action)
                .and_then(|payload| continuity_issue_message(&payload))
                .is_some()
        })
        .cloned()
        .collect::<Vec<_>>();
    actions.extend(issues.iter().map(continuity_issue_to_action));
    actions
}

/// Implements the continuity issue to action operation for Continuity audit.
fn continuity_issue_to_action(issue: &ContinuityIssue) -> Value {
    let mut action = serde_json::Map::new();
    action.insert("action_type".to_string(), Value::String("create_continuity_issue".to_string()));
    action.insert("id".to_string(), Value::String(issue.id.clone()));
    action.insert("document_id".to_string(), Value::String(issue.document_id.clone()));
    action.insert("severity".to_string(), Value::String(issue.severity.clone()));
    action.insert("message".to_string(), Value::String(issue.message.clone()));
    action.insert("claim_kind".into(), json!(issue.claim_kind));
    if let Some(range) = issue.range.as_ref() {
        action.insert("range".to_string(), json!(range));
    }
    if !issue.related_entry_ids.is_empty() {
        action.insert("related_entry_ids".to_string(), json!(issue.related_entry_ids));
    }
    if !issue.related_fact_ids.is_empty() {
        action.insert("related_fact_ids".to_string(), json!(issue.related_fact_ids));
    }
    if let Some(suggested_action) = issue.suggested_action.as_ref() {
        action.insert("suggested_action".to_string(), Value::String(suggested_action.clone()));
    }
    if let Some(suggested_edit) = issue.suggested_edit.as_ref() {
        action.insert("suggested_edit".to_string(), json!(suggested_edit));
    }
    action.insert("status".to_string(), Value::String(issue.status.clone()));

    Value::Object(action)
}

/// Implements the overlapping suggested edit problems operation for Continuity audit.
fn overlapping_suggested_edit_problems(
    issues: &[ContinuityIssue],
) -> Vec<ContinuityEditValidationProblem> {
    let mut problems = Vec::new();
    let mut ranges: Vec<(&str, usize, usize)> = Vec::new();

    for issue in issues {
        let Some(range) = issue.suggested_edit.as_ref().and_then(|edit| edit.range.as_ref()) else {
            continue;
        };

        for (other_issue_id, other_start, other_end) in &ranges {
            if text_edit_ranges_overlap(range.start, range.end, *other_start, *other_end) {
                push_unique_edit_problem(
                    &mut problems,
                    &issue.id,
                    format!(
                        "Suggested edit range {}..{} overlaps issue `{}` range {}..{}.",
                        range.start, range.end, other_issue_id, other_start, other_end
                    ),
                );
                push_unique_edit_problem(
                    &mut problems,
                    other_issue_id,
                    format!(
                        "Suggested edit range {}..{} overlaps issue `{}` range {}..{}.",
                        other_start, other_end, issue.id, range.start, range.end
                    ),
                );
            }
        }

        ranges.push((&issue.id, range.start, range.end));
    }

    problems
}

/// Implements the push unique edit problem operation for Continuity audit.
fn push_unique_edit_problem(
    problems: &mut Vec<ContinuityEditValidationProblem>,
    issue_id: &str,
    message: String,
) {
    if problems.iter().any(|problem| problem.issue_id == issue_id && problem.message == message) {
        return;
    }

    problems.push(ContinuityEditValidationProblem { issue_id: issue_id.to_string(), message });
}

/// Implements the hide overlapping suggested edits operation for Continuity audit.
fn hide_overlapping_suggested_edits(
    issues: &mut [ContinuityIssue],
    problems: &[ContinuityEditValidationProblem],
    warnings: &mut Vec<String>,
) {
    for issue in issues {
        let issue_problems =
            problems.iter().filter(|problem| problem.issue_id == issue.id).collect::<Vec<_>>();
        if issue_problems.is_empty() || issue.suggested_edit.is_none() {
            continue;
        }

        issue.suggested_edit = None;
        let message = issue_problems
            .iter()
            .map(|problem| problem.message.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        let warning = format!(
            "Removed conflicting suggested edit for continuity issue `{}`: {}",
            issue.id, message
        );
        if !warnings.contains(&warning) {
            warnings.push(warning);
        }
        issue.suggested_action =
            Some(append_invalid_edit_note(issue.suggested_action.take(), &message));
    }
}

/// Implements the canonical continuity actions operation for Continuity audit.
fn canonical_continuity_actions(actions: &[Value]) -> Vec<Value> {
    actions
        .iter()
        .filter_map(|action| {
            canonical_context_request_action(action)
                .or_else(|| canonical_continuity_issue_action(action))
        })
        .collect()
}

/// Preserve qualified objects until the shared resolver can check their project and scope.
/// In particular, never reduce a rejected source key to a local document slug.
fn canonical_context_request_action(action: &Value) -> Option<Value> {
    if !matches!(
        action_type(action).as_str(),
        "request_context_documents" | "request_context_document" | "request_context"
    ) && action.get("request_context_documents").is_none()
        && action.get("requestContextDocuments").is_none()
    {
        return None;
    }
    let mut items = Vec::new();
    if action.get("source_key").is_some()
        || action["source"].is_object()
        || action.get("project_id").is_some()
    {
        items.push(action.clone());
    } else {
        for name in [
            "document_ids",
            "documentIds",
            "document_paths",
            "documents",
            "document",
            "request_context_documents",
            "requestContextDocuments",
        ] {
            match action.get(name) {
                Some(Value::Array(values)) => items.extend(values.iter().cloned()),
                Some(value) => items.push(value.clone()),
                None => {}
            }
        }
        if items.is_empty()
            && ["document_id", "documentId", "story_id", "document_path", "path"]
                .iter()
                .any(|k| action.get(*k).is_some())
        {
            items.push(action.clone());
        }
    }
    let mut canonical = json!({"action_type":"request_context_documents"});
    if items.iter().all(Value::is_string) {
        canonical["document_ids"] = Value::Array(items);
    } else {
        canonical["documents"] = Value::Array(
            items
                .into_iter()
                .map(|value| if value.is_string() { json!({"document_path":value}) } else { value })
                .collect(),
        );
    }
    if let Some(reason) = string_field(action, &["reason", "rationale", "why"]) {
        canonical["reason"] = json!(reason);
    }
    Some(canonical)
}

/// Implements the canonical continuity issue action operation for Continuity audit.
fn canonical_continuity_issue_action(action: &Value) -> Option<Value> {
    let action = continuity_issue_action_payload(action)?;
    let message = continuity_issue_message(&action)?;

    let mut canonical = serde_json::Map::new();
    canonical
        .insert("action_type".to_string(), Value::String("create_continuity_issue".to_string()));
    insert_string_field(
        &mut canonical,
        "id",
        string_field(&action, &["id", "issue_id", "issueId"]),
    );
    insert_string_field(
        &mut canonical,
        "document_id",
        string_field(&action, &["document_id", "documentId", "target_document_id"]),
    );
    insert_string_field(
        &mut canonical,
        "story_id",
        string_field(&action, &["story_id", "storyId"]),
    );
    if let Some(range) = issue_range(&action) {
        canonical.insert("range".to_string(), json!(range));
    }
    canonical.insert(
        "severity".to_string(),
        Value::String(canonical_issue_severity(
            string_field(&action, &["severity", "level"]).as_deref().unwrap_or("Warning"),
        )),
    );
    canonical.insert("message".to_string(), Value::String(message));
    if let Some(kind) = action.get("claim_kind") {
        canonical.insert("claim_kind".into(), kind.clone());
    }
    if let Some(records) = action.get("conflicting_records").filter(|v| v.is_array()) {
        canonical.insert("conflicting_records".into(), records.clone());
    }
    if let Some(fact) = action.get("current_fact").filter(|v| v.is_string()) {
        canonical.insert("current_fact".into(), fact.clone());
    }
    // A flat original_text can locate a finding even if a free-form edit is unsafe.
    if let Some(original) = action.get("original_text").filter(|v| v.is_string()) {
        canonical.insert("original_text".into(), original.clone());
    }
    if let Some(evidence) = action.get("evidence").filter(|v| v.is_array()) {
        canonical.insert("evidence".into(), evidence.clone());
    }

    let related_entry_ids = related_entry_ids_from_action(&action);
    if !related_entry_ids.is_empty() {
        canonical.insert("related_entry_ids".to_string(), json!(related_entry_ids));
    }
    let related_fact_ids = related_fact_ids_from_action(&action);
    if !related_fact_ids.is_empty() {
        canonical.insert("related_fact_ids".to_string(), json!(related_fact_ids));
    }
    insert_string_field(&mut canonical, "suggested_action", suggested_action_from_action(&action));
    if let Some(suggested_edit) = suggested_issue_edit(&action) {
        if let Ok(value) = serde_json::to_value(suggested_edit) {
            canonical.insert("suggested_edit".to_string(), value);
        }
    }

    Some(Value::Object(canonical))
}

/// Implements the insert string field operation for Continuity audit.
fn insert_string_field(
    object: &mut serde_json::Map<String, Value>,
    field: &str,
    value: Option<String>,
) {
    if let Some(value) = value {
        object.insert(field.to_string(), Value::String(value));
    }
}

/// Implements the continuity issue message operation for Continuity audit.
fn continuity_issue_message(action: &Value) -> Option<String> {
    string_field(
        action,
        &[
            "message",
            "description",
            "summary",
            "issue",
            "finding",
            "problem",
            "contradiction",
            "inconsistency",
            "details",
            "text",
        ],
    )
    .or_else(|| {
        string_field(action, &["issue_type", "issueType"]).map(|issue_type| {
            let source = string_field(action, &["source_text", "sourceText", "target_text"])
                .map(|source| format!(" Source: {source}."))
                .unwrap_or_default();
            let conflict = string_field(action, &["conflicting_fact", "conflictingFact"])
                .map(|conflict| format!(" Conflict: {conflict}."))
                .unwrap_or_default();
            format!("{issue_type}.{source}{conflict}")
        })
    })
}

/// Implements the related entry ids from action operation for Continuity audit.
fn related_entry_ids_from_action(action: &Value) -> Vec<String> {
    string_array_field(
        action,
        &[
            "related_entry_ids",
            "relatedEntryIds",
            "entry_ids",
            "entryIds",
            "related_entries",
            "relatedEntries",
            "entries",
            "sources",
            "source_ids",
            "sourceIds",
        ],
    )
    .or_else(|| string_field(action, &["entry_id", "entryId"]).map(|value| vec![value]))
    .unwrap_or_default()
}

/// Implements the related fact ids from action operation for Continuity audit.
fn related_fact_ids_from_action(action: &Value) -> Vec<String> {
    string_array_field(action, &["related_fact_ids", "relatedFactIds", "fact_ids", "factIds"])
        .or_else(|| {
            string_field(action, &["related_fact_id", "relatedFactId"]).map(|value| vec![value])
        })
        .unwrap_or_default()
}

/// Implements the suggested action from action operation for Continuity audit.
fn suggested_action_from_action(action: &Value) -> Option<String> {
    string_field(
        action,
        &[
            "suggested_action",
            "suggestedAction",
            "edit_suggestion",
            "editSuggestion",
            "fix",
            "fix_suggestion",
            "fixSuggestion",
            "recommendation",
            "recommended_action",
            "recommendedAction",
            "correction",
            "resolution",
            "resolution_suggestion",
            "resolutionSuggestion",
            "suggestion",
        ],
    )
}

/// A clean clause must not hide a separate problem in a mixed summary.
fn summary_claims_continuity_issues(text: &str) -> bool {
    text.to_lowercase()
        .replace(" but ", ".")
        .replace(" however ", ".")
        .replace(" yet ", ".")
        .split(['.', '!', '?', ';', ',', '\n'])
        .any(clause_claims_issues)
}

/// Ignore common qualifiers between a negation and the issue it negates.
fn clause_claims_issues(clause: &str) -> bool {
    let summary = clause
        .split_whitespace()
        .filter(|word| {
            !matches!(
                *word,
                "internal"
                    | "external"
                    | "obvious"
                    | "clear"
                    | "apparent"
                    | "direct"
                    | "major"
                    | "minor"
                    | "significant"
                    | "new"
            )
        })
        .collect::<Vec<_>>()
        .join(" ");
    if summary.trim().is_empty() {
        return false;
    }

    let negated = [
        "no continuity issue",
        "no continuity issues",
        "no contradiction",
        "no contradictions",
        "no inconsistency",
        "no inconsistencies",
        "no conflict",
        "no conflicts",
        "no mismatch",
        "no mismatches",
        "none found",
        "nothing found",
        "did not find",
        "not find",
        "zero issues",
        "0 issues",
    ]
    .iter()
    .any(|pattern| summary.contains(pattern));
    if negated {
        return false;
    }

    [
        "continuity issue",
        "continuity issues",
        "contradiction",
        "contradictions",
        "inconsistency",
        "inconsistencies",
        "conflict",
        "conflicts",
        "mismatch",
        "mismatches",
        "violates",
        "violate",
        "breaks canon",
        "high-severity",
        "warning-level",
    ]
    .iter()
    .any(|pattern| summary.contains(pattern))
}

/// Implements the continuity issue from action operation for Continuity audit.
fn continuity_issue_from_action(
    active_document: &ProjectDocumentContent,
    action: &Value,
    warnings: &mut Vec<String>,
    edit_problems: &mut Vec<ContinuityEditValidationProblem>,
) -> Option<ContinuityIssue> {
    let action = continuity_issue_action_payload(action)?;

    let message = string_field(
        &action,
        &[
            "message",
            "description",
            "summary",
            "issue",
            "finding",
            "problem",
            "contradiction",
            "inconsistency",
            "issue_type",
            "issueType",
            "details",
            "text",
        ],
    )?;
    if string_field(&action, &["story_id", "storyId"])
        .is_some_and(|story| story != active_document.story_id)
    {
        warnings.push("Ignored finding for another story.".into());
        return None;
    }
    let document_id = string_field(&action, &["document_id", "documentId", "target_document_id"])
        .unwrap_or_else(|| active_document.document_id.clone());
    let range = issue_range(&action);
    let id = string_field(&action, &["id"]).unwrap_or_else(|| {
        deterministic_continuity_issue_id(&document_id, range.as_ref(), &message)
    });
    let suggested_action = string_field(
        &action,
        &[
            "suggested_action",
            "suggestedAction",
            "edit_suggestion",
            "editSuggestion",
            "fix",
            "fix_suggestion",
            "fixSuggestion",
            "recommendation",
            "recommended_action",
            "recommendedAction",
            "correction",
            "resolution",
            "resolution_suggestion",
            "resolutionSuggestion",
            "suggestion",
        ],
    );
    let (suggested_edit, suggested_action) = validated_issue_edit(
        active_document,
        &id,
        suggested_issue_edit(&action),
        suggested_action,
        warnings,
        edit_problems,
    );

    Some(ContinuityIssue {
        story_id: Some(active_document.story_id.clone()),
        interpretation: serde_json::to_string(&disclosure::approved_scene())
            .ok()
            .map(|policy| crate::models::story_memory::source_version(&policy)),
        current_fact: action["current_fact"].as_str().map(|s| s.trim().to_string()),
        evidence: Vec::new(),
        dependencies: Vec::new(),
        verification: "unverified".into(),
        claim_kind: String::new(),
        id,
        document_id,
        range,
        severity: canonical_issue_severity(
            string_field(&action, &["severity", "level"]).as_deref().unwrap_or("Warning"),
        ),
        message,
        related_entry_ids: string_array_field(
            &action,
            &[
                "related_entry_ids",
                "relatedEntryIds",
                "entry_ids",
                "entryIds",
                "related_entries",
                "relatedEntries",
                "entries",
                "sources",
                "source_ids",
                "sourceIds",
            ],
        )
        .or_else(|| string_field(&action, &["entry_id", "entryId"]).map(|value| vec![value]))
        .unwrap_or_default(),
        related_fact_ids: string_array_field(
            &action,
            &["related_fact_ids", "relatedFactIds", "fact_ids", "factIds"],
        )
        .or_else(|| {
            string_field(&action, &["related_fact_id", "relatedFactId"]).map(|value| vec![value])
        })
        .unwrap_or_default(),
        suggested_action,
        suggested_edit,
        status: "open".to_string(),
    })
}

/// Implements the deterministic continuity issue id operation for Continuity audit.
fn deterministic_continuity_issue_id(
    document_id: &str,
    range: Option<&ContinuityIssueRange>,
    message: &str,
) -> String {
    let mut source = document_id.to_string();
    if let Some(range) = range {
        source.push_str(&format!("\0{}..{}", range.start, range.end));
    }
    source.push('\0');
    source.push_str(&message.trim().to_ascii_lowercase());
    let stable_document_id = document_id
        .chars()
        .map(|character| if character.is_ascii_alphanumeric() { character } else { '_' })
        .collect::<String>();
    format!("continuity_issue_{}_{}", stable_document_id, stable_fnv1a64(&source))
}

/// Implements the stable fnv1a64 operation for Continuity audit.
fn stable_fnv1a64(source: &str) -> String {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in source.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

/// Implements the validated issue edit operation for Continuity audit.
fn validated_issue_edit(
    active_document: &ProjectDocumentContent,
    issue_id: &str,
    edit: Option<ContinuityIssueSuggestedEdit>,
    suggested_action: Option<String>,
    warnings: &mut Vec<String>,
    edit_problems: &mut Vec<ContinuityEditValidationProblem>,
) -> (Option<ContinuityIssueSuggestedEdit>, Option<String>) {
    let Some(edit) = edit else {
        return (None, suggested_action);
    };

    let range = edit.range.as_ref().map(|range| (range.start, range.end));
    match resolve_text_edit_for_content(
        &active_document.content,
        Some(&edit.original_text),
        Some(&edit.replacement_text),
        range,
        "Continuity suggested edit",
    ) {
        Ok(resolved) => {
            let review_mode = edit.review_mode.clone().or_else(|| Some("replace".to_string()));
            (
                Some(ContinuityIssueSuggestedEdit {
                    original_text: resolved.original_text,
                    replacement_text: resolved.replacement_text,
                    range: Some(ContinuityIssueRange {
                        start: resolved.range_start,
                        end: resolved.range_end,
                    }),
                    review_mode,
                }),
                suggested_action,
            )
        }
        Err(error) => {
            let warning = format!(
                "Removed invalid suggested edit for continuity issue `{issue_id}`: {error}"
            );
            if !warnings.contains(&warning) {
                warnings.push(warning);
            }
            edit_problems.push(ContinuityEditValidationProblem {
                issue_id: issue_id.to_string(),
                message: error.clone(),
            });
            (None, Some(append_invalid_edit_note(suggested_action, &error)))
        }
    }
}

/// Implements the append invalid edit note operation for Continuity audit.
fn append_invalid_edit_note(suggested_action: Option<String>, error: &str) -> String {
    let note = format!(
        "Suggested diff was hidden because it could not be safely matched to the current manuscript: {error}"
    );
    match suggested_action {
        Some(action) if !action.trim().is_empty() => format!("{} {}", action.trim(), note),
        _ => note,
    }
}

/// Implements the continuity issue action payload operation for Continuity audit.
fn continuity_issue_action_payload(action: &Value) -> Option<Value> {
    let kind = action_type(action);
    if is_continuity_issue_action(&kind) {
        if let Some(arguments) = action_arguments(action) {
            return Some(arguments);
        }
        return Some(action.clone());
    }

    for key in [
        "create_continuity_issue",
        "createContinuityIssue",
        "continuity_issue",
        "continuityIssue",
        "issue",
        "finding",
        "problem",
        "contradiction",
        "inconsistency",
    ] {
        if let Some(value) = action.get(key).filter(|value| value.is_object()) {
            if has_issue_like_fields(action) {
                return Some(merge_issue_payload(action, value));
            }
            return Some(value.clone());
        }
    }

    if has_issue_like_fields(action) {
        return Some(action.clone());
    }

    None
}

/// Implements the action arguments operation for Continuity audit.
fn action_arguments(action: &Value) -> Option<Value> {
    if let Some(value) =
        action.get("arguments").or_else(|| action.get("args")).and_then(argument_object)
    {
        return Some(value);
    }

    let function = action
        .get("function")
        .and_then(Value::as_object)
        .or_else(|| action.get("function_call").and_then(Value::as_object))?;
    let name =
        function.get("name").and_then(Value::as_str).map(normalize_action_name).unwrap_or_default();
    if !is_continuity_issue_action(&name) {
        return None;
    }

    function.get("arguments").or_else(|| function.get("args")).and_then(argument_object)
}

/// Implements the argument object operation for Continuity audit.
fn argument_object(value: &Value) -> Option<Value> {
    if value.is_object() {
        return Some(value.clone());
    }

    value
        .as_str()
        .and_then(|text| serde_json::from_str::<Value>(text).ok())
        .filter(Value::is_object)
}

/// Implements the merge issue payload operation for Continuity audit.
fn merge_issue_payload(outer: &Value, nested: &Value) -> Value {
    let Some(outer_object) = outer.as_object() else {
        return nested.clone();
    };
    let Some(nested_object) = nested.as_object() else {
        return outer.clone();
    };

    let mut merged = outer_object.clone();
    for (key, value) in nested_object {
        merged.entry(key.clone()).or_insert_with(|| value.clone());
    }
    Value::Object(merged)
}

/// Implements the is continuity issue action operation for Continuity audit.
fn is_continuity_issue_action(kind: &str) -> bool {
    matches!(
        kind,
        "create_continuity_issue"
            | "continuity_issue"
            | "issue"
            | "finding"
            | "problem"
            | "contradiction"
            | "inconsistency"
    )
}

/// Implements the has issue like fields operation for Continuity audit.
fn has_issue_like_fields(action: &Value) -> bool {
    if action_type(action) == "request_context_documents" {
        return false;
    }

    string_field(
        action,
        &[
            "message",
            "description",
            "summary",
            "issue",
            "finding",
            "problem",
            "contradiction",
            "inconsistency",
            "issue_type",
            "issueType",
            "details",
            "text",
        ],
    )
    .is_some()
}

/// Implements the suggested issue edit operation for Continuity audit.
fn suggested_issue_edit(action: &Value) -> Option<ContinuityIssueSuggestedEdit> {
    let edit = action
        .get("suggested_edit")
        .or_else(|| action.get("suggestedEdit"))
        .or_else(|| action.get("diff_edit"))
        .or_else(|| action.get("diffEdit"))
        .or_else(|| action.get("edit"));
    let source = edit.unwrap_or(action);
    let original_text = string_field(
        source,
        &[
            "original_text",
            "originalText",
            "target_text",
            "targetText",
            "before",
            "delete_text",
            "deleteText",
        ],
    )?;
    let replacement_text = string_field_allow_empty(
        source,
        &[
            "replacement_text",
            "replacementText",
            "revised_text",
            "revisedText",
            "after",
            "insert_text",
            "insertText",
        ],
    )?;

    Some(ContinuityIssueSuggestedEdit {
        original_text,
        replacement_text,
        range: issue_range(source).or_else(|| issue_range(action)),
        review_mode: string_field(source, &["review_mode", "reviewMode"]),
    })
}

/// Implements the canonical issue severity operation for Continuity audit.
fn canonical_issue_severity(severity: &str) -> String {
    match severity.trim().to_ascii_lowercase().as_str() {
        "high" => "High".to_string(),
        "info" => "Info".to_string(),
        _ => "Warning".to_string(),
    }
}

/// Implements the recover context request actions operation for Continuity audit.
fn recover_context_request_actions(raw: &str) -> Option<Vec<Value>> {
    if !raw.contains("request_context_document") && !raw.contains("tool_call") {
        return None;
    }

    let document_ids = recover_context_document_ids(raw);
    if document_ids.is_empty() {
        return None;
    }

    Some(vec![json!({
        "action_type": "request_context_documents",
        "document_ids": document_ids,
        "reason": "Recovered model context request."
    })])
}

/// Implements the recover context document ids operation for Continuity audit.
fn recover_context_document_ids(raw: &str) -> Vec<String> {
    let mut ids = Vec::new();

    if let Some(value) = recover_json_like_value(raw) {
        collect_context_document_ids_from_value(&value, &mut ids);
    }

    for marker in ["world-entry:", "world_entry:", "world-entry/", "world_entry/", "manuscript/"] {
        collect_marked_document_ids(raw, marker, &mut ids);
    }

    dedupe_document_ids(ids)
}

/// Implements the recover json like value operation for Continuity audit.
fn recover_json_like_value(raw: &str) -> Option<Value> {
    let trimmed = strip_markdown_fence(raw);
    serde_json::from_str(&trimmed)
        .ok()
        .or_else(|| extract_json_object(&trimmed).and_then(|json| serde_json::from_str(&json).ok()))
}

/// Implements the collect context document ids from value operation for Continuity audit.
fn collect_context_document_ids_from_value(value: &Value, ids: &mut Vec<String>) {
    if let Some(values) = value
        .get("request_context_documents")
        .or_else(|| value.get("requestContextDocuments"))
        .or_else(|| value.get("document_ids"))
        .or_else(|| value.get("documentIds"))
        .and_then(Value::as_array)
    {
        ids.extend(values.iter().filter_map(Value::as_str).map(ToString::to_string));
    }

    if let Some(actions) = value.get("proposed_actions").and_then(Value::as_array) {
        for action in actions {
            collect_context_document_ids_from_value(action, ids);
        }
    }

    if let Some(documents) = value.get("documents").and_then(Value::as_array) {
        for document in documents {
            if let Some(path) = string_field(document, &["document_path", "documentPath", "path"]) {
                ids.push(path);
            } else if let Some(story_id) = string_field(document, &["story_id", "storyId"]) {
                if let Some(document_id) =
                    string_field(document, &["document_id", "documentId", "entry_id", "entryId"])
                {
                    ids.push(format!("{story_id}:{document_id}"));
                }
            }
        }
    }
}

/// Implements the collect marked document ids operation for Continuity audit.
fn collect_marked_document_ids(raw: &str, marker: &str, ids: &mut Vec<String>) {
    let mut search_start = 0;
    while let Some(relative_start) = raw[search_start..].find(marker) {
        let absolute_start = search_start + relative_start;
        let mut end = absolute_start + marker.len();
        for (offset, character) in raw[end..].char_indices() {
            if is_document_id_character(character) {
                end = absolute_start + marker.len() + offset + character.len_utf8();
            } else {
                break;
            }
        }

        if end > absolute_start + marker.len() {
            ids.push(raw[absolute_start..end].to_string());
        }
        search_start = end.max(absolute_start + marker.len());
    }
}

/// Implements the is document id character operation for Continuity audit.
fn is_document_id_character(character: char) -> bool {
    character.is_ascii_alphanumeric() || matches!(character, '_' | '-' | '/' | ':')
}

/// Implements the dedupe document ids operation for Continuity audit.
fn dedupe_document_ids(ids: Vec<String>) -> Vec<String> {
    let mut deduped = Vec::new();
    for id in ids {
        let id = id.trim().trim_matches('"').trim_matches('\'').to_string();
        if id.is_empty() || deduped.contains(&id) {
            continue;
        }
        deduped.push(id);
    }
    deduped
}

/// Implements the issue range operation for Continuity audit.
fn issue_range(action: &Value) -> Option<ContinuityIssueRange> {
    for field in ["range", "target_range", "targetRange", "source_range", "sourceRange"] {
        if let Some(range) = action.get(field) {
            let start = usize_field(range, &["start", "from", "range_start", "rangeStart"])?;
            let end = usize_field(range, &["end", "to", "range_end", "rangeEnd"])?;
            if start <= end {
                return Some(ContinuityIssueRange { start, end });
            }
            return None;
        }
    }

    let start = usize_field(action, &["range_start", "rangeStart", "start", "from"])?;
    let end = usize_field(action, &["range_end", "rangeEnd", "end", "to"])?;
    (start <= end).then_some(ContinuityIssueRange { start, end })
}

/// Implements the action type operation for Continuity audit.
fn action_type(action: &Value) -> String {
    for field in ["action_type", "actionType", "type", "action", "name", "tool"] {
        if let Some(value) = action.get(field).and_then(Value::as_str) {
            return normalize_action_name(value);
        }
    }

    if let Some(value) = action.get("function").and_then(Value::as_str) {
        return normalize_action_name(value);
    }

    action
        .get("function")
        .and_then(Value::as_object)
        .and_then(|function| function.get("name").and_then(Value::as_str))
        .map(normalize_action_name)
        .unwrap_or_default()
}

/// Implements the normalize action name operation for Continuity audit.
fn normalize_action_name(value: &str) -> String {
    value.trim().to_lowercase().replace('-', "_").replace(' ', "_")
}

/// Implements the string field operation for Continuity audit.
fn string_field(value: &Value, fields: &[&str]) -> Option<String> {
    fields.iter().find_map(|field| {
        value
            .get(field)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToString::to_string)
    })
}

/// Implements the string field allow empty operation for Continuity audit.
fn string_field_allow_empty(value: &Value, fields: &[&str]) -> Option<String> {
    fields
        .iter()
        .find_map(|field| value.get(field).and_then(Value::as_str).map(ToString::to_string))
}

/// Implements the string array field operation for Continuity audit.
fn string_array_field(value: &Value, fields: &[&str]) -> Option<Vec<String>> {
    fields
        .iter()
        .find_map(|field| {
            value.get(field).and_then(Value::as_array).map(|values| {
                values
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
            })
        })
        .filter(|values| !values.is_empty())
}

/// Implements the usize field operation for Continuity audit.
fn usize_field(value: &Value, fields: &[&str]) -> Option<usize> {
    fields
        .iter()
        .find_map(|field| value.get(field).and_then(Value::as_u64))
        .and_then(|value| usize::try_from(value).ok())
}

/// Implements the prompt document text operation for Continuity audit.
fn prompt_document_text(content: &str, using_open_editor_version: bool) -> String {
    if content.trim().is_empty() {
        if using_open_editor_version {
            OPEN_EDITOR_BLANK_CONTEXT.to_string()
        } else {
            DOCUMENT_BLANK_CONTEXT.to_string()
        }
    } else {
        content.to_string()
    }
}

/// Implements the active manuscript prompt text operation for Continuity audit.
fn active_manuscript_prompt_text(content: &str) -> String {
    if content.trim().is_empty() {
        OPEN_EDITOR_BLANK_CONTEXT.to_string()
    } else {
        content.to_string()
    }
}

/// Implements the count words operation for Continuity audit.
fn count_words(content: &str) -> usize {
    content
        .split_whitespace()
        .filter(|word| word.chars().any(|character| character.is_alphanumeric()))
        .count()
}

/// Implements the count scenes operation for Continuity audit.
fn count_scenes(content: &str) -> usize {
    crate::services::document_store::word_and_scene_counts::scene_count(content)
}

/// Implements the write continuity recovery trace operation for Continuity audit.
fn write_continuity_recovery_trace(
    root: &Path,
    raw_response: &str,
    interpretation: &StructuredResponseInterpretResult,
) -> Result<(), String> {
    if !interpretation.recovered && !interpretation.safe_failure {
        return Ok(());
    }

    let trace = recovery_trace(raw_response, interpretation);
    write_trace(root, &trace, raw_response)
}

/// Implements the required text operation for Continuity audit.
fn required_text(value: &str, message: &str) -> Result<String, String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        Err(message.to_string())
    } else {
        Ok(trimmed.to_string())
    }
}

/// Implements the strip markdown fence operation for Continuity audit.
fn strip_markdown_fence(raw: &str) -> String {
    let trimmed = raw.trim();
    if !trimmed.starts_with("```") {
        return trimmed.to_string();
    }

    let mut lines = trimmed.lines();
    lines.next();
    let mut body = lines.collect::<Vec<_>>().join("\n");
    if let Some(stripped) = body.strip_suffix("```") {
        body = stripped.trim_end().to_string();
    }
    body
}

/// Implements the extract json object operation for Continuity audit.
fn extract_json_object(raw: &str) -> Option<String> {
    let start = raw.find('{')?;
    let end = raw.rfind('}')?;
    (end >= start).then(|| raw[start..=end].to_string())
}
