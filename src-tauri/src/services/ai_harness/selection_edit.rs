// Implements AI harness behavior for Selection edit. Model output is parsed, repaired, traced,
// or staged so author content is never silently overwritten.
use std::path::Path;

use serde_json::Value;

use crate::models::ai_harness_assistant_chat::{
    AssistantActiveDocument, AssistantChatRequest, AssistantConversationTurn,
    AssistantModelMessage, AssistantPreparedRequest,
};
use crate::models::ai_harness_selection_edit::{
    InlineSelectionSuggestion, InlineSelectionSuggestionHunk, SelectionEditRequest,
    SelectionEditResponse, SelectionTextRange,
};
use crate::models::ai_harness_structured_responses::{
    StructuredResponseInterpretRequest, StructuredResponseInterpretResult,
};
use crate::models::context::ContextAssemblyPlan;
use crate::models::context_pin_context_entries::ContextEntryCandidate;
use crate::models::model_profile::ModelProfile;
use crate::models::structured_response::StructuredResponse;

use super::assistant_chat::{
    apply_requested_context_documents, build_document_catalog, checked_context_requests,
};
use super::context_assembly::{assemble_assistant_context, DEFAULT_CONTEXT_LIMIT};
use super::instruction_packs::instruction_pack_for_workflow;
use super::model_connection_profiles::{
    active_model_profile, send_chat_completion_with_options, ChatCompletionOptions,
};
use super::response_recovery::{interpret_structured_response, recovery_trace};
use super::trace_writer::write_trace;
use super::{model_client, operations};

/// Defines the MAX SELECTION MODEL PASSES constant used by Selection edit.
const MAX_SELECTION_MODEL_PASSES: usize = 5;

/// Rewrites the selected manuscript passage according to user instructions.
pub async fn rewrite_selection(
    request: SelectionEditRequest,
) -> Result<SelectionEditResponse, String> {
    run_selection_edit(request, "rewrite").await
}

/// Expands the selected manuscript passage while preserving the edit contract.
pub async fn expand_selection(
    request: SelectionEditRequest,
) -> Result<SelectionEditResponse, String> {
    run_selection_edit(request, "expand").await
}

/// Condenses the selected manuscript passage while preserving the edit contract.
pub async fn condense_selection(
    request: SelectionEditRequest,
) -> Result<SelectionEditResponse, String> {
    run_selection_edit(request, "condense").await
}

/// Missing or whitespace-only instructions use the workflow's full default in both renderers.
fn initial_instruction(request: &SelectionEditRequest) -> &str {
    request.instruction.as_deref().map(str::trim).filter(|value| !value.is_empty())
        .unwrap_or_else(|| default_instruction_for_workflow(&request.workflow))
}

/// Pack only frozen evidence. The caller supplies the approved excerpt and guide through
/// the local rendering scope, so no model, unrelated documents or mutable files are read.
pub(super) fn preview_first_request(
    request: &SelectionEditRequest,
    workspace: crate::models::project_workspace::ProjectWorkspace,
    catalog: &[crate::models::ai_harness_assistant_chat::AssistantAvailableDocument],
    candidates: &[ContextEntryCandidate],
    profile: &ModelProfile,
) -> Result<AssistantPreparedRequest, String> {
    let instruction = initial_instruction(request);
    let chat = assistant_request_from_selection(request, instruction);
    let document = super::context_assembly::loaded_document_content(&chat, &request.loaded_document)?;
    let assembly = super::context_assembly::assemble_frozen(
        workspace, &chat, document, candidates, profile.context_limit, &request.workflow,
    );
    build_prepared_request(
        &request.workflow,
        assembly.active_document,
        catalog.to_vec(),
        assembly.context_plan,
        assembly.context_candidates,
        &request.selection,
        instruction,
        profile.context_limit,
        Some(profile),
    )
}

/// Runs the shared selection-edit workflow for rewrite, expand, and condense actions.
pub async fn run_selection_edit(
    request: SelectionEditRequest,
    workflow: &str,
) -> Result<SelectionEditResponse, String> {
    if request.workflow != workflow {
        return Err(format!("Selection edit workflow must be {workflow}."));
    }

    if request.story_id.as_deref().is_some_and(|id| id != request.loaded_document.story_id)
        || request
            .document_id
            .as_deref()
            .is_some_and(|id| id != request.loaded_document.document_id)
        || request.loaded_document.document_id.trim().is_empty()
    {
        return Err("stale_source: The selected document changed. Select the passage again.".into());
    }
    validate_selection(&request.selection, &request.loaded_document.content)?;
    let project_path = request.project_path.clone();
    let root = Path::new(&project_path);
    let instruction = initial_instruction(&request).to_owned();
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
    let mut mock_responses = request.model_responses.clone();
    if mock_responses.is_empty() {
        if let Some(model_response) = request.model_response.clone() {
            mock_responses.push(model_response);
        }
    }
    let mut working_request = assistant_request_from_selection(&request, &instruction);
    let mut retrieval_steps = Vec::new();
    let mut repair_instruction: Option<String> = None;

    for pass_index in 0..MAX_SELECTION_MODEL_PASSES {
        operations::checkpoint()?;
        let effective_instruction =
            selection_effective_instruction(&instruction, repair_instruction.as_deref());
        let assembly = assemble_assistant_context(
            root,
            &working_request,
            &effective_instruction,
            context_limit,
            workflow,
        )?;
        let document_catalog = build_document_catalog(&assembly.workspace);
        let prepared_request = build_prepared_request(
            workflow,
            assembly.active_document.clone(),
            document_catalog,
            assembly.context_plan.clone(),
            assembly.context_candidates.clone(),
            &request.selection,
            &effective_instruction,
            context_limit,
            model_profile.as_ref(),
        )?;
        super::disclosure::verify_followups(
            &working_request.context_documents,
            &prepared_request.context_candidates,
        )?;
        let raw_response = model_response_for_pass(
            pass_index,
            &mock_responses,
            model_profile.as_ref(),
            &prepared_request,
            workflow,
            &request.selection,
        )
        .await?;
        operations::checkpoint()?;
        let mut interpretation = interpret_selection_response(workflow, &raw_response)?;
        if let Err(reason) = write_selection_recovery_trace(root, &raw_response, &interpretation) {
            interpretation.response.warnings.push(reason);
        }
        let mut parsed_response = interpretation.response;
        let requested_documents = checked_context_requests(&parsed_response.proposed_actions)?;
        if parsed_response.status == "needs_context" && requested_documents.is_empty() {
            return Err("invalid_context_request".into());
        }
        let (retrieval_step, added_count) = apply_requested_context_documents(
            pass_index + 1,
            requested_documents,
            &prepared_request.document_catalog,
            &mut working_request.context_documents,
            &prepared_request.active_document.story_id,
            &prepared_request.active_document.document_id,
        );
        let should_continue = added_count > 0 && pass_index + 1 < MAX_SELECTION_MODEL_PASSES;
        if retrieval_step.is_some()
            && !should_continue
            && super::disclosure::pinned_profile().is_some()
        {
            return Err(
                "context_unavailable: repeated, excluded, oversized or exhausted source request"
                    .into(),
            );
        }
        if let Some(mut retrieval_step) = retrieval_step {
            retrieval_step.continued = should_continue;
            retrieval_steps.push(retrieval_step);
        }

        if should_continue {
            continue;
        }

        if added_count > 0 {
            parsed_response.warnings.push(format!(
                "Selection edit requested more context after {MAX_SELECTION_MODEL_PASSES} model passes."
            ));
        }

        let suggestion = match suggestion_from_response(
            workflow,
            &request.selection,
            &parsed_response,
        ) {
            Ok(suggestion) => suggestion,
            Err(error) if pass_index + 1 < MAX_SELECTION_MODEL_PASSES => {
                repair_instruction =
                    Some(selection_repair_instruction(workflow, &request.selection, &error));
                continue;
            }
            Err(error) => {
                return Err(format!(
                    "Selection edit output could not satisfy local validation after {MAX_SELECTION_MODEL_PASSES} model passes: {error}"
                ));
            }
        };
        operations::checkpoint()?;
        super::disclosure::attach_evidence(
            &mut parsed_response.metadata,
            &prepared_request.context_candidates,
        );
        return Ok(SelectionEditResponse {
            parsed_response,
            prepared_request,
            retrieval_steps,
            suggestion,
            workspace: assembly.workspace,
        });
    }

    Err("Selection edit could not complete after context retrieval.".to_string())
}

/// Implements the selection effective instruction operation for Selection edit.
fn selection_effective_instruction(instruction: &str, repair_instruction: Option<&str>) -> String {
    match repair_instruction {
        Some(repair) => format!("{instruction}\n\n{repair}"),
        None => instruction.to_string(),
    }
}

/// Implements the parse selection edit response operation for Selection edit.
pub fn parse_selection_edit_response(
    workflow: &str,
    raw: &str,
) -> Result<StructuredResponse, String> {
    interpret_selection_response(workflow, raw).map(|interpretation| interpretation.response)
}

/// Implements the assistant request from selection operation for Selection edit.
fn assistant_request_from_selection(
    request: &SelectionEditRequest,
    instruction: &str,
) -> AssistantChatRequest {
    AssistantChatRequest {
        selection_attachment: None,
        creative: None,
        project_path: request.project_path.clone(),
        story_id: request
            .story_id
            .clone()
            .or_else(|| Some(request.loaded_document.story_id.clone())),
        document_id: request
            .document_id
            .clone()
            .or_else(|| Some(request.loaded_document.document_id.clone())),
        question: instruction.to_string(),
        model_profile_id: None,
        sampling_mode: Some("editing".to_string()),
        conversation_turns: Vec::<AssistantConversationTurn>::new(),
        model_response: None,
        model_responses: Vec::new(),
        loaded_document: Some(request.loaded_document.clone()),
        loaded_context_documents: request.loaded_context_documents.clone(),
        context_documents: request.context_documents.clone(),
    }
}

/// Implements the build prepared request operation for Selection edit.
fn build_prepared_request(
    workflow: &str,
    active_document: AssistantActiveDocument,
    document_catalog: Vec<crate::models::ai_harness_assistant_chat::AssistantAvailableDocument>,
    mut context_plan: ContextAssemblyPlan,
    mut context_candidates: Vec<ContextEntryCandidate>,
    selection: &SelectionTextRange,
    instruction: &str,
    _context_limit: usize,
    model_profile: Option<&ModelProfile>,
) -> Result<AssistantPreparedRequest, String> {
    let instruction_pack = instruction_pack_for_workflow(workflow)?;
    let catalog_block = document_catalog
        .iter()
        .map(|document| {
            let kind = document.kind.as_deref().unwrap_or("none");
            format!(
                "- [{}] {}/{} | {} | status {} | kind {} | pinned {}",
                document.document_type,
                document.story_id,
                document.document_id,
                document.title,
                document.status,
                kind,
                document.pinned
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let constraints = workflow_constraints(workflow, selection);
    let retrieval = if document_catalog.is_empty() {
        "No additional documents are available. Do not request context."
    } else {
        "If needed, request only listed documents in a separate pass without edits."
    };
    // Keep examples out of the retrieval query and the edit target. Their bytes
    // remain mandatory when fitting the final rendered request or any repair.
    let instruction = match super::disclosure::writing_guidance() {
        Some(guidance) => format!("{instruction}\n\nApproved writing guidance:\n{guidance}"),
        None => instruction.to_owned(),
    };
    let render = |context_block: &str| {
        format!(
        "Instruction:\n{instruction}\n\nWorkflow constraints:\n{constraints}\n\nSelected range:\n{}..{}\n\nSelected text:\n{}\n\nActive document:\n# {}\n{}\n\nContext candidates:\n{}\n\nAvailable project documents:\n{}\n\nReturn a stage_manuscript_text action with replacement_text for exactly the selected range. {retrieval}",
        selection.start,
        selection.end,
        selection.text,
        active_document.title,
        active_document.excerpt,
        context_block,
        if catalog_block.is_empty() { "None" } else { &catalog_block }
    )
    };
    let mut messages = vec![AssistantModelMessage {
        role: "system".to_string(),
        content: instruction_pack.system_prompt,
    }];
    super::budget::fit_rendered(
        &mut context_plan,
        &mut messages,
        &mut context_candidates,
        crate::models::context::OutputClass::Selection,
        model_profile.and_then(|p| ChatCompletionOptions::selection_edit(p).max_tokens),
        render,
    );

    Ok(AssistantPreparedRequest {
        workflow: workflow.to_string(),
        instruction_template_id: instruction_pack.template.id,
        model_profile_id: model_profile.map(|profile| profile.id.clone()),
        model_profile_name: model_profile.map(|profile| profile.name.clone()),
        model_name: model_profile.map(|profile| profile.model_name.clone()),
        active_document,
        document_catalog,
        context_plan,
        context_candidates,
        messages,
    })
}

/// Implements the workflow constraints operation for Selection edit.
fn workflow_constraints(workflow: &str, selection: &SelectionTextRange) -> String {
    match workflow {
        "expand" => [
            "Return replacement text that is longer than the selected text.",
            "Rewrite the whole selected range as an integrated expansion.",
            "Do not merely append a sentence, phrase, or explanation to the end of the original selection.",
            "Add useful texture or clarity where it serves the selected passage.",
            "Keep additions proportionate and preserve voice, continuity, chronology, and canon facts.",
        ]
        .join("\n"),
        "condense" => format!(
            "{}\n{}\n{}\n{}\nSelected length: {} characters.",
            "Return replacement text that is shorter than the selected text.",
            "Condense the whole selected range, not only the ending or one isolated phrase.",
            "Do not add new sensory detail, new story beats, exposition, or explanation.",
            "Remove redundancy and tighten phrasing while preserving voice, chronology, and canon facts.",
            selection.text.chars().count(),
        ),
        _ => [
            "Rewrite the whole selected range according to the request.",
            "Do not merely add a prefix, suffix, or explanation around mostly unchanged text unless the user explicitly requested a tiny local edit.",
            "Preserve narrative intent, point of view, tense, chronology, and canon facts.",
            "Only change the selected range.",
        ]
        .join("\n"),
    }
}

/// Requests one model pass while preserving transport errors for repair logic.
async fn model_response_for_pass(
    pass_index: usize,
    mock_responses: &[String],
    model_profile: Option<&ModelProfile>,
    prepared_request: &AssistantPreparedRequest,
    workflow: &str,
    _selection: &SelectionTextRange,
) -> Result<String, String> {
    if !mock_responses.is_empty() {
        return mock_responses.get(pass_index).cloned().ok_or_else(|| "replay_exhausted".into());
    }

    match model_profile {
        Some(profile) => {
            model_client::phase(
                workflow,
                None,
                send_chat_completion_with_options(
                    profile,
                    &prepared_request.messages,
                    ChatCompletionOptions::selection_edit(profile),
                ),
            )
            .await
        }
        None => Err(format!("No model profile is configured for {workflow} selection editing.")),
    }
}

/// Implements the interpret selection response operation for Selection edit.
fn interpret_selection_response(
    workflow: &str,
    raw: &str,
) -> Result<StructuredResponseInterpretResult, String> {
    interpret_structured_response(StructuredResponseInterpretRequest {
        workflow: workflow.to_string(),
        raw_response: raw.to_string(),
    })
}

/// Implements the suggestion from response operation for Selection edit.
fn suggestion_from_response(
    workflow: &str,
    selection: &SelectionTextRange,
    response: &StructuredResponse,
) -> Result<InlineSelectionSuggestion, String> {
    let replacement =
        replacement_text_from_actions(&response.proposed_actions).ok_or_else(|| {
            "Selection edit response did not include stage_manuscript_text.replacement_text."
                .to_string()
        })?;
    let replacement = replacement_scoped_to_selection(workflow, selection, &replacement)?;
    if replacement.trim().is_empty() || replacement == selection.text {
        return Err("invalid_edit: The replacement was empty or unchanged.".into());
    }
    validate_workflow_replacement(workflow, selection, &replacement)?;
    let id = format!("selection_{}_{}_{}", workflow, selection.start, selection.end);

    Ok(InlineSelectionSuggestion {
        id: id.clone(),
        workflow: workflow.to_string(),
        title: title_for_workflow(workflow).to_string(),
        explanation: response.user_visible_text.clone(),
        range_start: selection.start,
        range_end: selection.end,
        original_text: selection.text.clone(),
        replacement_text: replacement.clone(),
        hunks: vec![InlineSelectionSuggestionHunk {
            id: format!("{id}_hunk_1"),
            range_start: selection.start,
            range_end: selection.end,
            original_text: selection.text.clone(),
            replacement_text: replacement,
            status: "pending".to_string(),
        }],
    })
}

/// Implements the replacement scoped to selection operation for Selection edit.
fn replacement_scoped_to_selection(
    workflow: &str,
    selection: &SelectionTextRange,
    replacement: &str,
) -> Result<String, String> {
    if !replacement_appears_overscoped(selection, replacement) {
        return Ok(replacement.to_string());
    }

    if let Some(paragraph) = first_replacement_paragraph(selection, replacement) {
        if !replacement_appears_overscoped(selection, &paragraph)
            && validate_workflow_replacement(workflow, selection, &paragraph).is_ok()
        {
            return Ok(paragraph);
        }
    }

    Err(
        "Selection edit replacement appears to target more than the selected range; return only replacement_text for the selected text."
            .to_string(),
    )
}

/// Implements the replacement appears overscoped operation for Selection edit.
fn replacement_appears_overscoped(selection: &SelectionTextRange, replacement: &str) -> bool {
    let selected_len = selection.text.trim().chars().count();
    let replacement_len = replacement.trim().chars().count();
    if selected_len == 0 || replacement_len == 0 {
        return false;
    }

    let selection_is_single_block = !selection.text.trim().contains("\n\n");
    let replacement_has_markdown_sections =
        replacement.lines().any(|line| line.trim_start().starts_with('#'));

    if selection_is_single_block && replacement_has_markdown_sections {
        return true;
    }

    replacement_len > selected_len.saturating_mul(4).max(600)
}

/// Implements the first replacement paragraph operation for Selection edit.
fn first_replacement_paragraph(
    selection: &SelectionTextRange,
    replacement: &str,
) -> Option<String> {
    let selection_starts_with_heading = selection.text.trim_start().starts_with('#');
    replacement
        .split("\n\n")
        .map(str::trim)
        .filter(|block| !block.is_empty())
        .find(|block| selection_starts_with_heading || !block.starts_with('#'))
        .map(str::to_string)
}

/// Implements the validate workflow replacement operation for Selection edit.
fn validate_workflow_replacement(
    workflow: &str,
    selection: &SelectionTextRange,
    replacement: &str,
) -> Result<(), String> {
    let selected_len = selection.text.trim().chars().count();
    let replacement_len = replacement.trim().chars().count();

    match workflow {
        "expand" if replacement_len <= selected_len => Err(
            "Expand returned text that is not longer than the selection; try Rewrite or Condense instead."
                .to_string(),
        ),
        "condense" if replacement_len >= selected_len => Err(
            "Condense returned text that is not shorter than the selection; try Rewrite or Expand instead."
                .to_string(),
        ),
        _ => validate_whole_selection_revision(workflow, selection, replacement),
    }
}

/// Implements the validate whole selection revision operation for Selection edit.
fn validate_whole_selection_revision(
    workflow: &str,
    selection: &SelectionTextRange,
    replacement: &str,
) -> Result<(), String> {
    let selected = normalized_selection_text(&selection.text);
    let replacement = normalized_selection_text(replacement);
    if selected.is_empty() || replacement.is_empty() {
        return Ok(());
    }

    match workflow {
        "expand" if is_edge_only_expansion(&selected, &replacement) => Err(
            "Expand returned an edge-only edit; revise the whole selected range instead of appending or prepending detail."
                .to_string(),
        ),
        "condense" if is_edge_only_condensation(&selected, &replacement) => Err(
            "Condense returned an edge-only trim; tighten the whole selected range instead of only trimming the start or end."
                .to_string(),
        ),
        "rewrite" if is_edge_only_expansion(&selected, &replacement) => Err(
            "Rewrite returned an edge-only edit; revise the whole selected range instead of adding text around it."
                .to_string(),
        ),
        _ => Ok(()),
    }
}

/// Implements the normalized selection text operation for Selection edit.
fn normalized_selection_text(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Implements the is edge only expansion operation for Selection edit.
fn is_edge_only_expansion(selected: &str, replacement: &str) -> bool {
    replacement != selected
        && ((replacement.starts_with(selected) && replacement[selected.len()..].trim().len() > 0)
            || (replacement.ends_with(selected)
                && replacement[..replacement.len() - selected.len()].trim().len() > 0))
}

/// Implements the is edge only condensation operation for Selection edit.
fn is_edge_only_condensation(selected: &str, replacement: &str) -> bool {
    let selected_core = normalized_terminal_core(selected);
    let replacement_core = normalized_terminal_core(replacement);
    replacement != selected
        && ((selected_core.starts_with(&replacement_core)
            && selected_core[replacement_core.len()..].trim().len() > 0)
            || (selected.ends_with(replacement)
                && selected[..selected.len() - replacement.len()].trim().len() > 0))
}

/// Implements the normalized terminal core operation for Selection edit.
fn normalized_terminal_core(text: &str) -> String {
    text.trim_end_matches(['.', '!', '?']).trim().to_string()
}

/// Implements the selection repair instruction operation for Selection edit.
fn selection_repair_instruction(
    workflow: &str,
    selection: &SelectionTextRange,
    error: &str,
) -> String {
    let selected_len = selection.text.trim().chars().count();
    let constraint = match workflow {
        "expand" => format!(
            "Return corrected replacement_text that is strictly longer than {selected_len} characters and rewrites the whole selected range as an integrated expansion, not an end append."
        ),
        "condense" => format!(
            "Return corrected replacement_text that is strictly shorter than {selected_len} characters and condenses the whole selected range, not only the ending."
        ),
        _ => "Return corrected replacement_text for the whole selected range.".to_string(),
    };

    format!(
        "Repair required: the previous staged replacement failed local validation: {error}\n{constraint}\nReturn only the same structured JSON shape. Keep user_visible_text as a concise summary and put prose only in stage_manuscript_text.replacement_text."
    )
}

/// Implements the replacement text from actions operation for Selection edit.
fn replacement_text_from_actions(actions: &[Value]) -> Option<String> {
    actions.iter().find_map(|action| {
        let action_type = action
            .get("action_type")
            .or_else(|| action.get("type"))
            .and_then(Value::as_str)
            .unwrap_or_default();
        if action_type != "stage_manuscript_text" {
            return None;
        }
        ["replacement_text", "replacementText", "text", "content", "manuscript_text"]
            .iter()
            .find_map(|field| action.get(field).and_then(Value::as_str).and_then(non_empty))
    })
}

/// Implements the non empty operation for Selection edit.
fn non_empty(value: impl Into<String>) -> Option<String> {
    let value = value.into();
    if value.trim().is_empty() {
        None
    } else {
        Some(value)
    }
}

/// Implements the validate selection operation for Selection edit.
fn validate_selection(selection: &SelectionTextRange, content: &str) -> Result<(), String> {
    if selection.start >= selection.end {
        return Err("Select manuscript text before asking AI to revise it.".to_string());
    }
    if super::text_edit::slice_by_utf16_range(content, selection.start, selection.end)
        != Some(selection.text.as_str())
    {
        return Err("stale_source: Select the passage again in the current draft.".into());
    }
    if selection.text.trim().is_empty() {
        return Err("Selected text is empty.".to_string());
    }
    Ok(())
}

/// Implements the default instruction for workflow operation for Selection edit.
fn default_instruction_for_workflow(workflow: &str) -> &'static str {
    match workflow {
        "expand" => {
            "Expand the selected passage into longer replacement text while preserving voice and continuity."
        }
        "condense" => {
            "Condense the selected passage into shorter replacement text without adding new detail."
        }
        _ => "Rewrite the selected passage while preserving intent, voice, and continuity.",
    }
}

/// Implements the title for workflow operation for Selection edit.
fn title_for_workflow(workflow: &str) -> &'static str {
    match workflow {
        "expand" => "Expansion staged",
        "condense" => "Condensation staged",
        _ => "Rewrite staged",
    }
}

/// Implements the write selection recovery trace operation for Selection edit.
fn write_selection_recovery_trace(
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
