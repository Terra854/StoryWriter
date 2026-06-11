// Implements continuity-review behavior for Continuity audit. Findings and suggested edits
// stay reviewable instead of mutating manuscript files directly.
use std::collections::HashMap;
use std::path::Path;
use std::time::Instant;

use serde_json::{json, Value};
use uuid::Uuid;

use crate::models::ai_harness_assistant_chat::{
    AssistantActiveDocument, AssistantContextDocumentRequest, AssistantLoadedDocument,
    AssistantModelMessage,
};
use crate::models::ai_harness_structured_responses::{
    StructuredResponseInterpretRequest, StructuredResponseInterpretResult,
};
use crate::models::context::{ContextAssemblyPlan, ContextItem};
use crate::models::context_pin_context_entries::ContextEntryCandidate;
use crate::models::continuity_audit::{
    empty_continuity_metadata, ContinuityAuditPhaseTrace, ContinuityAuditRequest,
    ContinuityAuditResponse, ContinuityPreparedRequest, ContinuityWorldbuildingCatalogItem,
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
    apply_requested_context_documents, build_document_catalog, context_documents_requested_by_model,
};
use crate::services::ai_harness::context_assembly::DEFAULT_CONTEXT_LIMIT;
use crate::services::ai_harness::document_sections::detect_document_sections;
use crate::services::ai_harness::instruction_packs::instruction_pack_for_workflow;
use crate::services::ai_harness::large_task_routing::{
    select_large_task_route, LargeTaskRouteInput, LargeTaskWorkflow,
};
use crate::services::ai_harness::model_connection_profiles::{
    active_model_profile, send_chat_completion_with_options, ChatCompletionOptions,
};
use crate::services::ai_harness::response_recovery::{
    interpret_structured_response, recovery_trace,
};
use crate::services::ai_harness::structured_responses::contract_for_workflow;
use crate::services::ai_harness::text_edit::{
    resolve_text_edit_for_content, text_edit_ranges_overlap,
};
use crate::services::ai_harness::trace_writer::write_trace;
use crate::services::context::pin_context_entries_projection::project_pinned_context_entries;
use crate::services::continuity::continuity_issue_state::apply_persisted_issue_states;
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

/// Runs the continuity audit workflow against manuscript and world context.
pub async fn run_continuity_audit(
    request: ContinuityAuditRequest,
) -> Result<ContinuityAuditResponse, String> {
    let started_at = Instant::now();
    let root = Path::new(&request.project_path);
    let active_document = read_active_manuscript_document(root, &request)?;
    let model_profile = active_model_profile()?;
    let context_limit = model_profile
        .as_ref()
        .map(|profile| profile.context_limit)
        .unwrap_or(DEFAULT_CONTEXT_LIMIT);
    let section_count = detect_document_sections(&active_document.content).len();
    let route_selection = select_large_task_route(LargeTaskRouteInput {
        workflow: LargeTaskWorkflow::ContinuityAudit,
        model_profile: model_profile.as_ref(),
        document_chars: active_document.content.chars().count(),
        context_tokens: 0,
        request_kind: if section_count > 1 { Some("multi_section") } else { None },
    });
    let route_mode = route_selection.route_mode.clone();
    let route_reason = route_selection.reason.clone();
    let decomposed_route = route_mode == "decomposed";
    let bounded_target = decomposed_route.then(|| {
        format!("{} manuscript section{}", section_count, if section_count == 1 { "" } else { "s" })
    });
    let mut phase_trace = Vec::new();
    if decomposed_route {
        push_audit_phase(
            &mut phase_trace,
            "route",
            "success",
            &route_reason,
            0,
            bounded_target.clone(),
            started_at,
        );
    }
    let max_passes = request
        .max_passes
        .unwrap_or(DEFAULT_MAX_AUDIT_MODEL_PASSES)
        .clamp(1, DEFAULT_MAX_AUDIT_MODEL_PASSES);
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

    for pass_index in 0..max_passes {
        let workspace = project_lifecycle::read_workspace(root)?;
        let entries = read_world_entries(root)?;
        let categories = read_world_categories(root)?;
        let worldbuilding_catalog = build_worldbuilding_catalog(&workspace, &entries, &categories);
        let context_candidates =
            build_context_candidates(root, &request, &entries, &working_context_documents)?;
        let (context_plan, context_candidates) =
            build_context_plan(&active_document, &context_candidates, context_limit);
        let prepared_request = build_prepared_request(
            &active_document,
            worldbuilding_catalog,
            context_plan,
            context_candidates,
            context_limit,
            model_profile.as_ref(),
            repair_instruction.as_deref(),
        )?;
        if decomposed_route && pass_index == 0 {
            push_audit_phase(
                &mut phase_trace,
                "catalog",
                "success",
                &format!(
                    "Prepared {} worldbuilding catalog item(s) and {} loaded context item(s).",
                    prepared_request.worldbuilding_catalog.len(),
                    prepared_request.context_candidates.len()
                ),
                pass_index + 1,
                bounded_target.clone(),
                started_at,
            );
        }
        let raw_response = model_response_for_pass(
            pass_index,
            &mock_responses,
            model_profile.as_ref(),
            &prepared_request,
        )
        .await?;
        let interpretation = interpret_continuity_audit_response(&raw_response)?;
        write_continuity_recovery_trace(root, &raw_response, &interpretation);
        let mut parsed_response = interpretation.response;
        let requested_documents =
            context_documents_requested_by_model(&parsed_response.proposed_actions);
        let document_catalog = build_document_catalog(&workspace);
        let (retrieval_step, added_count) = apply_requested_context_documents(
            pass_index + 1,
            requested_documents,
            &document_catalog,
            &mut working_context_documents,
            &active_document.story_id,
            &active_document.document_id,
        );
        let should_continue = added_count > 0 && pass_index + 1 < max_passes;
        if let Some(mut retrieval_step) = retrieval_step {
            retrieval_step.continued = should_continue;
            if decomposed_route {
                push_audit_phase(
                    &mut phase_trace,
                    "source_request",
                    "success",
                    &format!(
                        "Loaded {} requested source document(s).",
                        retrieval_step.requested_documents.len()
                    ),
                    pass_index + 1,
                    bounded_target.clone(),
                    started_at,
                );
            }
            retrieval_steps.push(retrieval_step);
        }

        if should_continue {
            continue;
        }

        if added_count > 0 {
            parsed_response.warnings.push(format!(
                "Continuity audit requested more context after {max_passes} model passes."
            ));
        }

        let build_result = continuity_issues_from_response(&active_document, &mut parsed_response);
        let mut issues = build_result.issues;
        if issues.is_empty()
            && repair_instruction.is_none()
            && summary_claims_continuity_issues(&parsed_response.user_visible_text)
            && can_request_model_repair(
                pass_index,
                max_passes,
                &mock_responses,
                model_profile.as_ref(),
            )
        {
            repair_instruction =
                Some(summary_only_repair_instruction(&parsed_response.user_visible_text));
            repair_attempted_warning = Some(
                "Requested structured continuity findings after a summary-only response."
                    .to_string(),
            );
            continue;
        }

        if !build_result.edit_problems.is_empty()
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
            parsed_response.warnings.push(
                "Recovered fallback continuity finding from an unstructured audit summary."
                    .to_string(),
            );
            issues = fallback_issues_from_unstructured_summary(
                &active_document,
                &parsed_response.user_visible_text,
            );
        }
        apply_persisted_issue_states(root, &mut issues)?;
        if decomposed_route {
            push_audit_phase(
                &mut phase_trace,
                "validate_findings",
                "success",
                &format!("Validated {} continuity finding(s).", issues.len()),
                pass_index + 1,
                bounded_target.clone(),
                started_at,
            );
            push_audit_phase(
                &mut phase_trace,
                "assemble",
                "success",
                "Assembled audit result for review.",
                pass_index + 1,
                bounded_target.clone(),
                started_at,
            );
        }

        return Ok(ContinuityAuditResponse {
            parsed_response,
            prepared_request,
            retrieval_steps,
            issues,
            route_mode,
            route_reason,
            phase_trace,
            workspace,
        });
    }

    Err("Continuity audit could not complete after context retrieval.".to_string())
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
    workspace: &ProjectWorkspace,
    entries: &[WorldEntry],
    categories: &[WorldCategory],
) -> Vec<ContinuityWorldbuildingCatalogItem> {
    let category_names = categories
        .iter()
        .map(|category| (category.id.as_str(), category.name.as_str()))
        .collect::<HashMap<_, _>>();
    let workspace_entries = workspace
        .world_entries
        .iter()
        .map(|entry| (entry.id.as_str(), entry))
        .collect::<HashMap<_, _>>();
    let mut catalog = entries
        .iter()
        .map(|entry| {
            let workspace_entry = workspace_entries.get(entry.id.as_str());
            ContinuityWorldbuildingCatalogItem {
                id: format!("world-entry:{}", entry.id),
                entry_id: entry.id.clone(),
                title: entry.name.clone(),
                category_id: entry.category_id.clone(),
                category_name: category_names
                    .get(entry.category_id.as_str())
                    .map(|name| (*name).to_string()),
                status: entry.status.clone(),
                aliases: entry.aliases.clone(),
                summary: workspace_entry
                    .map(|entry| entry.summary.clone())
                    .unwrap_or_else(|| entry.summary.clone()),
                pinned: entry.pinned,
                timeline_hints: Vec::new(),
            }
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
    let mut included = Vec::new();
    let mut prompt_candidates = Vec::new();
    let mut used_tokens = estimate_tokens(&document.content);

    for candidate in candidates {
        used_tokens += estimate_tokens(&candidate.content);
        included.push(context_item_from_candidate(candidate));
        prompt_candidates.push(candidate.clone());
    }

    (
        ContextAssemblyPlan {
            id: format!("context_plan_{}_{}", document.document_id, WORKFLOW),
            workflow: WORKFLOW.to_string(),
            included,
            excluded: Vec::new(),
            truncated: Vec::new(),
            estimated_input_tokens: used_tokens,
            limit: context_limit,
        },
        prompt_candidates,
    )
}

/// Implements the context item from candidate operation for Continuity audit.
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

/// Implements the build prepared request operation for Continuity audit.
fn build_prepared_request(
    document: &ProjectDocumentContent,
    worldbuilding_catalog: Vec<ContinuityWorldbuildingCatalogItem>,
    mut context_plan: ContextAssemblyPlan,
    context_candidates: Vec<ContextEntryCandidate>,
    _context_limit: usize,
    model_profile: Option<&ModelProfile>,
    repair_instruction: Option<&str>,
) -> Result<ContinuityPreparedRequest, String> {
    let instruction_pack = instruction_pack_for_workflow(WORKFLOW)?;
    let active_document = AssistantActiveDocument {
        story_id: document.story_id.clone(),
        document_id: document.document_id.clone(),
        title: document.title.clone(),
        excerpt: active_manuscript_prompt_text(&document.content),
        word_count: document.word_count,
        scene_count: document.scene_count,
    };
    let catalog_block = worldbuilding_catalog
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
    let context_block = context_candidates
        .iter()
        .map(|candidate| {
            format!(
                "- [{} / {}] {}: {} ({})",
                candidate.source,
                candidate.inclusion,
                candidate.title,
                candidate.content,
                candidate.reason
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let mut user_content = format!(
        "Active manuscript title:\n{}\n\nActive manuscript text (complete document; audit all of it, including the end):\n{}\n\nWorldbuilding catalog (request full entries/facts before auditing against them):\n{}\n\nLoaded worldbuilding context:\n{}\n\nReturn request_context_documents first if the catalog suggests relevant worldbuilding entries are needed. After checking loaded facts, return one create_continuity_issue action for every distinct continuity issue across the complete active manuscript. Keep user_visible_text to a one-sentence summary; do not put issue details only in the summary.",
        active_document.title,
        active_document.excerpt,
        if catalog_block.is_empty() { "None".to_string() } else { catalog_block },
        if context_block.is_empty() { "None".to_string() } else { context_block }
    );
    if let Some(instruction) = repair_instruction {
        user_content.push_str("\n\nCorrection required:\n");
        user_content.push_str(instruction);
    }
    let messages = vec![
        AssistantModelMessage {
            role: "system".to_string(),
            content: instruction_pack.system_prompt,
        },
        AssistantModelMessage { role: "user".to_string(), content: user_content },
    ];
    context_plan.estimated_input_tokens =
        messages.iter().map(|message| estimate_tokens(&message.content)).sum();

    Ok(ContinuityPreparedRequest {
        workflow: WORKFLOW.to_string(),
        instruction_template_id: instruction_pack.template.id,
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
) -> Result<String, String> {
    if let Some(model_response) = mock_responses.get(pass_index) {
        return Ok(model_response.clone());
    }

    match model_profile {
        Some(profile) => {
            send_chat_completion_with_options(
                profile,
                &prepared_request.messages,
                ChatCompletionOptions::deterministic_analysis(),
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

    if !mock_responses.is_empty() {
        return mock_responses.get(pass_index + 1).is_some();
    }

    model_profile.is_some()
}

/// Implements the summary only repair instruction operation for Continuity audit.
fn summary_only_repair_instruction(summary: &str) -> String {
    format!(
        "Your previous audit response claimed continuity problems but returned zero create_continuity_issue actions. Convert the problems described below into separate structured create_continuity_issue actions. Include severity, message, related ids where known, and suggested_action or suggested_edit for each issue. Do not return another prose-only summary.\n\nPrevious summary:\n{summary}"
    )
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
        status: "success".to_string(),
        user_visible_text: text,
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
) -> ContinuityIssuesBuildResult {
    let actions = response.proposed_actions.clone();
    let mut issues = Vec::new();
    let mut sanitized_actions = Vec::new();
    let mut edit_problems = Vec::new();

    for action in actions {
        if let Some(issue) = continuity_issue_from_action(
            active_document,
            &action,
            &mut response.warnings,
            &mut edit_problems,
        ) {
            sanitized_actions.push(continuity_issue_to_action(&issue));
            issues.push(issue);
        } else {
            sanitized_actions.push(action);
        }
    }

    deduplicate_continuity_issues(&mut issues, &mut response.warnings);
    sanitized_actions = sanitized_actions_for_current_issues(&response.proposed_actions, &issues);
    let overlap_problems = overlapping_suggested_edit_problems(&issues);
    if !overlap_problems.is_empty() {
        edit_problems.extend(overlap_problems.clone());
        hide_overlapping_suggested_edits(&mut issues, &overlap_problems, &mut response.warnings);
        sanitized_actions =
            sanitized_actions_for_current_issues(&response.proposed_actions, &issues);
    }

    response.proposed_actions = sanitized_actions;
    ContinuityIssuesBuildResult { issues, edit_problems }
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

/// Implements the canonical context request action operation for Continuity audit.
fn canonical_context_request_action(action: &Value) -> Option<Value> {
    let action_kind = action_type(action);
    if action_kind != "request_context_documents"
        && !action.get("request_context_documents").is_some()
        && !action.get("requestContextDocuments").is_some()
    {
        return None;
    }

    let document_ids = context_document_ids_from_action(action);
    if document_ids.is_empty() {
        return None;
    }

    let mut canonical = serde_json::Map::new();
    canonical
        .insert("action_type".to_string(), Value::String("request_context_documents".to_string()));
    canonical.insert("document_ids".to_string(), json!(document_ids));
    if let Some(reason) = string_field(action, &["reason", "rationale", "why"]) {
        canonical.insert("reason".to_string(), Value::String(reason));
    }
    Some(Value::Object(canonical))
}

/// Implements the context document ids from action operation for Continuity audit.
fn context_document_ids_from_action(action: &Value) -> Vec<String> {
    let mut ids = string_array_field(
        action,
        &["document_ids", "documentIds", "request_context_documents", "requestContextDocuments"],
    )
    .unwrap_or_default();

    if let Some(documents) = action.get("documents").and_then(Value::as_array) {
        for document in documents {
            if let Some(id) = document.as_str() {
                ids.push(id.to_string());
                continue;
            }
            if let Some(path) = string_field(document, &["document_path", "documentPath", "path"]) {
                ids.push(path);
                continue;
            }
            if let Some(story_id) = string_field(document, &["story_id", "storyId"]) {
                if let Some(document_id) =
                    string_field(document, &["document_id", "documentId", "entry_id", "entryId"])
                {
                    ids.push(format!("{story_id}:{document_id}"));
                }
            }
        }
    }

    dedupe_document_ids(ids)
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

/// Implements the summary claims continuity issues operation for Continuity audit.
fn summary_claims_continuity_issues(text: &str) -> bool {
    let summary = text.to_lowercase();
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

/// Implements the fallback issues from unstructured summary operation for Continuity audit.
fn fallback_issues_from_unstructured_summary(
    active_document: &ProjectDocumentContent,
    summary: &str,
) -> Vec<ContinuityIssue> {
    unstructured_issue_segments(summary)
        .into_iter()
        .map(|message| ContinuityIssue {
            id: format!(
                "continuity_issue_{}_{}",
                active_document.document_id,
                Uuid::new_v4()
            ),
            document_id: active_document.document_id.clone(),
            range: None,
            severity: fallback_issue_severity(summary),
            message: format!(
                "Model reported an unstructured continuity finding: {}",
                message.trim()
            ),
            related_entry_ids: Vec::new(),
            related_fact_ids: Vec::new(),
            suggested_action: Some(
                "Review the manuscript and rerun the audit for structured edit suggestions; the model did not provide a usable finding schema."
                    .to_string(),
            ),
            suggested_edit: None,
            status: "open".to_string(),
        })
        .collect()
}

/// Implements the unstructured issue segments operation for Continuity audit.
fn unstructured_issue_segments(summary: &str) -> Vec<String> {
    let line_segments = summary
        .lines()
        .map(strip_list_marker)
        .filter(|line| line.len() > 18 && summary_claims_continuity_issues(line))
        .map(ToString::to_string)
        .collect::<Vec<_>>();
    if !line_segments.is_empty() {
        return line_segments;
    }

    let sentence_segments = summary
        .split_terminator(|character| matches!(character, '.' | ';' | '\n'))
        .map(str::trim)
        .filter(|sentence| sentence.len() > 18 && summary_claims_continuity_issues(sentence))
        .map(ToString::to_string)
        .collect::<Vec<_>>();
    if !sentence_segments.is_empty() {
        return sentence_segments;
    }

    let trimmed = summary.trim();
    if trimmed.is_empty() {
        Vec::new()
    } else {
        vec![trimmed.to_string()]
    }
}

/// Implements the strip list marker operation for Continuity audit.
fn strip_list_marker(line: &str) -> &str {
    line.trim()
        .trim_start_matches(|character: char| {
            character.is_ascii_digit() || matches!(character, '-' | '*' | '.' | ')' | ':' | ' ')
        })
        .trim()
}

/// Implements the fallback issue severity operation for Continuity audit.
fn fallback_issue_severity(summary: &str) -> String {
    let summary = summary.to_lowercase();
    if summary.contains("high") || summary.contains("severe") || summary.contains("impossible") {
        "High".to_string()
    } else if summary.contains("info") || summary.contains("minor") || summary.contains("soft") {
        "Info".to_string()
    } else {
        "Warning".to_string()
    }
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
    match severity.trim() {
        "High" => "High".to_string(),
        "Info" => "Info".to_string(),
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

/// Implements the estimate tokens operation for Continuity audit.
fn estimate_tokens(content: &str) -> usize {
    content.len() / 4 + 1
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
    content
        .lines()
        .filter(|line| {
            let trimmed = line.trim_start();
            trimmed.starts_with("# ") || trimmed.starts_with("## ")
        })
        .count()
}

/// Implements the write continuity recovery trace operation for Continuity audit.
fn write_continuity_recovery_trace(
    root: &Path,
    raw_response: &str,
    interpretation: &StructuredResponseInterpretResult,
) {
    if !interpretation.recovered && !interpretation.safe_failure {
        return;
    }

    let trace = recovery_trace(raw_response, interpretation);
    let path = root.join("ai").join("traces").join("response-recovery.jsonl");
    let _ = write_trace(path, &trace);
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
