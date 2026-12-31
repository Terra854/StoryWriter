// Implements AI harness behavior for Assistant chat. Model output is parsed, repaired, traced,
// or staged so author content is never silently overwritten.
pub(super) mod creative;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::Value;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::models::ai_conversation::{AiConversation, AiMessage};
use crate::models::ai_harness_assistant_chat::{
    empty_metadata, AssistantActiveDocument, AssistantAvailableDocument,
    AssistantChatProgressEvent, AssistantChatRequest, AssistantChatResponse,
    AssistantContextDocumentRequest, AssistantConversationTurn, AssistantModelMessage,
    AssistantPreparedRequest, AssistantRetrievalDocument, AssistantRetrievalStep,
};
use crate::models::ai_harness_selection_edit::{
    InlineSelectionSuggestion, InlineSelectionSuggestionHunk,
};
use crate::models::ai_harness_structured_responses::{
    StructuredResponseInterpretRequest, StructuredResponseInterpretResult,
};
use crate::models::context::ContextAssemblyPlan;
use crate::models::context_pin_context_entries::ContextEntryCandidate;
use crate::models::model_profile::ModelProfile;
use crate::models::project_workspace::ProjectWorkspace;
use crate::models::structured_response::StructuredResponse;

use super::assistant_rewrite_decomposition::{
    run_decomposed_broad_rewrite, DecomposedRewriteInput,
};
use super::context_assembly::{
    assemble_assistant_context, AssistantContextAssembly, DEFAULT_CONTEXT_LIMIT,
};
use super::instruction_packs::instruction_pack_for_workflow;
use super::large_task_routing::{
    profile_uses_large_task_decomposition, select_large_task_route, LargeTaskRouteInput,
    LargeTaskWorkflow,
};
use super::model_connection_profiles::{
    active_model_profile, model_profile_by_id,
    send_chat_completion_with_options_and_timeout_detailed, ChatCompletionOptions,
};
use super::response_recovery::{interpret_structured_response, recovery_trace};
use super::text_edit::{resolve_text_edit_for_content, text_edit_ranges_overlap, ResolvedTextEdit};
use super::trace_writer::write_trace;

/// Defines the WORKFLOW constant used by Assistant chat.
const WORKFLOW: &str = "assistant_chat";
pub(crate) const SEMANTIC_REWRITE_CONTRACT_WORKFLOW: &str = "assistant_rewrite_semantic_contract";
pub(crate) const SEMANTIC_REWRITE_CONTRACT_PROMPT: &str =
    include_str!("../../../prompts/writing/assistant-rewrite-semantic-contract.md");
/// Defines the MAX ASSISTANT MODEL PASSES constant used by Assistant chat.
const MAX_ASSISTANT_MODEL_PASSES: usize = 7;
/// Defines the MAX PRIOR CONVERSATION TURNS constant used by Assistant chat.
const MAX_PRIOR_CONVERSATION_TURNS: usize = 12;
/// Defines the MAX PRIOR CONVERSATION TURN CHARS constant used by Assistant chat.
const MAX_PRIOR_CONVERSATION_TURN_CHARS: usize = 1_200;
/// Defines the MIN BROAD REWRITE COVERAGE RATIO constant used by Assistant chat.
const MIN_BROAD_REWRITE_COVERAGE_RATIO: f32 = 0.25;
/// Defines the MAX BROAD REWRITE COVERAGE REPAIR ATTEMPTS constant used by Assistant chat.
const MAX_BROAD_REWRITE_COVERAGE_REPAIR_ATTEMPTS: usize = 2;
/// Defines the MIN BROAD REWRITE LENGTH RATIO PERCENT constant used by Assistant chat.
const MIN_BROAD_REWRITE_LENGTH_RATIO_PERCENT: usize = 80;
/// Defines the MIN BROAD REWRITE DIALOGUE RATIO PERCENT constant used by Assistant chat.
const MIN_BROAD_REWRITE_DIALOGUE_RATIO_PERCENT: usize = 65;
/// Defines the MIN BROAD REWRITE QUALITY WORDS constant used by Assistant chat.
const MIN_BROAD_REWRITE_QUALITY_WORDS: usize = 250;
/// Defines the MIN BROAD REWRITE DIALOGUE EXCHANGES constant used by Assistant chat.
const MIN_BROAD_REWRITE_DIALOGUE_EXCHANGES: usize = 6;
/// Defines the ASSISTANT EDITING TIMEOUT SECS constant used by Assistant chat.
const ASSISTANT_EDITING_TIMEOUT_SECS: u64 = 180;
/// Defines the ASSISTANT DRAFTING TIMEOUT SECS constant used by Assistant chat.
const ASSISTANT_DRAFTING_TIMEOUT_SECS: u64 = 300;
/// Defines the ASSISTANT BROAD REWRITE TIMEOUT SECS constant used by Assistant chat.
const ASSISTANT_BROAD_REWRITE_TIMEOUT_SECS: u64 = 900;

/// Carries Assistant Progress Reporter data across the Assistant chat backend boundary.
#[derive(Clone)]
pub struct AssistantProgressReporter {
    request_id: String,
    project_path: String,
    story_id: Option<String>,
    document_id: Option<String>,
    started_at: Instant,
    emit: Option<Arc<dyn Fn(AssistantChatProgressEvent) + Send + Sync>>,
}

/// Emits progress events for long-running assistant chat requests.
impl AssistantProgressReporter {
    /// Creates a reporter that records request metadata without emitting UI events.
    pub fn noop(request: &AssistantChatRequest) -> Self {
        Self {
            request_id: Uuid::new_v4().to_string(),
            project_path: request.project_path.clone(),
            story_id: request.story_id.clone(),
            document_id: request.document_id.clone(),
            started_at: Instant::now(),
            emit: None,
        }
    }

    /// Creates a reporter that emits progress events through the supplied callback.
    pub fn new(
        request: &AssistantChatRequest,
        request_id: String,
        emit: impl Fn(AssistantChatProgressEvent) + Send + Sync + 'static,
    ) -> Self {
        Self {
            request_id,
            project_path: request.project_path.clone(),
            story_id: request.story_id.clone(),
            document_id: request.document_id.clone(),
            started_at: Instant::now(),
            emit: Some(Arc::new(emit)),
        }
    }

    /// Emits a task-start event and returns a handle that can complete or fail it.
    pub fn start_task(
        &self,
        workflow: &str,
        task: &str,
        label: impl Into<String>,
        pass_number: usize,
        attempt: Option<usize>,
    ) -> AssistantProgressTask {
        let task = AssistantProgressTask {
            reporter: self.clone(),
            workflow: workflow.to_string(),
            task: task.to_string(),
            label: label.into(),
            pass_number,
            attempt,
            started_at: Instant::now(),
        };
        task.emit("running", None);
        task
    }

    /// Emits an informational progress event that is not tied to a task lifetime.
    pub fn note(
        &self,
        workflow: &str,
        task: &str,
        label: impl Into<String>,
        pass_number: usize,
        detail: Option<String>,
    ) {
        self.emit_event(AssistantChatProgressEvent {
            request_id: self.request_id.clone(),
            project_path: self.project_path.clone(),
            story_id: self.story_id.clone(),
            document_id: self.document_id.clone(),
            workflow: workflow.to_string(),
            task: task.to_string(),
            label: label.into(),
            status: "completed".to_string(),
            detail,
            pass_number,
            attempt: None,
            task_elapsed_seconds: 0,
            overall_elapsed_seconds: self.started_at.elapsed().as_secs(),
        });
    }

    /// Forwards a progress event when the caller supplied an emitter callback.
    fn emit_event(&self, event: AssistantChatProgressEvent) {
        if super::operations::progress(&event) {
            return;
        }
        if let Some(emit) = &self.emit {
            emit(event);
        }
    }
}

/// Carries Assistant Progress Task data across the Assistant chat backend boundary.
pub struct AssistantProgressTask {
    reporter: AssistantProgressReporter,
    workflow: String,
    task: String,
    label: String,
    pass_number: usize,
    attempt: Option<usize>,
    started_at: Instant,
}

/// Completes progress events that were opened by AssistantProgressReporter.
impl AssistantProgressTask {
    /// Marks the task as completed and includes a human-readable detail string.
    pub fn complete(&self, detail: impl Into<String>) {
        self.emit("completed", Some(detail.into()));
    }

    /// Marks the task as failed and includes the failure detail for the UI.
    pub fn fail(&self, detail: impl Into<String>) {
        self.emit("error", Some(detail.into()));
    }

    /// Emits the terminal task event with elapsed time from task start.
    fn emit(&self, status: &str, detail: Option<String>) {
        self.reporter.emit_event(AssistantChatProgressEvent {
            request_id: self.reporter.request_id.clone(),
            project_path: self.reporter.project_path.clone(),
            story_id: self.reporter.story_id.clone(),
            document_id: self.reporter.document_id.clone(),
            workflow: self.workflow.clone(),
            task: self.task.clone(),
            label: self.label.clone(),
            status: status.to_string(),
            detail,
            pass_number: self.pass_number,
            attempt: self.attempt,
            task_elapsed_seconds: self.started_at.elapsed().as_secs(),
            overall_elapsed_seconds: self.reporter.started_at.elapsed().as_secs(),
        });
    }
}

/// Runs assistant chat with a no-op progress reporter for non-streaming callers.
pub async fn ask_assistant_chat(
    request: AssistantChatRequest,
) -> Result<AssistantChatResponse, String> {
    let reporter = AssistantProgressReporter::noop(&request);
    ask_assistant_chat_with_progress(request, reporter).await
}

/// Runs assistant chat while reporting retrieval, model, and repair progress.
pub async fn ask_assistant_chat_with_progress(
    request: AssistantChatRequest,
    progress: AssistantProgressReporter,
) -> Result<AssistantChatResponse, String> {
    // Keep the nested rewrite, provider and repair futures off the caller's stack.
    // This entry point also runs inside the desktop command's disclosure scope.
    Box::pin(run_assistant_chat(request, progress)).await
}

/// Route one request through the reviewed context and its allowed model passes.
async fn run_assistant_chat(
    mut request: AssistantChatRequest,
    progress: AssistantProgressReporter,
) -> Result<AssistantChatResponse, String> {
    let project_path = request.project_path.clone();
    let root = Path::new(&project_path);
    let question =
        required_text(&request.question, "Ask a question before sending it to the assistant.")?;
    let sampling_mode = creative::prepare(&mut request)?;
    // Legacy single-response tests explicitly model one pass. Never peek at future
    // fixture content to decide whether a real or replayed workflow needs repair.
    let repair_limit = if request.model_response.is_some() && request.model_responses.is_empty() {
        1
    } else {
        MAX_ASSISTANT_MODEL_PASSES
    };
    let mut mock_responses = request.model_responses.clone();
    if mock_responses.is_empty() {
        if let Some(model_response) = request.model_response.clone() {
            mock_responses.push(model_response);
        }
    }
    let model_profile = assistant_model_profile_for_request(&request, !mock_responses.is_empty())?;
    let context_limit = model_profile
        .as_ref()
        .map(|profile| profile.context_limit)
        .unwrap_or(DEFAULT_CONTEXT_LIMIT);
    if should_use_decomposed_broad_rewrite(&question, sampling_mode, model_profile.as_ref())
        || (super::assistant_rewrite_decomposition::explicit_broad_revision(&request)
            && model_profile.as_ref().is_some_and(profile_uses_large_task_decomposition))
    {
        return run_decomposed_broad_rewrite(DecomposedRewriteInput {
            root,
            request,
            question,
            context_limit,
            model_profile: model_profile.as_ref(),
            progress,
        })
        .await;
    }
    if should_use_semantic_broad_markdown_rewrite(&question, sampling_mode, model_profile.as_ref())
    {
        return run_semantic_broad_markdown_rewrite(
            root,
            request,
            question,
            context_limit,
            model_profile.as_ref(),
            progress,
            sampling_mode,
        )
        .await;
    }
    let mut working_request = request;
    let mut retrieval_steps = Vec::new();
    let mut edit_repair_instruction: Option<String> = None;
    let mut edit_repair_warning: Option<&'static str> = None;
    let mut coverage_repair_attempts = 0;

    for pass_index in 0..MAX_ASSISTANT_MODEL_PASSES {
        super::operations::checkpoint()?;
        let pass_number = pass_index + 1;
        progress.note(
            WORKFLOW,
            "prepare_context",
            format!("Preparing assistant pass {pass_number}"),
            pass_number,
            None,
        );
        let assembly =
            assemble_assistant_context(root, &working_request, &question, context_limit, WORKFLOW)?;
        let document_catalog = build_document_catalog(&assembly.workspace);
        let prepared_request = build_prepared_request(
            assembly.active_document.clone(),
            document_catalog,
            assembly.context_plan.clone(),
            assembly.context_candidates.clone(),
            &question,
            &working_request,
            context_limit,
            model_profile.as_ref(),
            None,
            edit_repair_instruction.as_deref(),
            sampling_mode,
        );
        // A document-wide edit can start directly and still exceed the approved window
        // after rendering. Split only before the first dispatch and with profile permission.
        if pass_index == 0
            && sampling_mode == AssistantSamplingMode::Drafting
            && question_requests_document_wide_edit(&question)
            && model_profile.as_ref().is_some_and(profile_uses_large_task_decomposition)
        {
            let budget = prepared_request
                .context_plan
                .budget
                .as_ref()
                .ok_or("budget_exceeded: unknown fit")?;
            if super::large_task_routing::route_by_budget(budget, true)?
                == super::large_task_routing::LargeTaskRouteMode::Decomposed
            {
                return run_decomposed_broad_rewrite(DecomposedRewriteInput {
                    root,
                    request: working_request,
                    question,
                    context_limit,
                    model_profile: model_profile.as_ref(),
                    progress,
                })
                .await;
            }
        }
        super::disclosure::verify_followups(
            &working_request.context_documents,
            &prepared_request.context_candidates,
        )?;
        let pass_task = progress.start_task(
            WORKFLOW,
            "model_pass",
            format!("Assistant model pass {pass_number}"),
            pass_number,
            None,
        );
        let raw_response = match model_response_for_pass(
            pass_index,
            &mock_responses,
            model_profile.as_ref(),
            &prepared_request,
            &question,
            sampling_mode,
        )
        .await
        {
            Ok(model_response) => {
                pass_task.complete(model_response.detail);
                model_response.content
            }
            Err(error) => {
                pass_task.fail(error.clone());
                return Err(error);
            }
        };
        if sampling_mode == AssistantSamplingMode::Advice {
            // Even a well-formed edit from the provider is inert in a read-only request.
            let answer = creative::answer(&working_request, &raw_response)?;
            progress.note(WORKFLOW, "complete", "Assistant advice ready", pass_number, None);
            return Ok(build_chat_response(
                &question, assembly, prepared_request, answer, retrieval_steps, None,
            ));
        }
        if should_handle_plain_response_as_broad_markdown(
            &question,
            sampling_mode,
            model_profile.as_ref(),
            &mock_responses,
        ) && !assistant_response_is_single_json_payload(&raw_response)
        {
            match broad_markdown_rewrite_from_response(&assembly.document, &raw_response, &question)
            {
                Ok((mut parsed_response, staged_edit)) => {
                    if let Some(warning) = edit_repair_warning {
                        if !parsed_response
                            .warnings
                            .iter()
                            .any(|existing| existing.contains(warning))
                        {
                            parsed_response.warnings.push(warning.to_string());
                        }
                    }
                    progress.note(
                        WORKFLOW,
                        "complete",
                        "Assistant document edit ready",
                        pass_number,
                        Some(format!("Completed after {pass_number} model pass(es).")),
                    );
                    return Ok(build_chat_response(
                        &question,
                        assembly,
                        prepared_request,
                        parsed_response,
                        retrieval_steps,
                        Some(staged_edit),
                    ));
                }
                Err(error)
                    if can_request_model_repair(
                        pass_index,
                        repair_limit,
                        &mock_responses,
                        model_profile.as_ref(),
                    ) =>
                {
                    edit_repair_instruction =
                        Some(assistant_document_markdown_repair_instruction(&error));
                    edit_repair_warning =
                        Some("Requested document Markdown edit repair after invalid output.");
                    progress.note(
                        WORKFLOW,
                        "repair_request",
                        "Requesting document Markdown edit repair",
                        pass_number,
                        Some(error),
                    );
                    continue;
                }
                Err(error) => {
                    let parsed_response = StructuredResponse {
                        workflow: WORKFLOW.to_string(),
                        status: "error".to_string(),
                        user_visible_text: format!("I could not stage that rewrite: {error}"),
                        proposed_actions: Vec::new(),
                        metadata: empty_metadata("Document Markdown edit could not be staged"),
                        warnings: Vec::new(),
                        errors: vec![error],
                    };
                    progress.note(
                        WORKFLOW,
                        "complete",
                        "Assistant document edit failed",
                        pass_number,
                        Some(format!("Completed after {pass_number} model pass(es).")),
                    );
                    return Ok(build_chat_response(
                        &question,
                        assembly,
                        prepared_request,
                        parsed_response,
                        retrieval_steps,
                        None,
                    ));
                }
            }
        }
        let mut interpretation = interpret_assistant_chat_response(&raw_response)?;
        if let Err(reason) = write_response_recovery_trace(root, &raw_response, &interpretation) {
            interpretation.response.warnings.push(reason);
        }
        let schema_error = assistant_strict_schema_error(&raw_response, &interpretation);
        // A malformed retrieval response must not turn into an unrestricted repair
        // pass. A naked needs_context status cannot authorize an accompanying edit.
        if super::disclosure::pinned_profile().is_some() {
            let asks =
                interpretation.response.proposed_actions.iter().any(action_is_context_request);
            if (schema_error.is_some() && asks)
                || (interpretation.response.status == "needs_context" && !asks)
            {
                return Err("invalid_context_request".into());
            }
        }
        if let Some(schema_error) = schema_error.as_ref() {
            if can_request_model_repair(
                pass_index,
                repair_limit,
                &mock_responses,
                model_profile.as_ref(),
            ) {
                edit_repair_instruction = Some(assistant_schema_repair_instruction(schema_error));
                edit_repair_warning = Some("Requested strict assistant response schema repair.");
                progress.note(
                    WORKFLOW,
                    "schema_repair",
                    "Requesting strict response schema repair",
                    pass_number,
                    Some(schema_error.clone()),
                );
                continue;
            }
        }
        let mut parsed_response = interpretation.response;
        if let Some(schema_error) = schema_error {
            parsed_response.status = "error".to_string();
            parsed_response.user_visible_text =
                format!("Assistant response did not follow the required schema: {schema_error}");
            if !parsed_response.errors.contains(&schema_error) {
                parsed_response.errors.push(schema_error);
            }
        }
        let requested_documents = checked_context_requests(&parsed_response.proposed_actions)?;
        let (retrieval_step, added_count) = apply_requested_context_documents(
            pass_index + 1,
            requested_documents,
            &prepared_request.document_catalog,
            &mut working_request.context_documents,
            &assembly.active_document.story_id,
            &assembly.active_document.document_id,
        );
        let should_continue = added_count > 0 && pass_index + 1 < MAX_ASSISTANT_MODEL_PASSES;
        // A denied, duplicate or exhausted tool call is terminal. Never offer an edit
        // or a repair pass based on a source the provider did not receive.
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
            if added_count > 0 {
                progress.note(
                    WORKFLOW,
                    "context_request",
                    format!("Loaded {added_count} requested context document(s)"),
                    pass_number,
                    Some(if should_continue {
                        format!("Continuing to assistant pass {}.", pass_number + 1)
                    } else {
                        "Reached final context retrieval pass.".to_string()
                    }),
                );
            }
            retrieval_steps.push(retrieval_step);
        }

        if should_continue {
            continue;
        }

        if added_count > 0 {
            parsed_response.warnings.push(format!(
                "Assistant requested more context after {MAX_ASSISTANT_MODEL_PASSES} model passes."
            ));
        }
        let had_stage_action =
            parsed_response.proposed_actions.iter().any(action_is_stage_text_edit);
        let had_context_request =
            parsed_response.proposed_actions.iter().any(action_is_context_request);
        let allow_multiple_staged_edits = sampling_mode == AssistantSamplingMode::Drafting;
        if (working_request.creative.is_some() || question_requests_document_edit(&question))
            && !had_stage_action
            && !had_context_request
            && !response_looks_like_clarifying_question(&parsed_response.user_visible_text)
            && can_request_model_repair(
                pass_index,
                repair_limit,
                &mock_responses,
                model_profile.as_ref(),
            )
        {
            if should_use_active_document_markdown_edit(
                &question,
                sampling_mode,
                model_profile.as_ref(),
            ) {
                edit_repair_instruction = Some(assistant_document_markdown_repair_instruction(
                    "The response was JSON without a context request or complete revised Markdown.",
                ));
                edit_repair_warning =
                    Some("Requested document Markdown edit after prose-only edit response.");
            } else {
                edit_repair_instruction =
                    Some(assistant_missing_edit_instruction(allow_multiple_staged_edits));
                edit_repair_warning = Some("Requested staged edit after prose-only edit response.");
            }
            progress.note(
                WORKFLOW,
                "repair_request",
                "Requesting staged edit repair",
                pass_number,
                Some(
                    "The assistant described an edit but did not return a staged edit action."
                        .to_string(),
                ),
            );
            continue;
        }
        let staged_edit = staged_edit_from_response(
            &assembly.document,
            &mut parsed_response,
            allow_multiple_staged_edits,
        );
        if let Some(staged_edit_candidate) = staged_edit.as_ref() {
            let coverage_ratio =
                staged_edit_coverage_ratio(staged_edit_candidate, &assembly.document.content);
            if question_requests_broad_story_edit(&question)
                && coverage_ratio < MIN_BROAD_REWRITE_COVERAGE_RATIO
                && coverage_repair_attempts < MAX_BROAD_REWRITE_COVERAGE_REPAIR_ATTEMPTS
                && can_request_model_repair(
                    pass_index,
                    repair_limit,
                    &mock_responses,
                    model_profile.as_ref(),
                )
            {
                if should_use_broad_markdown_rewrite(
                    &question,
                    sampling_mode,
                    model_profile.as_ref(),
                ) {
                    edit_repair_instruction =
                        Some(assistant_document_markdown_repair_instruction(&format!(
                            "The staged JSON edits covered only {:.0}% of the active document.",
                            coverage_ratio * 100.0
                        )));
                } else {
                    edit_repair_instruction = Some(assistant_insufficient_coverage_instruction(
                        coverage_ratio,
                        allow_multiple_staged_edits,
                        coverage_repair_attempts + 1,
                    ));
                }
                edit_repair_warning = Some(
                    "Requested broader staged edit coverage after partial broad rewrite response.",
                );
                coverage_repair_attempts += 1;
                progress.note(
                    WORKFLOW,
                    "coverage_repair",
                    "Requesting broader rewrite coverage",
                    pass_number,
                    Some(format!(
                        "Current staged edits cover {:.0}% of the active document.",
                        coverage_ratio * 100.0
                    )),
                );
                continue;
            }
        }
        if had_stage_action
            && staged_edit.is_none()
            && can_request_model_repair(
                pass_index,
                repair_limit,
                &mock_responses,
                model_profile.as_ref(),
            )
        {
            let error = parsed_response
                .errors
                .last()
                .cloned()
                .unwrap_or_else(|| "The staged edit could not be safely matched.".to_string());
            if should_use_active_document_markdown_edit(
                &question,
                sampling_mode,
                model_profile.as_ref(),
            ) {
                edit_repair_instruction = Some(assistant_document_markdown_repair_instruction(
                    &format!("The JSON staged edit could not be safely applied: {error}"),
                ));
                edit_repair_warning =
                    Some("Requested document Markdown edit after invalid diff target.");
            } else {
                edit_repair_instruction = Some(assistant_edit_repair_instruction(
                    &error,
                    allow_multiple_staged_edits,
                    question_requests_broad_story_edit(&question),
                ));
                edit_repair_warning =
                    Some("Requested corrected staged edit after invalid diff target.");
            }
            progress.note(
                WORKFLOW,
                "repair_request",
                "Requesting corrected staged diff",
                pass_number,
                Some(error),
            );
            continue;
        }
        if let Some(warning) = edit_repair_warning {
            if !parsed_response.warnings.iter().any(|existing| existing.contains(warning)) {
                parsed_response.warnings.push(warning.to_string());
            }
        }

        progress.note(
            WORKFLOW,
            "complete",
            "Assistant response ready",
            pass_number,
            Some(format!("Completed after {pass_number} model pass(es).")),
        );
        return Ok(build_chat_response(
            &question,
            assembly,
            prepared_request,
            parsed_response,
            retrieval_steps,
            staged_edit,
        ));
    }

    Err("Assistant could not complete the request after context retrieval.".to_string())
}

/// Runs the semantic broad-markdown rewrite path for document-wide assistant edits.
async fn run_semantic_broad_markdown_rewrite(
    root: &Path,
    request: AssistantChatRequest,
    question: String,
    context_limit: usize,
    model_profile: Option<&ModelProfile>,
    progress: AssistantProgressReporter,
    sampling_mode: AssistantSamplingMode,
) -> Result<AssistantChatResponse, String> {
    let mut working_request = request;
    let mut retrieval_steps = Vec::new();
    let mut model_pass_count = 0;
    let mut assembly =
        assemble_assistant_context(root, &working_request, &question, context_limit, WORKFLOW)?;

    let contract_prepared_request = build_semantic_contract_prepared_request(
        &assembly,
        build_document_catalog(&assembly.workspace),
        &question,
        &working_request.conversation_turns,
        context_limit,
        model_profile,
    );
    let contract_raw = semantic_model_response_for_step(
        &mut model_pass_count,
        model_profile,
        &contract_prepared_request,
        ChatCompletionOptions::rewrite_planning(),
        SEMANTIC_REWRITE_CONTRACT_WORKFLOW,
        "semantic_contract",
        "Preparing semantic rewrite contract",
        "Semantic rewrite contract request timed out.",
        &progress,
    )
    .await?;
    let mut contract_response =
        match parse_semantic_structured_response(&contract_raw, SEMANTIC_REWRITE_CONTRACT_WORKFLOW)
        {
            Ok(response) => response,
            Err(error) => {
                let parsed_response = semantic_broad_rewrite_error_response(
                    format!("I could not prepare a semantic rewrite contract: {error}"),
                    vec![error],
                );
                return Ok(build_chat_response(
                    &question,
                    assembly,
                    contract_prepared_request,
                    parsed_response,
                    retrieval_steps,
                    None,
                ));
            }
        };
    augment_semantic_contract_source_traces(
        &mut contract_response,
        &question,
        &assembly.document.content,
    );
    augment_semantic_contract_relationship_obligations(&mut contract_response, &question);
    let contract_block = semantic_contract_block(&contract_response);
    progress.note(
        WORKFLOW,
        "semantic_contract",
        "Semantic rewrite contract ready",
        model_pass_count,
        Some("Generated semantic contract for the broad rewrite.".to_string()),
    );

    let mut edit_repair_instruction: Option<String> = None;
    let mut edit_repair_warning: Option<&'static str> = None;

    for _ in 0..MAX_ASSISTANT_MODEL_PASSES {
        assembly =
            assemble_assistant_context(root, &working_request, &question, context_limit, WORKFLOW)?;
        let document_catalog = build_document_catalog(&assembly.workspace);
        let prepared_request = build_prepared_request(
            assembly.active_document.clone(),
            document_catalog,
            assembly.context_plan.clone(),
            assembly.context_candidates.clone(),
            &question,
            &working_request,
            context_limit,
            model_profile,
            Some(&contract_block),
            edit_repair_instruction.as_deref(),
            sampling_mode,
        );
        super::disclosure::verify_followups(
            &working_request.context_documents,
            &prepared_request.context_candidates,
        )?;
        let raw_response = semantic_model_response_for_step(
            &mut model_pass_count,
            model_profile,
            &prepared_request,
            model_profile.map(ChatCompletionOptions::broad_markdown_rewrite).unwrap_or(
                ChatCompletionOptions {
                    output_class: crate::models::context::OutputClass::Prose,
                    temperature: 0.45,
                    top_p: Some(0.85),
                    seed: None,
                    max_tokens: Some(12_288),
                    json_response: false,
                },
            ),
            WORKFLOW,
            "model_pass",
            "Generating semantic broad rewrite",
            "Assistant model request timed out.",
            &progress,
        )
        .await?;

        if assistant_response_is_single_json_payload(&raw_response) {
            let interpretation = interpret_assistant_chat_response(&raw_response)?;
            let parsed_response = interpretation.response;
            let requested_documents = checked_context_requests(&parsed_response.proposed_actions)?;
            let (retrieval_step, added_count) = apply_requested_context_documents(
                model_pass_count,
                requested_documents,
                &prepared_request.document_catalog,
                &mut working_request.context_documents,
                &assembly.active_document.story_id,
                &assembly.active_document.document_id,
            );
            if retrieval_step.is_some()
                && added_count == 0
                && super::disclosure::pinned_profile().is_some()
            {
                return Err("context_unavailable: repeated, excluded or oversized source".into());
            }
            let should_continue = added_count > 0 && model_profile.is_some();
            if let Some(mut retrieval_step) = retrieval_step {
                retrieval_step.continued = should_continue;
                retrieval_steps.push(retrieval_step);
            }
            if should_continue {
                progress.note(
                    WORKFLOW,
                    "context_request",
                    format!("Loaded {added_count} requested context document(s)"),
                    model_pass_count,
                    Some("Continuing semantic broad rewrite with requested context.".to_string()),
                );
                continue;
            }

            if model_profile.is_some() {
                edit_repair_instruction = Some(assistant_document_markdown_repair_instruction(
                    "The response was JSON without a usable context request or complete revised Markdown.",
                ));
                edit_repair_warning =
                    Some("Requested broad Markdown rewrite after JSON-only semantic response.");
                continue;
            }

            let parsed_response = semantic_broad_rewrite_error_response(
                "I could not stage the semantic rewrite because the model did not return a complete revised Markdown document.",
                vec![
                    "Semantic broad rewrite response was JSON without a usable context request."
                        .to_string(),
                ],
            );
            return Ok(build_chat_response(
                &question,
                assembly,
                prepared_request,
                parsed_response,
                retrieval_steps,
                None,
            ));
        }

        let (mut parsed_response, staged_edit) = match broad_markdown_rewrite_from_response(
            &assembly.document,
            &raw_response,
            &question,
        ) {
            Ok(result) => result,
            Err(error) if model_profile.is_some() => {
                edit_repair_instruction =
                    Some(assistant_document_markdown_repair_instruction(&error));
                edit_repair_warning =
                    Some("Requested broad Markdown rewrite repair after invalid output.");
                continue;
            }
            Err(error) => {
                let parsed_response = semantic_broad_rewrite_error_response(
                    format!("I could not stage that rewrite: {error}"),
                    vec![error],
                );
                return Ok(build_chat_response(
                    &question,
                    assembly,
                    prepared_request,
                    parsed_response,
                    retrieval_steps,
                    None,
                ));
            }
        };
        // A name, keyword or dialogue count cannot tell us the author's intent. Keep
        // every observation local and preserve the first structurally complete draft.
        let validation_concerns = [
            semantic_source_trace_failure(&contract_response, &staged_edit.replacement_text),
            semantic_relationship_obligation_failure(&question, &staged_edit.replacement_text),
            semantic_relationship_trace_failure(&question, &staged_edit.replacement_text),
            static_quality_validation_failure(
                &assembly.document.content,
                &staged_edit.replacement_text,
                &question,
            ),
            polish_note(&assembly.document.content, &staged_edit.replacement_text, &question),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
        if let Some(warning) = edit_repair_warning {
            parsed_response.warnings.push(warning.to_string());
        }
        append_review_required_warnings(&mut parsed_response, &validation_concerns);
        parsed_response.metadata = serde_json::json!({
            "summary": "Semantic broad Markdown rewrite staged",
            "review_required": !validation_concerns.is_empty(),
            "validation_concerns": validation_concerns,
            "semantic_contract": contract_response.metadata,
        });
        progress.note(
            WORKFLOW,
            "complete",
            "Semantic broad rewrite ready",
            model_pass_count,
            Some(format!(
                "Completed after {model_pass_count} semantic model pass(es); local validation applied."
            )),
        );
        return Ok(build_chat_response(
            &question,
            assembly,
            prepared_request,
            parsed_response,
            retrieval_steps,
            Some(staged_edit),
        ));
    }

    Err("Assistant could not complete the semantic broad rewrite.".to_string())
}

/// Requests one semantic rewrite step from either mock responses or the live model.
#[allow(clippy::too_many_arguments)]
async fn semantic_model_response_for_step(
    model_pass_count: &mut usize,
    model_profile: Option<&ModelProfile>,
    prepared_request: &AssistantPreparedRequest,
    options: ChatCompletionOptions,
    workflow: &str,
    task: &str,
    label: &str,
    timeout_message: &str,
    progress: &AssistantProgressReporter,
) -> Result<String, String> {
    *model_pass_count += 1;
    let pass_number = *model_pass_count;
    let progress_task = progress.start_task(
        workflow,
        task,
        format!("{label} pass {pass_number}"),
        pass_number,
        None,
    );
    super::operations::checkpoint()?;
    let Some(profile) = model_profile else {
        let error = "A model profile is required for semantic broad rewrites.".to_string();
        progress_task.fail(error.clone());
        return Err(error);
    };

    match super::model_client::phase(
        task,
        None,
        send_chat_completion_with_options_and_timeout_detailed(
            profile,
            &prepared_request.messages,
            options,
            Duration::from_secs(ASSISTANT_BROAD_REWRITE_TIMEOUT_SECS),
            timeout_message,
        ),
    )
    .await
    {
        Ok(response) => {
            progress_task
                .complete(assistant_transport_detail(&response.transport, &response.diagnostics));
            Ok(response.content)
        }
        Err(error) => {
            progress_task.fail(error.clone());
            Err(error)
        }
    }
}

/// Implements the assistant model profile for request operation for Assistant chat.
fn assistant_model_profile_for_request(
    request: &AssistantChatRequest,
    has_mock_response: bool,
) -> Result<Option<ModelProfile>, String> {
    if let Some(pinned) = super::model_client::pinned_profile() {
        return Ok(Some(pinned));
    }
    if let Some(profile_id) = request
        .model_profile_id
        .as_deref()
        .map(str::trim)
        .filter(|profile_id| !profile_id.is_empty())
    {
        return Ok(Some(model_profile_by_id(profile_id)?));
    }
    if has_mock_response {
        return Ok(None);
    }
    active_model_profile()
}

/// Implements the parse assistant chat response operation for Assistant chat.
pub fn parse_assistant_chat_response(raw: &str) -> Result<StructuredResponse, String> {
    interpret_assistant_chat_response(raw).map(|interpretation| interpretation.response)
}

/// Implements the interpret assistant chat response operation for Assistant chat.
pub fn interpret_assistant_chat_response(
    raw: &str,
) -> Result<StructuredResponseInterpretResult, String> {
    interpret_structured_response(StructuredResponseInterpretRequest {
        workflow: WORKFLOW.to_string(),
        raw_response: raw.to_string(),
    })
}

/// Implements the assistant strict schema error operation for Assistant chat.
fn assistant_strict_schema_error(
    raw: &str,
    interpretation: &StructuredResponseInterpretResult,
) -> Option<String> {
    if !assistant_response_is_single_json_payload(raw) {
        return Some(
            "response must be a single JSON object or a single Markdown-fenced JSON object with no surrounding prose"
                .to_string(),
        );
    }
    if interpretation.recovered {
        let notes = if interpretation.recovery_notes.is_empty() {
            "the response required schema recovery".to_string()
        } else {
            interpretation.recovery_notes.join("; ")
        };
        return Some(notes);
    }
    if interpretation.response.workflow != WORKFLOW {
        return Some(format!(
            "workflow must be `{WORKFLOW}`, got `{}`",
            interpretation.response.workflow
        ));
    }
    if interpretation.response.status.trim().is_empty() {
        return Some("status must be a non-empty string".to_string());
    }
    if !interpretation.response.metadata.is_object() {
        return Some("metadata must be an object".to_string());
    }
    None
}

/// Implements the assistant response is single json payload operation for Assistant chat.
fn assistant_response_is_single_json_payload(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.starts_with('{') && trimmed.ends_with('}') {
        return true;
    }
    let Some(stripped) = trimmed.strip_prefix("```") else {
        return false;
    };
    let Some(stripped) = stripped.strip_suffix("```") else {
        return false;
    };
    let mut lines = stripped.trim().lines();
    let first_line = lines.next().unwrap_or_default().trim();
    let body = if first_line.eq_ignore_ascii_case("json") || first_line.is_empty() {
        lines.collect::<Vec<_>>().join("\n")
    } else {
        stripped.trim().to_string()
    };
    let body = body.trim();
    body.starts_with('{') && body.ends_with('}')
}

/// Render direct chat locally from the frozen preview. This deliberately shares both
/// production renderers, including the contract-first path for a broad direct rewrite.
pub(super) fn preview_first_request(
    request: &mut AssistantChatRequest,
    workspace: ProjectWorkspace,
    catalog: &[AssistantAvailableDocument],
    candidates: &[ContextEntryCandidate],
    profile: &ModelProfile,
) -> Result<(AssistantPreparedRequest, usize), String> {
    let question =
        required_text(&request.question, "Ask a question before sending it to the assistant.")?;
    let mode = creative::prepare(request)?;
    let loaded = request.loaded_document.as_ref().ok_or("target_required")?;
    let document = super::context_assembly::loaded_document_content(request, loaded)?;
    let limit = profile.context_limit;
    let assembly = super::context_assembly::assemble_frozen(
        workspace, request, document, candidates, limit, WORKFLOW,
    );
    let contract = if should_use_semantic_broad_markdown_rewrite(&question, mode, Some(profile)) {
        let first = build_semantic_contract_prepared_request(
            &assembly,
            catalog.to_vec(),
            &question,
            &request.conversation_turns,
            limit,
            Some(profile),
        );
        if first.context_plan.budget.as_ref().is_some_and(|plan| plan.shortfall > 0) {
            return Ok((first, 0));
        }
        Some(first)
    } else {
        None
    };
    // A direct rewrite must be able to render its mandatory second prompt even
    // before adding the model's variable contract. Never spend a first call when
    // the fixed instructions and required sources alone make that impossible.
    let draft = build_prepared_request(
        assembly.active_document,
        catalog.to_vec(),
        assembly.context_plan,
        assembly.context_candidates,
        &question,
        request,
        limit,
        Some(profile),
        None,
        None,
        mode,
    );
    if let Some(first) = contract {
        let lower_bound = draft.context_plan.budget.as_ref().ok_or("budget_exceeded")?;
        Ok((first, lower_bound.shortfall))
    } else {
        Ok((draft, 0))
    }
}

/// Implements the build prepared request operation for Assistant chat.
fn build_prepared_request(
    active_document: AssistantActiveDocument,
    document_catalog: Vec<AssistantAvailableDocument>,
    mut context_plan: ContextAssemblyPlan,
    mut context_candidates: Vec<ContextEntryCandidate>,
    question: &str,
    request: &AssistantChatRequest,
    context_limit: usize,
    model_profile: Option<&ModelProfile>,
    semantic_contract: Option<&str>,
    edit_repair_instruction: Option<&str>,
    sampling_mode: AssistantSamplingMode,
) -> AssistantPreparedRequest {
    let instruction_pack = instruction_pack_for_workflow(WORKFLOW)
        .expect("assistant chat instruction pack must exist");
    let catalog_block = document_catalog_block(&document_catalog);
    let brief = creative::brief(request);
    let render = |context_block: &str| {
        if sampling_mode == AssistantSamplingMode::Advice {
            let mut advice = format!(
                "Question:\n{question}\n\n{}{}\n\nApproved document excerpt:\n{}\n\nApproved evidence:\n{}",
                creative::advice_task(request), brief, active_document.excerpt, context_block,
            );
            creative::append_guidance(&mut advice);
            return advice;
        }
        let mut user_content = format!(
        "Question:\n{question}\n\nAssistant mode:\n{}\n\nEdit action policy:\n{}\n\nActive document title:\n{}\n\nActive document text (edit ranges count only this text):\n{}\n\nContext candidates:\n{}\n\nAvailable project documents:\n{}",
        sampling_mode.label(),
        sampling_mode.edit_action_policy(),
        active_document.title,
        active_document.excerpt,
        context_block,
        if catalog_block.is_empty() { "None" } else { &catalog_block }
    );
        if sampling_mode == AssistantSamplingMode::Drafting
            && question_requests_document_edit(question)
        {
            user_content.push_str("\n\nActive document edit scope:\n");
            user_content.push_str(
            "This normal Assistant drafting-mode edit request is scoped to the full active document. Inspect the entire active document and decide which passages need changes. Do not treat the opening, first scene, or first matching passage as representative of the whole document.",
        );
            user_content.push_str(
            " Return a complete revised Markdown document when the requested edit should be applied across the active document. Use assistant_chat JSON only for context requests, clarifying questions, or narrow staged edits where complete-document replacement would be disproportionate. The model decides which parts of the full active document need edits; the app does not pre-limit the edit to a local span.",
        );
        }
        if sampling_mode == AssistantSamplingMode::Drafting
            && question_requests_polish_edit(question)
        {
            user_content.push_str("\n\nConservative polish requirements:\n");
            user_content.push_str(
            "Preserve the author's voice, cadence, tense, POV, story events, paragraph boundaries, paragraph order, standalone beat lines, Markdown structure, and existing formatting while performing a real editorial pass across the whole active document. Improve clarity, rhythm, grammar, repetition, continuity, or awkward phrasing wherever the edit is genuinely better in the beginning, middle, and end.",
        );
            user_content.push_str(
            " On a long document, changing only one or two incidental phrases is incomplete unless the prose is already publication-clean. Prefer small local fixes over wholesale style replacement. Do not perform thesaurus substitution. Avoid inflated diction, formal/corporate wording, ornamental synonyms, unnecessary intensifiers, tense drift, and added Markdown emphasis. Leaving an already-good sentence unchanged is correct; skipping the rest of the document is not.",
        );
            user_content.push_str(
            " Preserve unusual phrasing, repeated motifs, identity/personhood wording, pronoun concepts, and concept words unless they are clearly erroneous in context; do not remove, quote-wrap, synonym-replace, merge adjacent paragraphs, or delete short beat paragraphs merely because they look unconventional.",
        );
        }
        if request.creative.is_none() && question_requests_broad_story_edit(question) {
            let story_function_ledger = story_function_ledger_block(&active_document.excerpt);
            user_content.push_str("\n\nMajor rewrite coverage requirement:\n");
            user_content.push_str(
            "This request appears to change the story premise or chapter structure. Do not return only representative examples or a few isolated tweaks. The final broad rewrite response must be one complete revised Markdown document that applies the requested edit throughout the active manuscript.",
        );
            user_content.push_str(
            " Rewrite or remove active-document facts, character appearances, relationships, dialogue, motivations, and scene beats that contradict the requested edit. Do not keep an incompatible old-canon scene and merely add explanatory wording around it.",
        );
            user_content.push_str(
            " Preserve compatible scene purpose, plot pressure, and emotional consequences, but reassign, polish, or rebuild them as needed so the revised manuscript consistently satisfies the request from beginning to end.",
        );
            user_content.push_str(
            " Return plain Markdown for the final revised document. Use assistant_chat JSON only if you need to request specific context documents before writing the revision.",
        );
            user_content.push_str("\n\nOriginal story function ledger:\n");
            user_content.push_str(&story_function_ledger);
            user_content.push_str(
            "\nUse this ledger as a preservation checklist. The revised manuscript may transform each section, but it must preserve or replace compatible setup, conflict, reversal, relationship beat, payoff, dialogue function, and ending function unless the writer explicitly asked to remove or condense them.",
        );
        }
        if let Some(contract) =
            semantic_contract.map(str::trim).filter(|contract| !contract.is_empty())
        {
            user_content.push_str("\n\nSemantic rewrite contract:\n");
            user_content.push_str(contract);
            user_content.push_str("\n\nIf the semantic rewrite contract lists source elements requiring trace, the final manuscript must visibly include each exact listed source element as a compatible trace of the requested new premise. Do not make those source elements independent actors if the contract forbids that, and do not replace them with unrelated generic categories.");
        }
        if let Some(instruction) = edit_repair_instruction {
            user_content.push_str("\n\nCorrection required:\n");
            user_content.push_str(instruction);
        }
        if request.creative.is_some() {
            user_content.push_str("\n\nRevise the active document according to the brief. Propose an exact, reviewable edit. Respect constraints on characters and events. Treat any reused idea as provisional.");
            user_content.push_str(&brief);
        }
        creative::append_guidance(&mut user_content);
        user_content
    };
    let mut messages = vec![AssistantModelMessage {
        role: "system".to_string(),
        content: if sampling_mode == AssistantSamplingMode::Advice {
            creative::ADVICE_SYSTEM.to_owned()
        } else if document_catalog.is_empty() {
            format!("{}\n\nNo document retrieval is available for this request. Do not request more documents. Use only the supplied material.", instruction_pack.system_prompt)
        } else {
            instruction_pack.system_prompt
        },
    }];
    messages.extend(selected_conversation_messages(&request.conversation_turns, context_limit));
    let options =
        model_profile.map(|p| assistant_chat_completion_options(p, sampling_mode, question));
    let class = options.map_or(crate::models::context::OutputClass::Chat, |o| o.output_class);
    super::budget::fit_rendered(
        &mut context_plan,
        &mut messages,
        &mut context_candidates,
        class,
        options.and_then(|o| o.max_tokens),
        render,
    );

    AssistantPreparedRequest {
        workflow: WORKFLOW.to_string(),
        instruction_template_id: instruction_pack.template.id,
        model_profile_id: model_profile.map(|profile| profile.id.clone()),
        model_profile_name: model_profile.map(|profile| profile.name.clone()),
        model_name: model_profile.map(|profile| profile.model_name.clone()),
        active_document,
        document_catalog,
        context_plan,
        context_candidates,
        messages,
    }
}

/// Implements the build semantic contract prepared request operation for Assistant chat.
fn build_semantic_contract_prepared_request(
    assembly: &AssistantContextAssembly,
    document_catalog: Vec<AssistantAvailableDocument>,
    question: &str,
    conversation_turns: &[AssistantConversationTurn],
    context_limit: usize,
    model_profile: Option<&ModelProfile>,
) -> AssistantPreparedRequest {
    let mut candidates = assembly.context_candidates.clone();
    let catalog_block = document_catalog_block(&document_catalog);
    let story_function_ledger = story_function_ledger_block(&assembly.document.content);
    let render = |context_block: &str| {
        let mut content = format!(
        "Question:\n{question}\n\nActive document title:\n{}\n\nComplete active document text:\n{}\n\nOriginal story function ledger:\n{}\n\nContext candidates:\n{}\n\nAvailable project documents:\n{}",
        assembly.active_document.title,
        assembly.document.content,
        story_function_ledger,
        context_block,
        if catalog_block.is_empty() { "None" } else { &catalog_block },
    );
        creative::append_guidance(&mut content);
        content
    };
    let mut messages = vec![AssistantModelMessage {
        role: "system".to_string(),
        content: SEMANTIC_REWRITE_CONTRACT_PROMPT.trim().to_string(),
    }];
    messages.extend(selected_conversation_messages(conversation_turns, context_limit));
    let mut context_plan = assembly.context_plan.clone();
    context_plan.workflow = SEMANTIC_REWRITE_CONTRACT_WORKFLOW.to_string();
    super::budget::fit_rendered(
        &mut context_plan,
        &mut messages,
        &mut candidates,
        crate::models::context::OutputClass::Analysis,
        ChatCompletionOptions::rewrite_planning().max_tokens,
        render,
    );

    AssistantPreparedRequest {
        workflow: SEMANTIC_REWRITE_CONTRACT_WORKFLOW.to_string(),
        instruction_template_id: "assistant-rewrite-semantic-contract-v1".to_string(),
        model_profile_id: model_profile.map(|profile| profile.id.clone()),
        model_profile_name: model_profile.map(|profile| profile.name.clone()),
        model_name: model_profile.map(|profile| profile.model_name.clone()),
        active_document: assembly.active_document.clone(),
        document_catalog,
        context_plan,
        context_candidates: candidates,
        messages,
    }
}

/// Implements the parse semantic structured response operation for Assistant chat.
fn parse_semantic_structured_response(
    raw: &str,
    expected_workflow: &str,
) -> Result<StructuredResponse, String> {
    if !assistant_response_is_single_json_payload(raw) {
        return Err(
            "response must be one JSON object with no prose, Markdown body, or extra commentary"
                .to_string(),
        );
    }
    let interpretation = interpret_structured_response(StructuredResponseInterpretRequest {
        workflow: expected_workflow.to_string(),
        raw_response: raw.to_string(),
    })?;
    let response = interpretation.response;
    if interpretation.safe_failure {
        let notes = if interpretation.recovery_notes.is_empty() {
            "response could not be interpreted safely".to_string()
        } else {
            interpretation.recovery_notes.join("; ")
        };
        return Err(notes);
    }
    if response.workflow != expected_workflow {
        return Err(format!("workflow must be `{expected_workflow}`, got `{}`", response.workflow));
    }
    if !response.metadata.is_object() {
        return Err("metadata must be an object".to_string());
    }
    if response.status.trim().is_empty() {
        return Err("status must be a non-empty string".to_string());
    }
    if expected_workflow == SEMANTIC_REWRITE_CONTRACT_WORKFLOW
        && !response.status.eq_ignore_ascii_case("success")
    {
        return Err(format!("semantic contract status must be success, got `{}`", response.status));
    }
    if !response.errors.is_empty() {
        return Err(response.errors.join("; "));
    }
    Ok(response)
}

/// Render the accepted planning constraints for subsequent rewrite phases.
pub(crate) fn semantic_contract_block(response: &StructuredResponse) -> String {
    let metadata = &response.metadata;
    let mut rows = Vec::new();
    push_optional_contract_row(
        &mut rows,
        "Requested change",
        string_field(
            metadata,
            &["requested_change", "requestedChange", "request_summary", "requestSummary"],
        ),
    );
    push_optional_contract_row(
        &mut rows,
        "Revision brief",
        string_field(
            metadata,
            &["revision_brief", "revisionBrief", "premise_summary", "premiseSummary"],
        ),
    );
    push_contract_array_row(
        &mut rows,
        "New premise requirements",
        metadata,
        &[
            "new_premise_requirements",
            "newPremiseRequirements",
            "required_truths_after_rewrite",
            "requiredTruthsAfterRewrite",
        ],
    );
    push_contract_array_row(
        &mut rows,
        "Invalidated old facts",
        metadata,
        &["invalidated_old_facts", "invalidatedOldFacts", "obsolete_facts", "obsoleteFacts"],
    );
    push_contract_array_row(
        &mut rows,
        "Required transformations",
        metadata,
        &["required_transformations", "requiredTransformations", "transformations"],
    );
    push_contract_array_row(
        &mut rows,
        "Scene functions to preserve",
        metadata,
        &[
            "scene_functions_to_preserve",
            "sceneFunctionsToPreserve",
            "story_functions_to_preserve",
            "storyFunctionsToPreserve",
        ],
    );
    push_contract_array_row(
        &mut rows,
        "Relationship obligations",
        metadata,
        &[
            "relationship_obligations",
            "relationshipObligations",
            "source_relationships",
            "sourceRelationships",
            "required_relationships",
            "requiredRelationships",
        ],
    );
    push_contract_array_row(
        &mut rows,
        "Source elements requiring trace",
        metadata,
        &[
            "source_elements_requiring_trace",
            "sourceElementsRequiringTrace",
            "source_element_traces",
            "sourceElementTraces",
            "required_source_traces",
            "requiredSourceTraces",
        ],
    );
    push_contract_array_row(
        &mut rows,
        "Forbidden reinterpretations",
        metadata,
        &[
            "forbidden_reinterpretations",
            "forbiddenReinterpretations",
            "invalid_reinterpretations",
            "invalidReinterpretations",
        ],
    );
    push_contract_array_row(
        &mut rows,
        "Shallow failure modes",
        metadata,
        &["shallow_failure_modes", "shallowFailureModes", "failure_modes", "failureModes"],
    );
    push_contract_array_row(
        &mut rows,
        "Validation checks",
        metadata,
        &["validation_checks", "validationChecks", "must_pass_checks", "mustPassChecks"],
    );

    if rows.is_empty() {
        let fallback = response.user_visible_text.trim();
        if fallback.is_empty() {
            "Semantic rewrite contract:\n- Revise the full active document so the user's requested premise is true throughout the manuscript.".to_string()
        } else {
            format!("Semantic rewrite contract:\n- {fallback}")
        }
    } else {
        format!("Semantic rewrite contract:\n{}", rows.join("\n"))
    }
}

/// Implements the push optional contract row operation for Assistant chat.
fn push_optional_contract_row(rows: &mut Vec<String>, label: &str, value: Option<String>) {
    if let Some(value) =
        value.map(|value| value.trim().to_string()).filter(|value| !value.is_empty())
    {
        rows.push(format!("- {label}: {value}"));
    }
}

/// Implements the push contract array row operation for Assistant chat.
fn push_contract_array_row(rows: &mut Vec<String>, label: &str, metadata: &Value, fields: &[&str]) {
    let values = array_field_strings(metadata, fields);
    if !values.is_empty() {
        rows.push(format!("- {label}: {}", values.join("; ")));
    }
}

/// Implements the augment semantic contract source traces operation for Assistant chat.
fn augment_semantic_contract_source_traces(
    response: &mut StructuredResponse,
    question: &str,
    active_document: &str,
) {
    let inferred = infer_required_source_traces_from_question(question, active_document);
    if inferred.is_empty() {
        return;
    }
    let existing = array_field_strings(
        &response.metadata,
        &[
            "source_elements_requiring_trace",
            "sourceElementsRequiringTrace",
            "source_element_traces",
            "sourceElementTraces",
            "required_source_traces",
            "requiredSourceTraces",
        ],
    );
    let mut merged = existing;
    for trace in inferred {
        if !merged.iter().any(|existing| existing.eq_ignore_ascii_case(&trace)) {
            merged.push(trace);
        }
    }
    if let Some(metadata) = response.metadata.as_object_mut() {
        metadata.insert(
            "source_elements_requiring_trace".to_string(),
            Value::Array(merged.into_iter().map(Value::String).collect()),
        );
    }
}

/// Implements the augment semantic contract relationship obligations operation for Assistant
/// chat.
fn augment_semantic_contract_relationship_obligations(
    response: &mut StructuredResponse,
    question: &str,
) {
    let inferred = infer_relationship_obligations_from_question(question)
        .into_iter()
        .map(|obligation| obligation.summary())
        .collect::<Vec<_>>();
    if inferred.is_empty() {
        return;
    }
    let existing = array_field_strings(
        &response.metadata,
        &[
            "relationship_obligations",
            "relationshipObligations",
            "source_relationships",
            "sourceRelationships",
            "required_relationships",
            "requiredRelationships",
        ],
    );
    let mut merged = existing;
    for obligation in inferred {
        if !merged.iter().any(|existing| existing.eq_ignore_ascii_case(&obligation)) {
            merged.push(obligation);
        }
    }
    if let Some(metadata) = response.metadata.as_object_mut() {
        metadata.insert(
            "relationship_obligations".to_string(),
            Value::Array(merged.into_iter().map(Value::String).collect()),
        );
    }
}

/// Implements the infer required source traces from question operation for Assistant chat.
fn infer_required_source_traces_from_question(
    question: &str,
    active_document: &str,
) -> Vec<String> {
    let normalized = question.to_ascii_lowercase();
    let mut traces = Vec::new();
    for marker in [" between ", " from "] {
        let mut search_from = 0;
        while let Some(relative_index) = normalized[search_from..].find(marker) {
            let start = search_from + relative_index + marker.len();
            let segment = source_trace_segment(&question[start..]);
            for term in extract_capitalized_terms(segment) {
                if active_document.contains(&term)
                    && !traces.iter().any(|existing: &String| existing.eq_ignore_ascii_case(&term))
                {
                    traces.push(term);
                }
            }
            search_from = start + segment.len();
            if search_from >= question.len() {
                break;
            }
        }
    }
    traces
}

/// Carries Relationship Obligation data across the Assistant chat backend boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
struct RelationshipObligation {
    terms: Vec<String>,
    descriptor: String,
}

/// Formats relationship obligations inferred from assistant questions.
impl RelationshipObligation {
    /// Describes the required relationship evidence in validation messages.
    fn summary(&self) -> String {
        format!("{}: {}", self.terms.join(" + "), self.descriptor)
    }
}

/// Implements the infer relationship obligations from question operation for Assistant chat.
fn infer_relationship_obligations_from_question(question: &str) -> Vec<RelationshipObligation> {
    let mut obligations = Vec::new();
    for segment in sentence_segments(question) {
        let descriptors = relationship_descriptors_in_text(segment);
        if descriptors.is_empty() {
            continue;
        }
        for descriptor in descriptors {
            let marker_terms = terms_after_relationship_marker(segment, descriptor.marker);
            let terms = if marker_terms.len() >= 2 {
                marker_terms
            } else {
                extract_capitalized_terms(segment)
            };
            if terms.len() < 2 {
                continue;
            }
            let obligation =
                RelationshipObligation { terms: terms.clone(), descriptor: descriptor.descriptor };
            if !obligations.iter().any(|existing: &RelationshipObligation| {
                existing.descriptor.eq_ignore_ascii_case(&obligation.descriptor)
                    && existing.terms == obligation.terms
            }) {
                obligations.push(obligation);
            }
        }
    }
    obligations
}

/// Carries Relationship Descriptor Match data across the Assistant chat backend boundary.
struct RelationshipDescriptorMatch {
    marker: &'static str,
    descriptor: String,
}

/// Implements the sentence segments operation for Assistant chat.
fn sentence_segments(text: &str) -> Vec<&str> {
    text.split(|character| matches!(character, '.' | '?' | '!' | ';' | '\n'))
        .map(str::trim)
        .filter(|segment| !segment.is_empty())
        .collect()
}

/// Implements the relationship descriptors in text operation for Assistant chat.
fn relationship_descriptors_in_text(text: &str) -> Vec<RelationshipDescriptorMatch> {
    let normalized = text.to_lowercase();
    let mut descriptors = Vec::new();
    for (marker, descriptor) in [
        ("couple", "couple"),
        ("partners", "partners"),
        ("partner", "partners"),
        ("spouses", "spouses"),
        ("spouse", "spouses"),
        ("married", "married"),
        ("siblings", "siblings"),
        ("sibling", "siblings"),
        ("sisters", "siblings"),
        ("brothers", "siblings"),
        ("family", "family"),
        ("relatives", "family"),
        ("rivals", "rivals"),
        ("rival", "rivals"),
        ("enemies", "enemies"),
        ("enemy", "enemies"),
        ("allies", "allies"),
        ("ally", "allies"),
        ("friends", "friends"),
        ("friend", "friends"),
        ("mentor", "mentor/student"),
        ("student", "mentor/student"),
        ("teacher", "mentor/student"),
        ("guardian", "guardian/ward"),
        ("ward", "guardian/ward"),
        ("creator", "creator/creation"),
        ("creation", "creator/creation"),
        ("owner", "owner/property"),
        ("owned", "owner/property"),
        ("member", "institution/member"),
        ("institution", "institution/member"),
        ("faction", "faction/place"),
        ("guild", "faction/place"),
        ("located", "object/location"),
        ("location", "object/location"),
    ] {
        if normalized_contains_word(&normalized, marker)
            && !descriptors
                .iter()
                .any(|existing: &RelationshipDescriptorMatch| existing.descriptor == descriptor)
        {
            descriptors
                .push(RelationshipDescriptorMatch { marker, descriptor: descriptor.to_string() });
        }
    }
    descriptors
}

/// Implements the terms after relationship marker operation for Assistant chat.
fn terms_after_relationship_marker(segment: &str, marker: &str) -> Vec<String> {
    let Some(index) = find_ascii_case_insensitive(segment, marker) else {
        return Vec::new();
    };
    let start = index + marker.len();
    let after_marker = segment.get(start..).unwrap_or_default();
    extract_capitalized_terms(after_marker)
}

/// Implements the find ascii case insensitive operation for Assistant chat.
fn find_ascii_case_insensitive(haystack: &str, needle: &str) -> Option<usize> {
    haystack
        .as_bytes()
        .windows(needle.len())
        .position(|window| window.eq_ignore_ascii_case(needle.as_bytes()))
}

/// Implements the normalized contains word operation for Assistant chat.
fn normalized_contains_word(normalized: &str, word: &str) -> bool {
    normalized
        .split(|character: char| !character.is_ascii_alphanumeric())
        .any(|token| token == word)
}

/// Implements the source trace segment operation for Assistant chat.
fn source_trace_segment(text: &str) -> &str {
    let end = text
        .char_indices()
        .find_map(|(index, character)| {
            if matches!(character, '.' | '?' | '!' | ';' | ':' | '\n') {
                Some(index)
            } else {
                None
            }
        })
        .unwrap_or(text.len());
    &text[..end]
}

/// Implements the extract capitalized terms operation for Assistant chat.
fn extract_capitalized_terms(text: &str) -> Vec<String> {
    let mut terms = Vec::new();
    let mut current = Vec::new();
    for token in text.split_whitespace() {
        let cleaned = token
            .trim_matches(|character: char| {
                !(character.is_ascii_alphanumeric() || character == '\'' || character == '-')
            })
            .trim();
        if cleaned.is_empty() {
            continue;
        }
        if cleaned.chars().next().is_some_and(|character| character.is_ascii_uppercase()) {
            current.push(cleaned.to_string());
            continue;
        }
        if !current.is_empty() {
            terms.push(current.join(" "));
            current.clear();
        }
    }
    if !current.is_empty() {
        terms.push(current.join(" "));
    }
    terms
}

/// Implements the semantic source trace failure operation for Assistant chat.
fn semantic_source_trace_failure(
    contract_response: &StructuredResponse,
    replacement: &str,
) -> Option<String> {
    let required_traces = array_field_strings(
        &contract_response.metadata,
        &[
            "source_elements_requiring_trace",
            "sourceElementsRequiringTrace",
            "source_element_traces",
            "sourceElementTraces",
            "required_source_traces",
            "requiredSourceTraces",
        ],
    );
    if required_traces.is_empty() {
        return None;
    }

    let missing = required_traces
        .iter()
        .filter(|trace| !contains_case_insensitive_phrase(replacement, trace))
        .cloned()
        .collect::<Vec<_>>();
    if missing.is_empty() {
        return None;
    }

    Some(format!(
        "The proposed rewrite does not mention {} by name. Check whether the intended connection still comes through.",
        missing.join(", ")
    ))
}

/// Implements the semantic relationship obligation failure operation for Assistant chat.
fn semantic_relationship_obligation_failure(question: &str, replacement: &str) -> Option<String> {
    let obligations = infer_relationship_obligations_from_question(question);
    if obligations.is_empty() {
        return None;
    }
    let normalized_replacement = replacement.to_lowercase();
    let contradiction = relationship_contradiction_marker(&normalized_replacement)?;
    let failed = obligations.into_iter().find(|obligation| {
        obligation.terms.iter().all(|term| contains_case_insensitive_phrase(replacement, term))
    })?;

    Some(format!(
        "Your request described {} as `{}`. The phrase `{}` in the draft may conflict with that relationship.",
        failed.terms.join(" + "),
        failed.descriptor,
        contradiction,
    ))
}

/// Implements the semantic relationship trace failure operation for Assistant chat.
fn semantic_relationship_trace_failure(question: &str, replacement: &str) -> Option<String> {
    let obligations = infer_relationship_obligations_from_question(question);
    if obligations.is_empty() {
        return None;
    }
    let normalized_replacement = replacement.to_lowercase();
    let failed = obligations.into_iter().find(|obligation| {
        obligation.terms.iter().all(|term| contains_case_insensitive_phrase(replacement, term))
            && !relationship_trace_evidence_present(&normalized_replacement, &obligation.descriptor)
    })?;

    Some(format!(
        "Your request described {} as `{}`. The draft names both, though I found no matching relationship terms.",
        failed.terms.join(" + "),
        failed.descriptor,
    ))
}

/// Implements the relationship trace evidence present operation for Assistant chat.
fn relationship_trace_evidence_present(normalized_text: &str, descriptor: &str) -> bool {
    let markers: &[&str] = match descriptor {
        "couple" => &[
            "couple",
            "lovers",
            "romance",
            "romantic",
            "loved each other",
            "love between",
            "love for each other",
            "girlfriend",
            "boyfriend",
            "beloved",
            "sweetheart",
            "partners",
            "partnership",
            "spouses",
            "married",
            "vow",
            "vows",
            "intimacy",
        ],
        "partners" => &[
            "partners",
            "partner",
            "partnership",
            "paired",
            "worked together",
            "trusted each other",
            "shared trust",
            "shared work",
            "joint",
            "together",
        ],
        "spouses" | "married" => &[
            "spouse", "spouses", "married", "marriage", "wife", "wives", "husband", "husbands",
            "wedding", "vow", "vows", "wed",
        ],
        "siblings" => {
            &["sibling", "siblings", "sister", "sisters", "brother", "brothers", "family", "kin"]
        }
        "family" => &["family", "relative", "relatives", "kin", "kinship"],
        "rivals" => &["rival", "rivals", "rivalry", "competed", "competition"],
        "enemies" => &["enemy", "enemies", "enmity", "hostility", "foe", "opposed"],
        "allies" => &["ally", "allies", "alliance", "aligned", "side by side"],
        "friends" => &["friend", "friends", "friendship", "companions", "trusted each other"],
        "mentor/student" => {
            &["mentor", "student", "teacher", "taught", "lesson", "apprentice", "pupil"]
        }
        "guardian/ward" => &["guardian", "ward", "protected", "protection", "care"],
        "creator/creation" => &["creator", "creation", "made", "built", "crafted", "created"],
        "owner/property" => &["owner", "owned", "belonged", "property", "possession"],
        "institution/member" => &["member", "institution", "belonged to", "served", "rank"],
        "faction/place" => &["faction", "guild", "territory", "home", "base", "stronghold"],
        "object/location" => &["located", "location", "site", "place", "held", "housed"],
        _ => &["relationship", "connected", "bond", "tie", "history", "shared"],
    };
    markers.iter().any(|marker| normalized_text.contains(marker))
}

/// Implements the relationship contradiction marker operation for Assistant chat.
fn relationship_contradiction_marker(normalized_text: &str) -> Option<&'static str> {
    [
        "never known each other",
        "never knew each other",
        "had never known each other",
        "had never met",
        "never met",
        "did not know each other",
        "didn't know each other",
        "do not know each other",
        "don't know each other",
        "were strangers",
        "as strangers",
        "unrelated to each other",
        "unconnected to each other",
        "not a couple",
        "never a couple",
        "not partners",
        "never partners",
        "not spouses",
        "not siblings",
        "not family",
        "not allies",
        "not rivals",
        "not enemies",
        "no relationship",
    ]
    .into_iter()
    .find(|marker| normalized_text.contains(marker))
}

/// Implements the contains case insensitive phrase operation for Assistant chat.
fn contains_case_insensitive_phrase(haystack: &str, needle: &str) -> bool {
    let needle = needle.trim();
    if needle.is_empty() {
        return true;
    }
    haystack.to_lowercase().contains(&needle.to_lowercase())
}

/// Give authors observable counts and textual clues without judging the quality of a story.
fn static_quality_validation_failure(
    original: &str,
    replacement: &str,
    question: &str,
) -> Option<String> {
    let mut issues = Vec::new();
    let quote_count = likely_dialogue_quote_count(replacement);
    if quote_count % 2 != 0 {
        issues.push(
            "The revised manuscript appears to have unbalanced dialogue quotation marks."
                .to_string(),
        );
    }

    let original_word_count = manuscript_word_count(original);
    let replacement_word_count = manuscript_word_count(replacement);
    if original_word_count >= MIN_BROAD_REWRITE_QUALITY_WORDS
        && replacement_word_count * 100
            < original_word_count * MIN_BROAD_REWRITE_LENGTH_RATIO_PERCENT
        && !question_requests_shorter_output(question)
    {
        issues.push(format!(
            "The draft changed from {original_word_count} to {replacement_word_count} words. Check whether the shorter version keeps the scenes you want."
        ));
    }

    let original_dialogue_exchanges = likely_dialogue_quote_count(original) / 2;
    let replacement_dialogue_exchanges = likely_dialogue_quote_count(replacement) / 2;
    if original_dialogue_exchanges >= MIN_BROAD_REWRITE_DIALOGUE_EXCHANGES
        && replacement_dialogue_exchanges * 100
            < original_dialogue_exchanges * MIN_BROAD_REWRITE_DIALOGUE_RATIO_PERCENT
        && !question_requests_dialogue_reduction(question)
    {
        issues.push(format!(
            "I counted {original_dialogue_exchanges} quoted exchanges in the original and {replacement_dialogue_exchanges} in this draft. Check whether the quieter dialogue works here."
        ));
    }

    issues.extend(stale_event_reference_issues(replacement));

    if issues.is_empty() {
        None
    } else {
        Some(issues.join(" "))
    }
}

/// Implements the stale event reference issues operation for Assistant chat.
fn stale_event_reference_issues(replacement: &str) -> Vec<String> {
    let normalized = replacement.to_lowercase();
    let mut issues = Vec::new();

    let healing_references =
        ["healed", "healing", "recovered", "recovery", "regenerated", "regeneration"];
    let injury_support = [
        "cut", "wound", "blood", "bled", "bleed", "bleeding", "injur", "slash", "stab", "burn",
        "bruise", "scar", "hurt", "pain", "bandage",
    ];
    if healing_references.iter().any(|marker| normalized.contains(marker))
        && !injury_support.iter().any(|marker| normalized.contains(marker))
    {
        issues.push(
            "The draft mentions healing or recovery. I found no nearby injury terms, which may be intentional.".to_string(),
        );
    }

    issues
}

/// Summarize manuscript sections when planning a direct whole-document rewrite.
pub(crate) fn story_function_ledger_block(content: &str) -> String {
    let sections = markdown_story_sections(content);
    if sections.is_empty() {
        return "No manuscript sections detected.".to_string();
    }

    let mut rows = Vec::new();
    for (index, (title, section_text)) in sections.iter().take(16).enumerate() {
        let word_count = manuscript_word_count(section_text);
        let dialogue_exchanges = likely_dialogue_quote_count(section_text) / 2;
        let paragraph_count =
            section_text.split("\n\n").filter(|paragraph| !paragraph.trim().is_empty()).count();
        let named_terms = notable_section_terms(section_text);
        let named_terms = if named_terms.is_empty() {
            "none detected".to_string()
        } else {
            named_terms.join(", ")
        };
        rows.push(format!(
            "- Section {} `{}`: {} words, {} paragraph(s), {} quoted dialogue exchange(s), named elements: {}",
            index + 1,
            title,
            word_count,
            paragraph_count,
            dialogue_exchanges,
            named_terms
        ));
    }
    if sections.len() > 16 {
        rows.push(format!("- Additional sections omitted from ledger: {}", sections.len() - 16));
    }
    rows.join("\n")
}

/// Implements the markdown story sections operation for Assistant chat.
fn markdown_story_sections(content: &str) -> Vec<(String, String)> {
    let mut sections = Vec::new();
    let mut current_title = "Document body".to_string();
    let mut current_lines = Vec::new();
    let mut saw_heading = false;

    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('#') {
            if saw_heading || !current_lines.iter().all(|line: &String| line.trim().is_empty()) {
                let text = current_lines.join("\n").trim().to_string();
                if !text.is_empty() {
                    sections.push((current_title.clone(), text));
                }
                current_lines.clear();
            }
            current_title = trimmed.trim_start_matches('#').trim().to_string();
            if current_title.is_empty() {
                current_title = "Untitled section".to_string();
            }
            saw_heading = true;
            continue;
        }
        current_lines.push(line.to_string());
    }

    let text = current_lines.join("\n").trim().to_string();
    if !text.is_empty() {
        sections.push((current_title, text));
    }
    sections
}

/// Implements the notable section terms operation for Assistant chat.
fn notable_section_terms(section_text: &str) -> Vec<String> {
    let stop_words = [
        "A", "An", "And", "As", "At", "But", "By", "For", "From", "He", "Her", "His", "I", "If",
        "In", "Inside", "It", "Not", "On", "She", "That", "The", "Then", "There", "They", "This",
        "To", "When", "With", "You",
    ];
    let mut terms = Vec::new();
    for term in extract_capitalized_terms(section_text) {
        if term.len() < 3 || stop_words.iter().any(|stop_word| term == *stop_word) {
            continue;
        }
        if !terms.iter().any(|existing: &String| existing.eq_ignore_ascii_case(&term)) {
            terms.push(term);
        }
        if terms.len() >= 8 {
            break;
        }
    }
    terms
}

/// Implements the likely dialogue quote count operation for Assistant chat.
fn likely_dialogue_quote_count(text: &str) -> usize {
    let mut count = 0;
    let mut previous = None;
    for character in text.chars() {
        if character == '"' && !previous.is_some_and(|previous: char| previous.is_ascii_digit()) {
            count += 1;
        }
        previous = Some(character);
    }
    count
}

/// Implements the manuscript word count operation for Assistant chat.
fn manuscript_word_count(content: &str) -> usize {
    content.split_whitespace().filter(|token| token.chars().any(char::is_alphabetic)).count()
}

/// Implements the question requests shorter output operation for Assistant chat.
fn question_requests_shorter_output(question: &str) -> bool {
    let normalized = question.to_lowercase();
    ["condense", "shorten", "tighten", "trim", "summarize", "summary"]
        .iter()
        .any(|marker| normalized.contains(marker))
}

/// Implements the question requests dialogue reduction operation for Assistant chat.
fn question_requests_dialogue_reduction(question: &str) -> bool {
    let normalized = question.to_lowercase();
    [
        "less dialogue",
        "remove dialogue",
        "reduce dialogue",
        "cut dialogue",
        "less banter",
        "remove banter",
        "reduce banter",
        "more narration",
        "more narrative",
    ]
    .iter()
    .any(|marker| normalized.contains(marker))
        || question_requests_shorter_output(question)
}

/// Implements the semantic broad rewrite error response operation for Assistant chat.
fn semantic_broad_rewrite_error_response(
    message: impl Into<String>,
    errors: Vec<String>,
) -> StructuredResponse {
    StructuredResponse {
        workflow: WORKFLOW.to_string(),
        status: "error".to_string(),
        user_visible_text: message.into(),
        proposed_actions: Vec::new(),
        metadata: empty_metadata("Semantic broad rewrite could not be staged"),
        warnings: Vec::new(),
        errors,
    }
}

/// These notes are dismissible. Regenerating requires a new author action and approval.
fn append_review_required_warnings(response: &mut StructuredResponse, concerns: &[String]) {
    for concern in concerns {
        let note = format!("Optional review — {concern}");
        if !response.warnings.contains(&note) {
            response.warnings.push(note);
        }
    }
}

/// Implements the document catalog block operation for Assistant chat.
fn document_catalog_block(document_catalog: &[AssistantAvailableDocument]) -> String {
    document_catalog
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
        .join("\n")
}

/// Implements the selected conversation messages operation for Assistant chat.
pub(super) fn selected_conversation_messages(
    turns: &[AssistantConversationTurn],
    context_limit: usize,
) -> Vec<AssistantModelMessage> {
    let history_token_limit = conversation_history_token_limit(context_limit);
    let mut selected = Vec::new();
    let mut estimated_tokens = 0;

    for turn in turns.iter().rev() {
        let text = truncate_prior_turn(&turn.text);
        if text.trim().is_empty() {
            continue;
        }
        let next_tokens = estimate_tokens(&text);
        if !selected.is_empty() && estimated_tokens + next_tokens > history_token_limit {
            break;
        }
        selected.push(AssistantModelMessage {
            role: normalized_prior_turn_role(&turn.role),
            content: format!("Previous chat turn:\n{}", text.trim()),
        });
        estimated_tokens += next_tokens;
        if selected.len() >= MAX_PRIOR_CONVERSATION_TURNS {
            break;
        }
    }

    selected.reverse();
    selected
}

/// Implements the conversation history token limit operation for Assistant chat.
fn conversation_history_token_limit(context_limit: usize) -> usize {
    (context_limit / 5).clamp(256, 4_096)
}

/// Implements the normalized prior turn role operation for Assistant chat.
fn normalized_prior_turn_role(role: &str) -> String {
    match role.trim().to_lowercase().as_str() {
        "assistant" => "assistant".to_string(),
        _ => "user".to_string(),
    }
}

/// Implements the truncate prior turn operation for Assistant chat.
fn truncate_prior_turn(text: &str) -> String {
    if text.chars().count() <= MAX_PRIOR_CONVERSATION_TURN_CHARS {
        return text.to_string();
    }

    let mut truncated = text.chars().take(MAX_PRIOR_CONVERSATION_TURN_CHARS).collect::<String>();
    truncated.push_str("\n[truncated]");
    truncated
}

/// Use UTF-8 byte length as a conservative estimate without contacting a provider.
pub(crate) fn estimate_tokens(text: &str) -> usize {
    text.len()
}

/// Requests one model pass while preserving transport errors for repair logic.
async fn model_response_for_pass(
    pass_index: usize,
    mock_responses: &[String],
    model_profile: Option<&ModelProfile>,
    prepared_request: &AssistantPreparedRequest,
    question: &str,
    sampling_mode: AssistantSamplingMode,
) -> Result<AssistantModelPassResponse, String> {
    super::operations::checkpoint()?;
    if !mock_responses.is_empty() {
        let model_response = mock_responses.get(pass_index).ok_or("replay_exhausted")?;
        return Ok(AssistantModelPassResponse {
            content: model_response.clone(),
            detail: "Fixture response loaded.".to_string(),
        });
    }

    match model_profile {
        Some(profile) => {
            let result = super::model_client::phase(
                WORKFLOW,
                None,
                send_chat_completion_with_options_and_timeout_detailed(
                    profile,
                    &prepared_request.messages,
                    assistant_chat_completion_options(profile, sampling_mode, question),
                    assistant_chat_timeout(question, sampling_mode),
                    "Assistant model request timed out.",
                ),
            )
            .await?;
            Ok(AssistantModelPassResponse {
                content: result.content,
                detail: assistant_transport_detail(&result.transport, &result.diagnostics),
            })
        }
        None => Ok(AssistantModelPassResponse {
            content: default_local_response(question, prepared_request),
            detail: "Local fallback response generated.".to_string(),
        }),
    }
}

/// Carries Assistant Model Pass Response data across the Assistant chat backend boundary.
struct AssistantModelPassResponse {
    content: String,
    detail: String,
}

/// Implements the assistant transport detail operation for Assistant chat.
fn assistant_transport_detail(transport: &str, diagnostics: &[String]) -> String {
    let label = match transport {
        "streaming" => "Streaming response received.",
        "non_streaming" => "Non-streaming response received.",
        _ => "Model response received.",
    };
    if diagnostics.is_empty() {
        return label.to_string();
    }
    format!("{label} {}", diagnostics.join(" "))
}

/// Enumerates the supported Assistant Sampling Mode states for Assistant chat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AssistantSamplingMode {
    Advice,
    Drafting,
    Editing,
}

/// Chooses sampling labels and edit policy text for assistant model calls.
impl AssistantSamplingMode {
    /// Returns the sampling label used in trace output and diagnostics.
    fn label(self) -> &'static str {
        match self {
            AssistantSamplingMode::Advice => "advice",
            AssistantSamplingMode::Drafting => "drafting",
            AssistantSamplingMode::Editing => "editing",
        }
    }

    /// Returns the instruction text that constrains staged edit actions.
    fn edit_action_policy(self) -> &'static str {
        match self {
            AssistantSamplingMode::Advice => "Advice only. No actions or edits.",
            AssistantSamplingMode::Drafting => {
                "Drafting mode is scoped to the full active document. When the user asks for a document edit, inspect the whole active document and decide which passages need changes. Return complete revised Markdown for document-wide edits, or multiple exact non-overlapping stage_manuscript_text actions when targeted staged edits are sufficient."
            }
            AssistantSamplingMode::Editing => {
                "Editing mode is attached to a focused passage. Return at most one stage_manuscript_text action unless you need to ask a clarifying question."
            }
        }
    }
}

/// Implements the assistant sampling mode operation for Assistant chat.
fn assistant_sampling_mode(mode: Option<&str>) -> AssistantSamplingMode {
    match mode.unwrap_or_default().trim().to_lowercase().as_str() {
        "editing" | "edit" | "ask" | "ask_mode" => AssistantSamplingMode::Editing,
        _ => AssistantSamplingMode::Drafting,
    }
}

/// Implements the assistant chat completion options operation for Assistant chat.
fn assistant_chat_completion_options(
    profile: &ModelProfile,
    mode: AssistantSamplingMode,
    question: &str,
) -> ChatCompletionOptions {
    if should_use_active_document_markdown_edit(question, mode, Some(profile)) {
        return ChatCompletionOptions::broad_markdown_rewrite(profile);
    }

    match mode {
        AssistantSamplingMode::Editing => ChatCompletionOptions {
            output_class: crate::models::context::OutputClass::Chat,
            ..ChatCompletionOptions::selection_edit(profile)
        },
        AssistantSamplingMode::Advice | AssistantSamplingMode::Drafting => ChatCompletionOptions::assistant_dialog(profile),
    }
}

/// Implements the assistant chat timeout operation for Assistant chat.
fn assistant_chat_timeout(question: &str, mode: AssistantSamplingMode) -> Duration {
    let seconds = match mode {
        AssistantSamplingMode::Editing => ASSISTANT_EDITING_TIMEOUT_SECS,
        AssistantSamplingMode::Drafting if question_requests_document_edit(question) => {
            ASSISTANT_BROAD_REWRITE_TIMEOUT_SECS
        }
        AssistantSamplingMode::Advice | AssistantSamplingMode::Drafting => ASSISTANT_DRAFTING_TIMEOUT_SECS,
    };
    Duration::from_secs(seconds)
}

/// Implements the build chat response operation for Assistant chat.
fn build_chat_response(
    question: &str,
    assembly: AssistantContextAssembly,
    prepared_request: AssistantPreparedRequest,
    parsed_response: StructuredResponse,
    retrieval_steps: Vec<AssistantRetrievalStep>,
    staged_edit: Option<InlineSelectionSuggestion>,
) -> AssistantChatResponse {
    let mut parsed_response = parsed_response;
    super::disclosure::attach_evidence(
        &mut parsed_response.metadata,
        &prepared_request.context_candidates,
    );
    let message_group_id = Uuid::new_v4();
    let created_at = now_rfc3339();
    let assistant_message = AiMessage {
        id: format!("assistant_{}_{}", assembly.document.document_id, message_group_id),
        role: "assistant".to_string(),
        text: parsed_response.user_visible_text.clone(),
        created_at: created_at.clone(),
    };
    let conversation = AiConversation {
        id: format!("conversation_{}", assembly.document.document_id),
        project_id: assembly.workspace.project_id.clone(),
        active_document_id: Some(assembly.document.document_id.clone()),
        messages: vec![
            AiMessage {
                id: format!("user_{}_{}", assembly.document.document_id, message_group_id),
                role: "user".to_string(),
                text: question.to_string(),
                created_at,
            },
            assistant_message.clone(),
        ],
    };

    AssistantChatResponse {
        conversation,
        assistant_message,
        parsed_response,
        prepared_request,
        retrieval_steps,
        staged_edit,
        decomposed_rewrite: None,
        workspace: assembly.workspace,
    }
}

/// Implements the now rfc3339 operation for Assistant chat.
fn now_rfc3339() -> String {
    OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_else(|_| "1970-01-01T00:00:00Z".to_string())
}

/// Prefer the frozen, authorized catalog for follow-up retrieval and prompt rendering.
pub(crate) fn build_document_catalog(
    workspace: &ProjectWorkspace,
) -> Vec<AssistantAvailableDocument> {
    if let Some(frozen) = super::disclosure::pinned_catalog() {
        return frozen;
    }
    let mut documents = workspace
        .documents
        .iter()
        .map(|document| AssistantAvailableDocument {
            story_id: document.story_id.clone(),
            document_id: document.id.clone(),
            title: document.title.clone(),
            document_type: "manuscript".to_string(),
            status: document.status.clone(),
            kind: Some(document.kind.clone()),
            pinned: document.pinned,
        })
        .chain(workspace.world_entries.iter().map(|entry| AssistantAvailableDocument {
            story_id: "world-entry".to_string(),
            document_id: entry.id.clone(),
            title: entry.name.clone(),
            document_type: "world_entry".to_string(),
            status: entry.status.clone(),
            kind: Some(entry.category_id.clone()),
            pinned: entry.pinned,
        }))
        .collect::<Vec<_>>();

    // The catalog itself contains titles and IDs, so apply consent before rendering it.
    documents.retain(|doc| super::disclosure::permits(&doc.story_id, &doc.document_id));
    documents.sort_by(|left, right| {
        left.document_type
            .cmp(&right.document_type)
            .then(left.title.to_lowercase().cmp(&right.title.to_lowercase()))
            .then(left.document_id.cmp(&right.document_id))
    });
    documents
}

/// Treat the request batch as indivisible. Skipping one malformed owner would allow
/// a provider to declare success after receiving only a subset of the requested evidence.
pub(crate) fn checked_context_requests(
    actions: &[Value],
) -> Result<Vec<AssistantContextDocumentRequest>, String> {
    if !actions.iter().any(action_is_context_request) {
        return Ok(Vec::new());
    }
    // Every request consumes a distinct owner in the bounded catalog. Reject mixed
    // proposals before adding even one body or evaluating a replacement.
    const MAX: usize = super::memory_scope::MAX_FOLLOWUP_DOCUMENTS;
    if actions.len() > MAX || !actions.iter().all(action_is_context_request) {
        return Err("ambiguous_context_request".into());
    }
    let mut requests = Vec::new();
    for action in actions {
        if action.get("action_type").is_some() && action.get("type").is_some()
            || action.get("replacement_text").is_some()
            || ambiguous_owner(action)
        {
            return Err("ambiguous_context_request".into());
        }
        let mut expected = None;
        for field in ["documents", "document_paths", "document_ids", "documentIds"] {
            if let Some(value) = action.get(field) {
                let count = value.as_array().ok_or("invalid_context_request")?.len();
                if count == 0 || count > MAX - requests.len() || expected.replace(count).is_some() {
                    return Err("ambiguous_context_request".into());
                }
            }
        }
        let parsed = context_documents_from_action(action);
        if parsed.is_empty()
            || parsed.len() != expected.unwrap_or(1)
            || parsed.len() > MAX - requests.len()
            || parsed.iter().any(|d| d.story_id.len() > 512 || d.document_id.len() > 512)
        {
            return Err("invalid_context_request".into());
        }
        requests.extend(parsed);
    }
    Ok(requests)
}

/// A qualified owner is one representation. Never prefer a nested key or array
/// when a second, potentially conflicting path or ID is supplied alongside it.
fn ambiguous_owner(value: &Value) -> bool {
    let nested = usize::from(value.get("source_key").is_some())
        + usize::from(value.get("source").is_some_and(Value::is_object));
    let batches = ["documents", "document_paths", "document_ids", "documentIds", "document"]
        .iter()
        .filter(|field| value.get(**field).is_some())
        .count();
    let ids = [
        "document_path",
        "documentPath",
        "document_id",
        "documentId",
        "entry_id",
        "entryId",
        "path",
    ]
    .iter()
    .filter(|field| value.get(**field).is_some())
    .count();
    let owners =
        ["story_id", "storyId"].iter().filter(|field| value.get(**field).is_some()).count();
    nested + batches + ids > 1
        || owners > 1
        || ((owners > 0 || value.get("project_id").is_some()) && nested + batches > 0)
}

/// Implements the context documents from action operation for Assistant chat.
fn context_documents_from_action(action: &Value) -> Vec<AssistantContextDocumentRequest> {
    let action_type = action
        .get("action_type")
        .or_else(|| action.get("type"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
        .to_lowercase();

    if !matches!(
        action_type.as_str(),
        "request_context_documents" | "request_context_document" | "request_context"
    ) {
        return Vec::new();
    }

    if let Some(documents) = action.get("documents").and_then(Value::as_array) {
        return documents.iter().filter_map(context_document_from_value).collect();
    }

    if let Some(paths) = action.get("document_paths").and_then(Value::as_array) {
        return paths
            .iter()
            .filter_map(|path| {
                path.as_str().and_then(|path| context_document_from_catalog_path(path, action))
            })
            .collect();
    }

    if let Some(paths) =
        action.get("document_ids").or_else(|| action.get("documentIds")).and_then(Value::as_array)
    {
        return paths
            .iter()
            .filter_map(|path| {
                path.as_str().and_then(|path| context_document_from_catalog_path(path, action))
            })
            .collect();
    }

    if let Some(document) = action.get("document") {
        return context_document_from_value(document).into_iter().collect();
    }

    context_document_from_value(action).into_iter().collect()
}

/// Implements the context document from value operation for Assistant chat.
fn context_document_from_value(value: &Value) -> Option<AssistantContextDocumentRequest> {
    if ambiguous_owner(value) {
        return None;
    }
    // An explicit project identity must never fall through to a less specific slug.
    if let Some(raw) = value
        .get("source_key")
        .or_else(|| value.get("source").filter(|v| v.is_object()))
        .or_else(|| value.get("project_id").map(|_| value))
    {
        let key = serde_json::from_value(raw.clone()).ok()?;
        let (story_id, document_id) = super::disclosure::qualified_reference(&key)?;
        return Some(AssistantContextDocumentRequest {
            story_id,
            document_id,
            source: Some("requested".into()),
            reason: string_field(value, &["reason"]),
            priority: integer_field(value, &["priority"]),
        });
    }
    let Some(story_id) = string_field(value, &["story_id", "storyId"]) else {
        return string_field(
            value,
            &["document_path", "documentPath", "document_id", "documentId", "path"],
        )
        .and_then(|path| context_document_from_catalog_path(&path, value));
    };
    let document_id = string_field(value, &["document_id", "documentId", "entry_id", "entryId"])?;
    if story_id.is_empty() || document_id.is_empty() {
        return None;
    }

    Some(AssistantContextDocumentRequest {
        story_id,
        document_id,
        source: Some("requested".to_string()),
        reason: string_field(value, &["reason"]).filter(|reason| !reason.is_empty()),
        priority: integer_field(value, &["priority"]),
    })
}

/// Implements the context document from catalog path operation for Assistant chat.
fn context_document_from_catalog_path(
    path: &str,
    action: &Value,
) -> Option<AssistantContextDocumentRequest> {
    let normalized = path.trim();
    if normalized.starts_with("entry_") {
        return Some(AssistantContextDocumentRequest {
            story_id: "world-entry".to_string(),
            document_id: normalized.to_string(),
            source: Some("requested".to_string()),
            reason: string_field(action, &["reason"]).filter(|reason| !reason.is_empty()),
            priority: integer_field(action, &["priority"]),
        });
    }

    if let Some(entry_id) =
        normalized.strip_prefix("world-entry:").or_else(|| normalized.strip_prefix("world_entry:"))
    {
        let entry_id = entry_id.trim();
        if entry_id.is_empty() {
            return None;
        }
        return Some(AssistantContextDocumentRequest {
            story_id: "world-entry".to_string(),
            document_id: entry_id.to_string(),
            source: Some("requested".to_string()),
            reason: string_field(action, &["reason"]).filter(|reason| !reason.is_empty()),
            priority: integer_field(action, &["priority"]),
        });
    }

    let parts =
        normalized.split('/').map(str::trim).filter(|part| !part.is_empty()).collect::<Vec<_>>();
    let (story_id, document_id) = match parts.as_slice() {
        ["manuscript", story_id, document_id] => (*story_id, *document_id),
        ["world_entry", document_id] | ["world-entry", document_id] => {
            ("world-entry", *document_id)
        }
        [story_id, document_id] => (*story_id, *document_id),
        _ => return None,
    };
    if story_id.is_empty() || document_id.is_empty() {
        return None;
    }

    Some(AssistantContextDocumentRequest {
        story_id: story_id.to_string(),
        document_id: document_id.to_string(),
        source: Some("requested".to_string()),
        reason: string_field(action, &["reason"]).filter(|reason| !reason.is_empty()),
        priority: integer_field(action, &["priority"]),
    })
}

/// Implements the string field operation for Assistant chat.
fn string_field(value: &Value, fields: &[&str]) -> Option<String> {
    fields.iter().find_map(|field| {
        value.get(field).and_then(Value::as_str).map(str::trim).map(str::to_string)
    })
}

/// Implements the array field strings operation for Assistant chat.
fn array_field_strings(value: &Value, fields: &[&str]) -> Vec<String> {
    fields
        .iter()
        .find_map(|field| value.get(field).and_then(Value::as_array))
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string)
        .collect()
}

/// Implements the integer field operation for Assistant chat.
fn integer_field(value: &Value, fields: &[&str]) -> Option<i32> {
    fields
        .iter()
        .find_map(|field| value.get(field).and_then(Value::as_i64))
        .and_then(|value| i32::try_from(value).ok())
}

/// Implements the usize field operation for Assistant chat.
fn usize_field(value: &Value, fields: &[&str]) -> Option<usize> {
    fields
        .iter()
        .find_map(|field| value.get(field).and_then(Value::as_u64))
        .and_then(|value| usize::try_from(value).ok())
}

/// Resolve requested identifiers against the catalog and track the sources added this pass.
pub(crate) fn apply_requested_context_documents(
    pass_number: usize,
    requested_documents: Vec<AssistantContextDocumentRequest>,
    document_catalog: &[AssistantAvailableDocument],
    context_documents: &mut Vec<AssistantContextDocumentRequest>,
    active_story_id: &str,
    active_document_id: &str,
) -> (Option<AssistantRetrievalStep>, usize) {
    if requested_documents.is_empty() {
        return (None, 0);
    }

    let initial_length = context_documents.len();
    let mut added_count = 0;
    let mut retrieval_documents = Vec::new();

    for mut document in requested_documents {
        let Some(catalog_document) = matching_catalog_document(&document, document_catalog) else {
            retrieval_documents.push(retrieval_document_from_request(&document, None, "not_found"));
            continue;
        };
        document.story_id = catalog_document.story_id.clone();
        document.document_id = catalog_document.document_id.clone();
        if super::disclosure::pinned_profile().is_some() {
            // Provider-controlled reasons and priorities are not instructions or pins.
            document.reason = None;
            document.priority = None;
        }
        if let Some(reason) =
            super::disclosure::followup_blocker(&document.story_id, &document.document_id)
        {
            retrieval_documents.push(retrieval_document_from_request(
                &document,
                Some(catalog_document),
                reason,
            ));
            continue;
        }

        if document.story_id == active_story_id && document.document_id == active_document_id {
            retrieval_documents.push(retrieval_document_from_request(
                &document,
                Some(catalog_document),
                "active_document",
            ));
            continue;
        }
        if context_documents.iter().any(|existing| {
            existing.story_id == document.story_id && existing.document_id == document.document_id
        }) {
            retrieval_documents.push(retrieval_document_from_request(
                &document,
                Some(catalog_document),
                "already_in_context",
            ));
            continue;
        }

        retrieval_documents.push(retrieval_document_from_request(
            &document,
            Some(catalog_document),
            "added",
        ));
        context_documents.push(document);
        added_count += 1;
    }

    // Do not dispatch a smaller request when one member was unavailable or repeated.
    if super::disclosure::pinned_profile().is_some() && added_count != retrieval_documents.len() {
        context_documents.truncate(initial_length);
        for item in retrieval_documents.iter_mut().filter(|d| d.resolution == "added") {
            item.resolution = "not_sent".into();
        }
        added_count = 0;
    }
    (
        Some(AssistantRetrievalStep {
            pass_number,
            requested_documents: retrieval_documents,
            continued: false,
        }),
        added_count,
    )
}

/// Implements the matching catalog document operation for Assistant chat.
fn matching_catalog_document<'a>(
    document: &AssistantContextDocumentRequest,
    document_catalog: &'a [AssistantAvailableDocument],
) -> Option<&'a AssistantAvailableDocument> {
    document_catalog
        .iter()
        .find(|candidate| {
            candidate.story_id == document.story_id && candidate.document_id == document.document_id
        })
        .or_else(|| {
            // The displayed identifier is authoritative for approved desktop calls.
            if super::disclosure::pinned_profile().is_some()
                || document.story_id != "world-entry"
                || document.document_id.starts_with("entry_")
            {
                return None;
            }
            let prefixed_id = format!("entry_{}", document.document_id);
            document_catalog.iter().find(|candidate| {
                candidate.story_id == "world-entry" && candidate.document_id == prefixed_id
            })
        })
}

/// Implements the retrieval document from request operation for Assistant chat.
fn retrieval_document_from_request(
    document: &AssistantContextDocumentRequest,
    catalog_document: Option<&AssistantAvailableDocument>,
    resolution: &str,
) -> AssistantRetrievalDocument {
    AssistantRetrievalDocument {
        story_id: document.story_id.clone(),
        document_id: document.document_id.clone(),
        title: catalog_document
            .map(|document| document.title.clone())
            .unwrap_or_else(|| document.document_id.clone()),
        document_type: catalog_document
            .map(|document| document.document_type.clone())
            .unwrap_or_else(|| {
                if document.story_id == "world-entry" {
                    "world_entry".to_string()
                } else {
                    "manuscript".to_string()
                }
            }),
        reason: document.reason.clone(),
        resolution: resolution.to_string(),
    }
}

/// Validate a complete proposal against one draft before displaying any of its hunks.
pub(crate) fn staged_edit_from_response(
    document: &crate::models::project_workspace::ProjectDocumentContent,
    response: &mut StructuredResponse,
    allow_multiple_staged_edits: bool,
) -> Option<InlineSelectionSuggestion> {
    let stage_actions = response
        .proposed_actions
        .iter()
        .filter(|action| action_is_stage_text_edit(action))
        .cloned()
        .collect::<Vec<_>>();

    for unsupported in unsupported_action_errors(&response.proposed_actions) {
        if !response.errors.contains(&unsupported) {
            response.errors.push(unsupported);
        }
    }

    if stage_actions.is_empty() {
        if !response.errors.is_empty() {
            response.status = "error".to_string();
        }
        return None;
    }

    // Treat the proposed change as a single transaction, even in focused editing mode.
    if !response.errors.is_empty() {
        response.status = "error".into();
        return None;
    }
    let staged = if !allow_multiple_staged_edits && stage_actions.len() > 1 {
        Err("The assistant must return only one focused edit.".into())
    } else {
        staged_edit_from_actions(document, &stage_actions, &response.user_visible_text)
    };
    match staged {
        Ok(suggestion) => Some(suggestion),
        Err(error) => {
            response.status = "error".to_string();
            if !response.errors.contains(&error) {
                response.errors.push(error.clone());
            }
            response.user_visible_text = format!("I could not stage that edit: {error}");
            None
        }
    }
}

/// Implements the can request model repair operation for Assistant chat.
fn can_request_model_repair(
    pass_index: usize,
    max_passes: usize,
    mock_responses: &[String],
    model_profile: Option<&ModelProfile>,
) -> bool {
    if pass_index + 1 >= max_passes {
        return false;
    }
    model_profile.is_some() || !mock_responses.is_empty()
}

/// Implements the assistant edit repair instruction operation for Assistant chat.
fn assistant_edit_repair_instruction(
    error: &str,
    allow_multiple_staged_edits: bool,
    broad_story_edit: bool,
) -> String {
    let action_count_instruction = if allow_multiple_staged_edits {
        "Return the assistant_chat JSON response again with corrected stage_manuscript_text actions, or ask one concise clarifying question if any target is ambiguous. Multiple actions are allowed only when their resolved active-document ranges do not overlap."
    } else {
        "Return the assistant_chat JSON response again with exactly one corrected stage_manuscript_text action, or ask one concise clarifying question if the target is ambiguous."
    };
    let broad_instruction = if broad_story_edit {
        " This is still a broad story/chapter revamp request: do not reduce the corrected response to a few safe example edits. Preserve broad coverage, and rewrite or remove old-canon scenes and character appearances that contradict the new premise. If exact matching many separate hunks is unreliable, return one full active-document replacement using the complete active document as original_text and the complete revised document as replacement_text."
    } else {
        ""
    };
    format!(
        "Your previous staged edit could not be safely applied: {error}\n{action_count_instruction} Each corrected action must use original_text copied as one exact contiguous substring from the active document text. Put revised text only in replacement_text, never in original_text. Do not paraphrase original_text, omit punctuation, add ellipses, combine separate passages, or copy text from context. If two fixes need the same text span, combine them into one replacement.{broad_instruction}"
    )
}

/// Implements the assistant schema repair instruction operation for Assistant chat.
fn assistant_schema_repair_instruction(error: &str) -> String {
    format!(
        "Your previous response did not follow the required assistant_chat response schema: {error}\nReturn exactly one raw JSON object and nothing else. Do not wrap it in Markdown. Do not include prose outside the JSON. Required top-level fields are: workflow, status, user_visible_text, proposed_actions, metadata, warnings, errors. Use workflow \"assistant_chat\". `proposed_actions` must be an array, `metadata` must be an object, and `warnings`/`errors` must be arrays. If the writer asked for an edit, include a valid stage_manuscript_text action with exact original_text and replacement_text."
    )
}

/// Implements the assistant missing edit instruction operation for Assistant chat.
fn assistant_missing_edit_instruction(allow_multiple_staged_edits: bool) -> String {
    let action_count_instruction = if allow_multiple_staged_edits {
        "You may return one full-document replacement action or multiple non-overlapping replacement actions."
    } else {
        "Return exactly one replacement action for the focused passage."
    };
    format!(
        "The writer explicitly asked you to change the active document, but your previous response did not include a stage_manuscript_text action. Return the assistant_chat JSON response again with staged edit action(s), not prose-only advice. {action_count_instruction} For a document-wide edit, use the full active document text as original_text and provide the complete revised document as replacement_text. The writer's question may introduce new canon; treat that new premise as an instruction for the replacement text."
    )
}

/// Implements the assistant document markdown repair instruction operation for Assistant chat.
fn assistant_document_markdown_repair_instruction(error: &str) -> String {
    format!(
        "Your previous document edit output could not be staged as a complete revised Markdown document: {error}\nReturn only the complete revised active document as plain Markdown, with no JSON envelope, no commentary, no code fence, no [DRAFT]/[END] markers, no proposed actions, no summary, and no note asking the user to review or approve it. If more context is required first, return the assistant_chat JSON envelope with request_context_documents only."
    )
}

/// Implements the broad markdown rewrite from response operation for Assistant chat.
fn broad_markdown_rewrite_from_response(
    document: &crate::models::project_workspace::ProjectDocumentContent,
    raw_response: &str,
    question: &str,
) -> Result<(StructuredResponse, InlineSelectionSuggestion), String> {
    let mut replacement = normalize_broad_markdown_replacement(raw_response);
    if document.content.ends_with('\n') && !replacement.ends_with('\n') {
        replacement.push('\n');
    }
    if replacement.trim().is_empty() {
        return Err("Document edit response was empty.".to_string());
    }
    if replacement.trim() == document.content.trim() {
        return Err(
            "Document edit response matched the active document without changes.".to_string()
        );
    }
    if question_requests_polish_edit(question) {
        normalize_polish_markdown_replacement(&document.content, &mut replacement);
        // A literal prefix has dropped a known suffix. Other length changes
        // are editorial choices and must not cause an unsolicited second send.
        if document.content.trim_end().starts_with(replacement.trim_end())
            && replacement.trim_end().len() < document.content.trim_end().len()
        {
            return Err("Only an unchanged prefix of the document was returned.".into());
        }
    }
    validate_broad_markdown_replacement(&replacement)?;

    let action = serde_json::json!({
        "action_type": "stage_manuscript_text",
        "original_text": document.content.clone(),
        "replacement_text": replacement,
        "review_mode": "replace",
    });
    let mut parsed_response = StructuredResponse {
        workflow: WORKFLOW.to_string(),
        status: "success".to_string(),
        user_visible_text: "I staged a full-document edit. Review it in the editor.".to_string(),
        proposed_actions: vec![action],
        metadata: empty_metadata("Document Markdown edit staged"),
        warnings: Vec::new(),
        errors: Vec::new(),
    };
    let staged_edit =
        staged_edit_from_response(document, &mut parsed_response, false).ok_or_else(|| {
            parsed_response
                .errors
                .last()
                .cloned()
                .unwrap_or_else(|| "Document edit could not be staged.".to_string())
        })?;
    if let Some(note) = polish_note(&document.content, &staged_edit.replacement_text, question) {
        append_review_required_warnings(&mut parsed_response, std::slice::from_ref(&note));
        parsed_response.metadata["validation_concerns"] = serde_json::json!([note]);
    }
    Ok((parsed_response, staged_edit))
}

/// Implements the normalize broad markdown replacement operation for Assistant chat.
fn normalize_broad_markdown_replacement(raw_response: &str) -> String {
    let trimmed = raw_response.trim();
    let Some(stripped) = trimmed.strip_prefix("```") else {
        return trimmed.to_string();
    };
    let Some(stripped) = stripped.strip_suffix("```") else {
        return trimmed.to_string();
    };
    let mut lines = stripped.trim().lines();
    let first_line = lines.next().unwrap_or_default().trim();
    if first_line.eq_ignore_ascii_case("markdown")
        || first_line.eq_ignore_ascii_case("md")
        || first_line.is_empty()
    {
        lines.collect::<Vec<_>>().join("\n").trim().to_string()
    } else {
        stripped.trim().to_string()
    }
}

/// Implements the validate broad markdown replacement operation for Assistant chat.
fn validate_broad_markdown_replacement(replacement: &str) -> Result<(), String> {
    let mut issues = Vec::new();
    for (line_index, line) in replacement.lines().enumerate() {
        let line_number = line_index + 1;
        let trimmed = line.trim();
        let normalized = trimmed.to_ascii_lowercase();
        if is_broad_markdown_scaffold_marker(trimmed) {
            issues.push(format!("line {line_number} contains response marker `{trimmed}`"));
        }
        if is_broad_markdown_meta_sentence(&normalized) {
            issues.push(format!("line {line_number} contains non-manuscript commentary"));
        }
        if normalized.contains("\"action_type\"")
            || normalized.contains("\"proposed_actions\"")
            || normalized.contains("replace_manuscript_text")
            || normalized.contains("stage_manuscript_text")
        {
            issues.push(format!("line {line_number} contains action JSON"));
        }
    }

    if issues.is_empty() {
        return Ok(());
    }

    let preview = issues.into_iter().take(3).collect::<Vec<_>>().join("; ");
    Err(format!("Document edit response included non-manuscript response scaffolding: {preview}."))
}

/// Implements the normalize polish markdown replacement operation for Assistant chat.
fn normalize_polish_markdown_replacement(original: &str, replacement: &mut String) {
    if original.matches('*').count() == 0 && replacement.matches('*').count() > 0 {
        *replacement = replacement.replace('*', "");
    }
    let original_terminal_newlines = original.chars().rev().take_while(|c| *c == '\n').count();
    let replacement_terminal_newlines =
        replacement.chars().rev().take_while(|c| *c == '\n').count();
    if replacement_terminal_newlines < original_terminal_newlines {
        replacement
            .push_str(&"\n".repeat(original_terminal_newlines - replacement_terminal_newlines));
    } else if replacement_terminal_newlines > original_terminal_newlines {
        let excess = replacement_terminal_newlines - original_terminal_newlines;
        let new_len = replacement.len().saturating_sub(excess);
        replacement.truncate(new_len);
    }
}

/// Report the observable scope of a long polish without making a change quota mandatory.
fn polish_note(original: &str, replacement: &str, question: &str) -> Option<String> {
    if !question_requests_polish_edit(question) {
        return None;
    }
    let original_word_count = original.split_whitespace().count();
    if original_word_count < 2_000 {
        return None;
    }
    let replacement_word_count = replacement.split_whitespace().count();
    if replacement_word_count.saturating_mul(100) < original_word_count.saturating_mul(85) {
        return Some(format!(
            "The polish changed from {original_word_count} to {replacement_word_count} words. Check whether the shorter version preserves each section."
        ));
    }
    let changed_line_count = changed_line_count(original, replacement);
    let changed_char_count = approximate_changed_char_count(original, replacement);
    if changed_line_count < 3 || (changed_line_count < 5 && changed_char_count < 500) {
        return Some(format!(
            "The polish changed only {changed_line_count} line(s) and about {changed_char_count} character(s) in a {original_word_count}-word document."
        ));
    }
    None
}

/// Implements the changed line count operation for Assistant chat.
fn changed_line_count(original: &str, replacement: &str) -> usize {
    let original_lines = original.lines().collect::<Vec<_>>();
    let replacement_lines = replacement.lines().collect::<Vec<_>>();
    let max_len = original_lines.len().max(replacement_lines.len());
    (0..max_len).filter(|index| original_lines.get(*index) != replacement_lines.get(*index)).count()
}

/// Implements the approximate changed char count operation for Assistant chat.
fn approximate_changed_char_count(original: &str, replacement: &str) -> usize {
    let original_chars = original.chars().collect::<Vec<_>>();
    let replacement_chars = replacement.chars().collect::<Vec<_>>();
    let mut prefix_len = 0;
    while prefix_len < original_chars.len()
        && prefix_len < replacement_chars.len()
        && original_chars[prefix_len] == replacement_chars[prefix_len]
    {
        prefix_len += 1;
    }
    let mut suffix_len = 0;
    while suffix_len + prefix_len < original_chars.len()
        && suffix_len + prefix_len < replacement_chars.len()
        && original_chars[original_chars.len() - 1 - suffix_len]
            == replacement_chars[replacement_chars.len() - 1 - suffix_len]
    {
        suffix_len += 1;
    }
    let original_changed =
        original_chars.len().saturating_sub(prefix_len).saturating_sub(suffix_len);
    let replacement_changed =
        replacement_chars.len().saturating_sub(prefix_len).saturating_sub(suffix_len);
    original_changed + replacement_changed
}

/// Implements the is broad markdown scaffold marker operation for Assistant chat.
fn is_broad_markdown_scaffold_marker(trimmed: &str) -> bool {
    if !(trimmed.starts_with('[') && trimmed.ends_with(']')) {
        return false;
    }
    let inner = trimmed.trim_start_matches('[').trim_end_matches(']').trim().to_ascii_lowercase();
    inner == "draft"
        || inner == "end"
        || inner == "requests"
        || inner == "proposed actions"
        || inner == "final response"
        || inner == "back to story"
        || inner.starts_with("back to ")
        || inner == "end of response"
        || inner == "end of draft"
        || inner == "end of story"
        || inner == "end of scene"
        || inner.starts_with("skip to scene")
}

/// Implements the is broad markdown meta sentence operation for Assistant chat.
fn is_broad_markdown_meta_sentence(normalized_line: &str) -> bool {
    let line = normalized_line.trim();
    [
        "the final story structure is now",
        "the revised manuscript is ready",
        "the revised manuscript is ready for",
        "if you are satisfied with the changes",
        "if you want to adjust something",
        "let me know and i will apply",
        "none.",
    ]
    .iter()
    .any(|marker| line.starts_with(marker))
}

/// Implements the assistant insufficient coverage instruction operation for Assistant chat.
fn assistant_insufficient_coverage_instruction(
    coverage_ratio: f32,
    allow_multiple_staged_edits: bool,
    attempt_number: usize,
) -> String {
    let force_full_document =
        attempt_number >= MAX_BROAD_REWRITE_COVERAGE_REPAIR_ATTEMPTS && allow_multiple_staged_edits;
    let action_count_instruction = if force_full_document {
        "Return one full-document replacement action: original_text must be the complete active document text, and replacement_text must be the complete revised document. Do not put revised text in original_text."
    } else if allow_multiple_staged_edits {
        "You may return many non-overlapping stage_manuscript_text actions, or one full-document replacement action."
    } else {
        "Return one focused stage_manuscript_text action only."
    };
    let full_document_note = if force_full_document {
        " Do not return a few representative local edits."
    } else {
        " Full-document replacement is acceptable but not mandatory."
    };
    format!(
        "The writer asked for a story/chapter-wide revamp, but your previous staged edits covered only {:.0}% of the active document. That is too small for a major premise rewrite and reads like representative examples. Return the assistant_chat JSON response again with broader staged edit coverage. {action_count_instruction} Cover every scene and passage that must change for the new premise, and do not leave old-canon passages untouched if they conflict with the requested revamp. Rewrite or remove incompatible old-canon character appearances, relationships, motivations, dialogue, and scene beats instead of adding explanatory wording around them.{full_document_note}",
        coverage_ratio * 100.0
    )
}

/// Implements the staged edit from actions operation for Assistant chat.
fn staged_edit_from_actions(
    document: &crate::models::project_workspace::ProjectDocumentContent,
    actions: &[Value],
    explanation: &str,
) -> Result<InlineSelectionSuggestion, String> {
    if actions.is_empty() {
        return Err("Assistant edit did not include a staged text edit.".into());
    }
    let mut resolved_edits = actions
        .iter()
        .enumerate()
        .map(|(index, action)| {
            resolved_text_edit_from_action(
                document,
                action,
                &format!("Assistant edit {}", index + 1),
            )
        })
        .collect::<Result<Vec<_>, _>>()?;

    resolved_edits.sort_by_key(|edit| edit.range_start);
    for pair in resolved_edits.windows(2) {
        let left = &pair[0];
        let right = &pair[1];
        if text_edit_ranges_overlap(
            left.range_start,
            left.range_end,
            right.range_start,
            right.range_end,
        ) {
            return Err("Assistant returned staged edits with overlapping active-document ranges."
                .to_string());
        }
    }

    Ok(suggestion_from_resolved_edits(document, resolved_edits, explanation))
}

/// Implements the resolved text edit from action operation for Assistant chat.
fn resolved_text_edit_from_action(
    document: &crate::models::project_workspace::ProjectDocumentContent,
    action: &Value,
    edit_label: &str,
) -> Result<ResolvedTextEdit, String> {
    validate_stage_action_target(document, action)?;

    let explicit_original = string_field(
        action,
        &[
            "original_text",
            "originalText",
            "target_text",
            "targetText",
            "source_text",
            "sourceText",
            "current_text",
            "currentText",
            "old_text",
            "oldText",
        ],
    );
    if let Some(replacement_text) = stage_action_replacement_text(action) {
        return resolve_text_edit_for_content(
            &document.content,
            explicit_original.as_deref(),
            Some(&replacement_text),
            stage_action_range(action),
            edit_label,
        );
    }

    Err(format!(
        "{edit_label} did not include replacement_text. Put the exact active-document target in original_text and the revised prose in replacement_text."
    ))
}

/// Implements the suggestion from resolved edits operation for Assistant chat.
fn suggestion_from_resolved_edits(
    document: &crate::models::project_workspace::ProjectDocumentContent,
    resolved_edits: Vec<ResolvedTextEdit>,
    explanation: &str,
) -> InlineSelectionSuggestion {
    let first = resolved_edits.first().expect("resolved edits must not be empty");
    let last = resolved_edits.last().expect("resolved edits must not be empty");
    let range_start = first.range_start;
    let range_end = last.range_end;
    let id = format!(
        "assistant_edit_{}_{}_{}_{}",
        document.document_id,
        range_start,
        range_end,
        resolved_edits.len()
    );
    let hunk_count = resolved_edits.len();
    let hunks = resolved_edits
        .into_iter()
        .enumerate()
        .map(|(index, edit)| InlineSelectionSuggestionHunk {
            id: format!("{id}_hunk_{}", index + 1),
            range_start: edit.range_start,
            range_end: edit.range_end,
            original_text: edit.original_text,
            replacement_text: edit.replacement_text,
            status: "pending".to_string(),
        })
        .collect::<Vec<_>>();

    InlineSelectionSuggestion {
        id: id.clone(),
        workflow: "assistant_chat".to_string(),
        title: if hunk_count > 1 {
            "Assistant edits staged".to_string()
        } else {
            "Assistant edit staged".to_string()
        },
        explanation: if explanation.trim().is_empty() {
            "Assistant proposed a document edit.".to_string()
        } else {
            explanation.trim().to_string()
        },
        range_start,
        range_end,
        original_text: hunks
            .iter()
            .map(|hunk| hunk.original_text.clone())
            .collect::<Vec<_>>()
            .join("\n\n"),
        replacement_text: hunks
            .iter()
            .map(|hunk| hunk.replacement_text.clone())
            .collect::<Vec<_>>()
            .join("\n\n"),
        hunks,
    }
}

/// Implements the action is stage text edit operation for Assistant chat.
fn action_is_stage_text_edit(action: &Value) -> bool {
    matches!(
        action_type(action).as_str(),
        "stage_manuscript_text" | "stage_document_text" | "stage_world_entry_text"
    )
}

/// Implements the action is context request operation for Assistant chat.
fn action_is_context_request(action: &Value) -> bool {
    // Inspect both spellings so an edit cannot hide a second conflicting type
    // behind the parser's normal preference for action_type. Validation rejects it.
    ["action_type", "type"].iter().any(|field| {
        matches!(
            action[*field].as_str().unwrap_or_default().trim().to_ascii_lowercase().as_str(),
            "request_context_documents" | "request_context_document" | "request_context"
        )
    })
}

/// Implements the action type operation for Assistant chat.
fn action_type(action: &Value) -> String {
    action
        .get("action_type")
        .or_else(|| action.get("type"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
        .to_lowercase()
}

/// Implements the unsupported action errors operation for Assistant chat.
fn unsupported_action_errors(actions: &[Value]) -> Vec<String> {
    actions
        .iter()
        .filter_map(|action| {
            let action_type = action_type(action);
            if action_type.is_empty()
                || action_type == "request_context_documents"
                || action_type == "request_context_document"
                || action_type == "request_context"
                || action_is_stage_text_edit(action)
            {
                return None;
            }

            Some(format!(
                "Assistant proposed unsupported action `{action_type}`; no project data was changed."
            ))
        })
        .collect()
}

/// Look for whole edit phrases in affirmative clauses. A constraint such as
/// "without editing" must not require a staged edit or widen the disclosure scope.
/// Keep independent requests on either side of a contrast or punctuation boundary.
fn requests_edit_phrase(question: &str, phrases: &[&str]) -> bool {
    let normalized = question.to_lowercase().replace('’', "'").replace(" but ", ",");
    normalized.split(['.', '!', '?', ',', ';', ':', '\n']).any(|clause| {
        let words = clause.split_whitespace().collect::<Vec<_>>();
        let mut affirmative = true;
        for (i, word) in words.iter().enumerate() {
            let removal = affirmative && *word == "no" && words.get(i + 1) == Some(&"longer");
            if matches!(*word, "without" | "avoid" | "never" | "don't" | "dont" | "not" | "no") {
                affirmative = false;
            }
            // These established removal requests contain their own negative.
            if !affirmative && !removal {
                continue;
            }
            if (*word == "make" && words.get(i + 1) == Some(&"sure"))
                || (i >= 3
                    && matches!(words[i - 3], "what" | "how")
                    && matches!(words[i - 2], "would" | "should" | "could")
                    && words[i - 1] == "you")
            {
                continue;
            }
            if phrases.iter().any(|phrase| {
                words[i..]
                    .iter()
                    .copied()
                    .take(phrase.split_whitespace().count())
                    .eq(phrase.split_whitespace())
            }) {
                return true;
            }
        }
        false
    })
}

/// Decide whether an answer with no proposed edit warrants a repair pass.
fn question_requests_document_edit(question: &str) -> bool {
    requests_edit_phrase(
        question,
        &[
            "revise",
            "rewrite",
            "revamp",
            "rework",
            "change",
            "edit",
            "update",
            "replace",
            "polish",
            "proofread",
            "copyedit",
            "copy edit",
            "line edit",
            "clean up",
            "clean-up",
            "expand",
            "condense",
            "shorten",
            "tighten",
            "make",
            "turn",
            "convert",
            "apply",
            "integrate",
            "incorporate",
            "retcon",
            "remove",
            "delete",
            "eliminate",
            "no longer",
            "should not exist",
            "must not exist",
        ],
    )
}

/// Identify whole-story revisions for route selection and the prose output reserve.
pub(crate) fn question_requests_broad_story_edit(question: &str) -> bool {
    requests_edit_phrase(
        question,
        &[
            "revamp the story",
            "revamp this story",
            "revamp the chapter",
            "revamp this chapter",
            "rewrite the story",
            "rewrite this story",
            "rewrite the chapter",
            "rewrite this chapter",
            "rework the story",
            "rework this story",
            "retcon the story",
            "retcon this story",
            "the story as",
            "the chapter as",
            "major changes",
            "big changes",
        ],
    )
}

/// Implements the question requests polish edit operation for Assistant chat.
fn question_requests_polish_edit(question: &str) -> bool {
    requests_edit_phrase(
        question,
        &[
            "polish",
            "proofread",
            "copyedit",
            "copy edit",
            "line edit",
            "line-edit",
            "clean up",
            "clean-up",
        ],
    )
}

/// Implements the question requests document wide edit operation for Assistant chat.
pub(crate) fn question_requests_document_wide_edit(question: &str) -> bool {
    let normalized = question.to_lowercase();
    if !question_requests_document_edit(question) {
        return false;
    }

    [
        "whole document",
        "entire document",
        "full document",
        "whole manuscript",
        "entire manuscript",
        "full manuscript",
        "whole chapter",
        "entire chapter",
        "full chapter",
        "whole story",
        "entire story",
        "full story",
        "whole text",
        "entire text",
        "full text",
        "the document",
        "this document",
        "the manuscript",
        "this manuscript",
        "the chapter",
        "this chapter",
        "the story",
        "this story",
        "the text",
        "this text",
        "all of the document",
        "all of this document",
        "all of the manuscript",
        "all of this manuscript",
        "all of the chapter",
        "all of this chapter",
        "all of the story",
        "all of this story",
        "all of the text",
        "all of this text",
        "apply them all",
        "apply it all",
    ]
    .iter()
    .any(|marker| normalized.contains(marker))
}

/// Implements the response looks like clarifying question operation for Assistant chat.
fn response_looks_like_clarifying_question(text: &str) -> bool {
    let trimmed = text.trim();
    if !trimmed.ends_with('?') {
        return false;
    }

    let normalized = trimmed.to_lowercase();
    [
        "which ",
        "what ",
        "where ",
        "how ",
        "do you want",
        "would you like",
        "should i",
        "can you clarify",
    ]
    .iter()
    .any(|marker| normalized.contains(marker))
}

/// Implements the should use decomposed broad rewrite operation for Assistant chat.
fn should_use_decomposed_broad_rewrite(
    question: &str,
    sampling_mode: AssistantSamplingMode,
    model_profile: Option<&ModelProfile>,
) -> bool {
    sampling_mode == AssistantSamplingMode::Drafting
        && question_requests_broad_story_edit(question)
        && select_large_task_route(LargeTaskRouteInput {
            workflow: LargeTaskWorkflow::AssistantBroadRewrite,
            model_profile,
            document_chars: 0,
            context_tokens: 0,
            request_kind: Some("broad_rewrite"),
        })
        .route_mode
            == "decomposed"
}

/// Implements the should use semantic broad markdown rewrite operation for Assistant chat.
fn should_use_semantic_broad_markdown_rewrite(
    question: &str,
    sampling_mode: AssistantSamplingMode,
    model_profile: Option<&ModelProfile>,
) -> bool {
    if sampling_mode != AssistantSamplingMode::Drafting
        || !question_requests_broad_story_edit(question)
    {
        return false;
    }

    model_profile.is_some() && !model_profile.is_some_and(profile_uses_large_task_decomposition)
}

/// Implements the should use broad markdown rewrite operation for Assistant chat.
fn should_use_broad_markdown_rewrite(
    question: &str,
    sampling_mode: AssistantSamplingMode,
    model_profile: Option<&ModelProfile>,
) -> bool {
    sampling_mode == AssistantSamplingMode::Drafting
        && question_requests_broad_story_edit(question)
        && !model_profile.is_some_and(profile_uses_large_task_decomposition)
}

/// Implements the should use active document markdown edit operation for Assistant chat.
fn should_use_active_document_markdown_edit(
    question: &str,
    sampling_mode: AssistantSamplingMode,
    model_profile: Option<&ModelProfile>,
) -> bool {
    if sampling_mode != AssistantSamplingMode::Drafting {
        return false;
    }

    let broad_story_edit = question_requests_broad_story_edit(question);
    let document_wide_edit = question_requests_document_wide_edit(question);
    if !(broad_story_edit || document_wide_edit) {
        return false;
    }

    if broad_story_edit && model_profile.is_some_and(profile_uses_large_task_decomposition) {
        return false;
    }

    true
}

/// Implements the should handle plain response as broad markdown operation for Assistant chat.
fn should_handle_plain_response_as_broad_markdown(
    question: &str,
    sampling_mode: AssistantSamplingMode,
    model_profile: Option<&ModelProfile>,
    mock_responses: &[String],
) -> bool {
    should_use_active_document_markdown_edit(question, sampling_mode, model_profile)
        || (!mock_responses.is_empty()
            && sampling_mode == AssistantSamplingMode::Drafting
            && (question_requests_broad_story_edit(question)
                || question_requests_document_wide_edit(question)))
}

/// Implements the staged edit coverage ratio operation for Assistant chat.
fn staged_edit_coverage_ratio(edit: &InlineSelectionSuggestion, content: &str) -> f32 {
    let document_chars = content.chars().count();
    if document_chars == 0 {
        return 1.0;
    }

    let edited_chars = edit
        .hunks
        .iter()
        .map(|hunk| hunk.range_end.saturating_sub(hunk.range_start))
        .sum::<usize>();
    edited_chars as f32 / document_chars as f32
}

/// Implements the validate stage action target operation for Assistant chat.
fn validate_stage_action_target(
    document: &crate::models::project_workspace::ProjectDocumentContent,
    action: &Value,
) -> Result<(), String> {
    if let Some(review_mode) = string_field(action, &["review_mode", "reviewMode"]) {
        let review_mode = review_mode.to_lowercase();
        if !matches!(review_mode.as_str(), "replace" | "stage" | "staged") {
            return Err(format!(
                "Assistant edit review mode `{review_mode}` is not supported yet."
            ));
        }
    }

    if let Some(story_id) =
        string_field(action, &["target_story_id", "targetStoryId", "story_id", "storyId"])
    {
        if story_id != document.story_id {
            return Err("Assistant can only stage chat edits for the currently active document."
                .to_string());
        }
    }

    if let Some(document_id) = string_field(
        action,
        &[
            "target_document_id",
            "targetDocumentId",
            "document_id",
            "documentId",
            "target_id",
            "targetId",
        ],
    ) {
        if document_id != document.document_id {
            return Err("Assistant can only stage chat edits for the currently active document."
                .to_string());
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::model_profile::TemperatureDefaults;

    /// Builds a local profile with the broad-rewrite decomposition flag set for routing tests.
    fn profile_with_decomposition(enabled: bool) -> ModelProfile {
        ModelProfile {
            id: "profile-local".to_string(),
            name: "Local".to_string(),
            model_service_address: "http://localhost:8001".to_string(),
            model_name: "local-model".to_string(),
            request_mode: "chat".to_string(),
            context_limit: 131_072,
            api_key: None,
            temperature_defaults: TemperatureDefaults::default(),
            decomposition_enabled: enabled,
            broad_rewrite_strategy: "full_document_markdown".to_string(),
            supports_json_response_format: true,
            structured_output_reliability: "unknown".to_string(),
            long_form_suitability: "unknown".to_string(),
            capability_notes: Vec::new(),
            capability_warnings: Vec::new(),
            compatibility_status: "untested".to_string(),
            created_at: String::new(),
            updated_at: String::new(),
            last_tested_at: None,
        }
    }

    /// Read-only answers should finish without a missing-edit retry, even for broad targets.
    #[test]
    fn gemma_read_only_questions_do_not_request_repairs() {
        for question in [
            "In the opening sentence, where is Mara and what color lantern does the manuscript give her? Answer in one short sentence without editing.",
            "Don't edit or rewrite the chapter. Where is Mara?",
            "Do not change the manuscript or polish the text.",
            "Who is the editor credited with the return journey?",
            "What would you change?",
            "Make sure to answer without edits.",
        ] {
            assert!(!question_requests_document_edit(question), "{question}");
            assert!(!question_requests_document_wide_edit(question), "{question}");
            assert!(!question_requests_broad_story_edit(question), "{question}");
            assert!(!question_requests_polish_edit(question), "{question}");
        }
        for question in [
            "Please edit the first line.",
            "Rewrite the chapter without changing the ending.",
            "Don't rewrite the story, just polish this line.",
            "Can you tighten the dialogue?",
            "The red lamp should not exist.",
        ] {
            assert!(question_requests_document_edit(question), "{question}");
        }
    }

    /// Verifies that the decomposition flag controls live broad-rewrite routing.
    #[test]
    fn decomposition_switch_controls_live_broad_rewrite_routing() {
        let question = "Need to revamp the story around a new premise.";
        let disabled = profile_with_decomposition(false);
        let enabled = profile_with_decomposition(true);
        let strategy_enabled = ModelProfile {
            broad_rewrite_strategy: "decomposed_sections".to_string(),
            ..disabled.clone()
        };

        assert!(!should_use_decomposed_broad_rewrite(
            question,
            AssistantSamplingMode::Drafting,
            Some(&disabled),
        ));
        assert!(should_use_decomposed_broad_rewrite(
            question,
            AssistantSamplingMode::Drafting,
            Some(&enabled),
        ));
        assert!(should_use_decomposed_broad_rewrite(
            question,
            AssistantSamplingMode::Drafting,
            Some(&strategy_enabled),
        ));
        assert!(!should_use_decomposed_broad_rewrite(
            question,
            AssistantSamplingMode::Editing,
            Some(&enabled),
        ));
        assert!(question_requests_broad_story_edit(
            "Need to revamp the story as Yuzuki is now the premise for the whole chapter."
        ));
        assert!(should_use_broad_markdown_rewrite(
            "Need to revamp the story as Yuzuki is now the premise for the whole chapter.",
            AssistantSamplingMode::Drafting,
            None,
        ));
        assert!(question_requests_document_edit("Polish the text"));
        assert!(!question_requests_broad_story_edit("Polish the text"));
        assert!(!should_use_broad_markdown_rewrite(
            "Polish the text",
            AssistantSamplingMode::Drafting,
            Some(&disabled),
        ));
        assert!(should_use_active_document_markdown_edit(
            "Polish the text",
            AssistantSamplingMode::Drafting,
            Some(&enabled),
        ));
        assert!(!should_use_active_document_markdown_edit(
            "Rewrite the bell beat.",
            AssistantSamplingMode::Drafting,
            Some(&enabled),
        ));
        assert!(!should_use_decomposed_broad_rewrite(
            "Polish the text",
            AssistantSamplingMode::Drafting,
            Some(&enabled),
        ));
    }
}

/// Implements the stage action range operation for Assistant chat.
fn stage_action_range(action: &Value) -> Option<(usize, usize)> {
    for field in ["target_range", "targetRange", "source_range", "sourceRange", "range"] {
        if let Some(range) = action.get(field) {
            let start = usize_field(range, &["start", "from", "range_start", "rangeStart"])?;
            let end = usize_field(range, &["end", "to", "range_end", "rangeEnd"])?;
            if start <= end {
                return Some((start, end));
            }
            return None;
        }
    }

    let start = usize_field(action, &["range_start", "rangeStart", "start", "from"])?;
    let end = usize_field(action, &["range_end", "rangeEnd", "end", "to"])?;
    (start <= end).then_some((start, end))
}

/// Implements the stage action replacement text operation for Assistant chat.
fn stage_action_replacement_text(action: &Value) -> Option<String> {
    [
        "replacement_text",
        "replacementText",
        "replacement",
        "new_text",
        "newText",
        "revised_text",
        "revisedText",
        "new_document_text",
        "newDocumentText",
        "revised_document_text",
        "revisedDocumentText",
        "manuscript_text",
        "manuscriptText",
        "document_text",
        "documentText",
        "text",
        "content",
    ]
    .iter()
    .find_map(|field| action.get(field).and_then(Value::as_str).map(ToString::to_string))
}

/// Implements the default local response operation for Assistant chat.
fn default_local_response(question: &str, request: &AssistantPreparedRequest) -> String {
    let text = format!(
        "Prepared assistant request for \"{}\" with {} context item(s).",
        question,
        request.context_candidates.len()
    );
    let response = StructuredResponse {
        workflow: WORKFLOW.to_string(),
        status: "success".to_string(),
        user_visible_text: text,
        proposed_actions: Vec::new(),
        metadata: empty_metadata("Prepared assistant request locally"),
        warnings: Vec::new(),
        errors: Vec::new(),
    };
    serde_json::to_string(&response).unwrap_or_else(|_| "{}".to_string())
}

/// Implements the write response recovery trace operation for Assistant chat.
fn write_response_recovery_trace(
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

/// Implements the required text operation for Assistant chat.
fn required_text(value: &str, message: &str) -> Result<String, String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        Err(message.to_string())
    } else {
        Ok(trimmed.to_string())
    }
}
