// Implements AI harness behavior for Assistant rewrite decomposition. Model output is parsed,
// repaired, traced, or staged so author content is never silently overwritten.
use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

use serde_json::{json, Value};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::models::ai_conversation::{AiConversation, AiMessage};
use crate::models::ai_harness_assistant_chat::{
    AssistantActiveDocument, AssistantChatRequest, AssistantChatResponse,
    AssistantDecomposedRewriteTrace, AssistantModelMessage, AssistantPreparedRequest,
    AssistantRetrievalStep, AssistantRewritePhaseTrace, AssistantRewriteSectionPlan,
    AssistantRewriteSectionTrace,
};
use crate::models::ai_harness_selection_edit::InlineSelectionSuggestion;
use crate::models::model_profile::ModelProfile;
use crate::models::project_workspace::ProjectDocumentContent;
use crate::models::structured_response::StructuredResponse;

use super::assistant_chat::{
    apply_requested_context_documents, build_document_catalog, checked_context_requests,
    semantic_contract_block, staged_edit_from_response, AssistantProgressReporter,
    SEMANTIC_REWRITE_CONTRACT_PROMPT, SEMANTIC_REWRITE_CONTRACT_WORKFLOW,
};
use super::context_assembly::{assemble_assistant_context, AssistantContextAssembly};
use super::document_sections::{
    bounded_sections, check_coverage, read_only_overlap, DocumentSection,
};
use super::model_connection_profiles::{
    send_chat_completion_with_options_and_timeout_detailed, ChatCompletionOptions,
};
use super::response_parser::parse_structured_response;

/// Defines the ANALYZE PROMPT constant used by Assistant rewrite decomposition.
const ANALYZE_PROMPT: &str = include_str!("../../../prompts/writing/assistant-rewrite-analyze.md");
/// Defines the BLUEPRINT PROMPT constant used by Assistant rewrite decomposition.
const BLUEPRINT_PROMPT: &str =
    include_str!("../../../prompts/writing/assistant-rewrite-blueprint.md");
/// Defines the PLAN PROMPT constant used by Assistant rewrite decomposition.
const PLAN_PROMPT: &str = include_str!("../../../prompts/writing/assistant-rewrite-plan.md");
/// Defines the SECTION PROMPT constant used by Assistant rewrite decomposition.
const SECTION_PROMPT: &str = include_str!("../../../prompts/writing/assistant-rewrite-section.md");
/// Defines the WORKFLOW constant used by Assistant rewrite decomposition.
const WORKFLOW: &str = "assistant_chat";
/// Defines the DECOMPOSED WORKFLOW constant used by Assistant rewrite decomposition.
const DECOMPOSED_WORKFLOW: &str = "assistant_decomposed_rewrite";
/// Defines the ANALYSIS CONTEXT PASSES constant used by Assistant rewrite decomposition.
const ANALYSIS_CONTEXT_PASSES: usize = 2;
/// Defines the BLUEPRINT REPAIR ATTEMPTS constant used by Assistant rewrite decomposition.
const BLUEPRINT_REPAIR_ATTEMPTS: usize = 1;
/// Defines the SECTION REPAIR ATTEMPTS constant used by Assistant rewrite decomposition.
const SECTION_REPAIR_ATTEMPTS: usize = 2;
/// Defines the DECOMPOSED TIMEOUT SECS constant used by Assistant rewrite decomposition.
const DECOMPOSED_TIMEOUT_SECS: u64 = 900;

/// Carries Decomposed Rewrite Input data across the Assistant rewrite decomposition backend
/// boundary.
pub struct DecomposedRewriteInput<'a> {
    pub root: &'a Path,
    pub request: AssistantChatRequest,
    pub question: String,
    pub context_limit: usize,
    pub model_profile: Option<&'a ModelProfile>,
    pub progress: AssistantProgressReporter,
}

/// Carries Decomposed Rewrite State data across the Assistant rewrite decomposition backend
/// boundary.
struct DecomposedRewriteState<'a> {
    root: &'a Path,
    working_request: AssistantChatRequest,
    question: String,
    context_limit: usize,
    model_profile: Option<&'a ModelProfile>,
    model_pass_count: usize,
    retrieval_steps: Vec<AssistantRetrievalStep>,
    phases: Vec<AssistantRewritePhaseTrace>,
    warnings: Vec<String>,
    errors: Vec<String>,
    progress: AssistantProgressReporter,
    section_progress: Option<DecomposedSectionProgress>,
}

/// Carries Decomposed Section Progress data across the Assistant rewrite decomposition backend
/// boundary.
#[derive(Clone)]
struct DecomposedSectionProgress {
    section_id: String,
    index: usize,
    total: usize,
    title: String,
}

/// Runs the multi-phase broad rewrite workflow for large assistant edits.
pub async fn run_decomposed_broad_rewrite(
    input: DecomposedRewriteInput<'_>,
) -> Result<AssistantChatResponse, String> {
    let mut state = DecomposedRewriteState {
        root: input.root,
        working_request: input.request,
        question: input.question,
        context_limit: input.context_limit,
        model_profile: input.model_profile,
        model_pass_count: 0,
        retrieval_steps: Vec::new(),
        phases: Vec::new(),
        warnings: Vec::new(),
        errors: Vec::new(),
        progress: input.progress,
        section_progress: None,
    };

    let mut assembly = assemble_assistant_context(
        state.root,
        &state.working_request,
        &state.question,
        state.context_limit,
        WORKFLOW,
    )?;
    let mut prepared_request = build_decomposed_prepared_request(
        "analyze",
        &assembly,
        &state.question,
        state.context_limit,
        state.model_profile,
        Vec::new(),
    );
    // Keep source-preserving partitions small enough for a plan, a local blueprint and a repair.
    // The final renderer rechecks every attempt, including variable model-produced instructions.
    let pinned = assembly
        .context_candidates
        .iter()
        .filter(|c| super::budget::required(c))
        .fold(0usize, |n, c| n.saturating_add(c.content.len()));
    let guidance_bytes = super::disclosure::writing_guidance().map_or(0, |text| text.len());
    let allowance = rewrite_section_allowance(
        state.context_limit, state.question.len().saturating_add(guidance_bytes), pinned,
    );
    let sections = bounded_sections(&assembly.document.content, allowance)?;
    if sections.len().saturating_mul(2).saturating_add(3) > 128 {
        return Err(
            "attempt_limit: narrow the proposed rewrite or use a larger verified window".into()
        );
    }
    if sections.is_empty() {
        return Ok(failure_response(
            &state,
            assembly,
            prepared_request,
            "The active document is empty, so there is nothing to rewrite.",
            Vec::new(),
        ));
    }

    let semantic_contract =
        run_semantic_contract_phase(&mut state, &assembly, &sections, &mut prepared_request)
            .await?;
    let analysis = run_analysis_phase(
        &mut state,
        &mut assembly,
        &sections,
        &mut prepared_request,
        semantic_contract.as_deref(),
    )
    .await?;
    let plan = run_plan_phase(
        &mut state,
        &assembly,
        &sections,
        analysis,
        &mut prepared_request,
        semantic_contract.as_deref(),
    )
    .await?;
    if plan.is_empty() {
        return Ok(failure_response(
            &state,
            assembly,
            prepared_request,
            "I could not identify any sections to rewrite for this request.",
            Vec::new(),
        ));
    }

    let (section_traces, actions) = run_section_rewrite_phase(
        &mut state,
        &assembly,
        &sections,
        &plan,
        &mut prepared_request,
        semantic_contract.as_deref(),
        None,
        "rewrite_sections",
    )
    .await?;
    super::operations::checkpoint()?;
    if let Err(reason) = check_coverage(
        &sections,
        section_traces.iter().filter(|t| t.status == "success").map(|t| t.section_id.as_str()),
    ) {
        state.errors.push(reason);
    }
    let mut parsed_response = assembled_structured_response(&state, &actions);
    let staged_edit = if state.errors.is_empty() {
        staged_edit_from_response(&assembly.document, &mut parsed_response, true)
    } else {
        parsed_response.status = "error".to_string();
        parsed_response.user_visible_text =
            "I could not stage a safe broad rewrite from the decomposed section results."
                .to_string();
        None
    };

    let status = if staged_edit.is_some() && parsed_response.errors.is_empty() {
        "success"
    } else {
        "error"
    };
    state.phases.push(AssistantRewritePhaseTrace {
        phase: "assemble".to_string(),
        status: status.to_string(),
        summary: if staged_edit.is_some() {
            format!("Assembled {} section rewrite(s) into staged diff hunks.", actions.len())
        } else {
            "No staged diff was assembled because validation failed.".to_string()
        },
    });
    state.progress.note(
        DECOMPOSED_WORKFLOW,
        "assemble",
        "Broad rewrite assembly complete",
        state.model_pass_count.saturating_add(1),
        Some(if staged_edit.is_some() {
            format!("Assembled {} section rewrite(s).", actions.len())
        } else {
            "No staged diff was assembled because validation failed.".to_string()
        }),
    );

    let trace = AssistantDecomposedRewriteTrace {
        status: status.to_string(),
        phases: state.phases.clone(),
        planned_sections: plan,
        section_traces,
        warnings: state.warnings.clone(),
        errors: state.errors.clone(),
    };

    Ok(build_decomposed_response(
        &state.question,
        assembly,
        prepared_request,
        parsed_response,
        state.retrieval_steps,
        staged_edit,
        Some(trace),
    ))
}

/// Builds the semantic contract that later rewrite phases must preserve.
async fn run_semantic_contract_phase(
    state: &mut DecomposedRewriteState<'_>,
    assembly: &AssistantContextAssembly,
    sections: &[DocumentSection],
    prepared_request: &mut AssistantPreparedRequest,
) -> Result<Option<String>, String> {
    *prepared_request = build_decomposed_prepared_request(
        "semantic-contract",
        assembly,
        &state.question,
        state.context_limit,
        state.model_profile,
        vec![sections_catalog_block(sections)],
    );
    let raw = state
        .next_model_response(prepared_request, ChatCompletionOptions::rewrite_planning())
        .await?;
    let response = parse_decomposed_response(&raw, SEMANTIC_REWRITE_CONTRACT_WORKFLOW);
    let block = semantic_contract_block(&response);
    state.phases.push(AssistantRewritePhaseTrace {
        phase: "semantic_contract".to_string(),
        status: if response.errors.is_empty() { "success" } else { "error" }.to_string(),
        summary: if response.errors.is_empty() {
            "Prepared semantic rewrite contract.".to_string()
        } else {
            format!("Semantic rewrite contract had errors: {}", response.errors.join("; "))
        },
    });
    Ok(Some(block))
}

/// Produces the analysis summary that guides broad rewrite planning.
async fn run_analysis_phase(
    state: &mut DecomposedRewriteState<'_>,
    assembly: &mut AssistantContextAssembly,
    sections: &[DocumentSection],
    prepared_request: &mut AssistantPreparedRequest,
    semantic_contract: Option<&str>,
) -> Result<Vec<String>, String> {
    let mut affected_section_ids = Vec::new();

    for pass_index in 0..ANALYSIS_CONTEXT_PASSES {
        let mut extra_blocks = vec![sections_catalog_block(sections)];
        if let Some(contract) = semantic_contract {
            extra_blocks.push(contract.to_string());
        }
        *prepared_request = build_decomposed_prepared_request(
            "analyze",
            assembly,
            &state.question,
            state.context_limit,
            state.model_profile,
            extra_blocks,
        );
        super::disclosure::verify_followups(
            &state.working_request.context_documents,
            &prepared_request.context_candidates,
        )?;
        let raw = state
            .next_model_response(prepared_request, ChatCompletionOptions::rewrite_planning())
            .await?;
        let response = parse_decomposed_response(&raw, "assistant_rewrite_analysis");
        let requested_documents = checked_context_requests(&response.proposed_actions)?;
        let catalog = build_document_catalog(&assembly.workspace);
        let (step, added_count) = apply_requested_context_documents(
            pass_index + 1,
            requested_documents,
            &catalog,
            &mut state.working_request.context_documents,
            &assembly.active_document.story_id,
            &assembly.active_document.document_id,
        );
        if step.is_some()
            && (added_count == 0 || pass_index + 1 == ANALYSIS_CONTEXT_PASSES)
            && super::disclosure::pinned_profile().is_some()
        {
            return Err(
                "context_unavailable: repeated, excluded, oversized or exhausted source request"
                    .into(),
            );
        }
        if let Some(mut step) = step {
            step.continued = added_count > 0 && pass_index + 1 < ANALYSIS_CONTEXT_PASSES;
            state.retrieval_steps.push(step);
        }
        if added_count > 0 && pass_index + 1 < ANALYSIS_CONTEXT_PASSES {
            *assembly = assemble_assistant_context(
                state.root,
                &state.working_request,
                &state.question,
                state.context_limit,
                WORKFLOW,
            )?;
            state.phases.push(AssistantRewritePhaseTrace {
                phase: "analyze".to_string(),
                status: "needs_context".to_string(),
                summary: "Loaded model-requested context before planning.".to_string(),
            });
            continue;
        }
        affected_section_ids = section_ids_from_metadata(&response.metadata);
        state.phases.push(AssistantRewritePhaseTrace {
            phase: "analyze".to_string(),
            status: "success".to_string(),
            summary: if affected_section_ids.is_empty() {
                "No explicit affected section list returned; planning will decide sections."
                    .to_string()
            } else {
                format!("Model marked {} affected section(s).", affected_section_ids.len())
            },
        });
        break;
    }

    Ok(affected_section_ids)
}

/// Produces the section rewrite plan used by the decomposition workflow.
async fn run_plan_phase(
    state: &mut DecomposedRewriteState<'_>,
    assembly: &AssistantContextAssembly,
    sections: &[DocumentSection],
    analysis_section_ids: Vec<String>,
    prepared_request: &mut AssistantPreparedRequest,
    semantic_contract: Option<&str>,
) -> Result<Vec<AssistantRewriteSectionPlan>, String> {
    let mut extra_blocks = vec![
        sections_catalog_block(sections),
        format!(
            "Analysis affected section ids:\n{}",
            if analysis_section_ids.is_empty() {
                "None".to_string()
            } else {
                analysis_section_ids.join(", ")
            }
        ),
    ];
    if let Some(contract) = semantic_contract {
        extra_blocks.push(contract.to_string());
    }
    *prepared_request = build_decomposed_prepared_request(
        "plan",
        assembly,
        &state.question,
        state.context_limit,
        state.model_profile,
        extra_blocks,
    );
    let raw = state
        .next_model_response(prepared_request, ChatCompletionOptions::rewrite_planning())
        .await?;
    let response = parse_decomposed_response(&raw, "assistant_rewrite_plan");
    let mut plan = section_plan_from_metadata(&response.metadata, sections);

    if plan.is_empty() {
        let selected = if analysis_section_ids.is_empty() {
            sections.iter().map(|section| section.id.clone()).collect::<Vec<_>>()
        } else {
            analysis_section_ids
        };
        plan = selected
            .into_iter()
            .filter_map(|section_id| section_by_id(sections, &section_id))
            .map(|section| plan_from_section(section, "Selected by broad rewrite analysis."))
            .collect();
        state
            .warnings
            .push("Recovered section plan from analysis or full document sections.".to_string());
    }

    // Each declared target must occur exactly once. A model may order its plan by
    // priority, but execution and assembly remain in source order.
    if response.metadata["sections"].as_array().is_some_and(|rows| rows.len() != plan.len()) {
        return Err("incomplete_coverage: unknown rewrite target".into());
    }
    plan.sort_by_key(|entry| entry.range_start);
    check_coverage(sections, plan.iter().map(|entry| entry.section_id.as_str()))?;
    state.phases.push(AssistantRewritePhaseTrace {
        phase: "plan".to_string(),
        status: if plan.is_empty() { "error" } else { "success" }.to_string(),
        summary: format!("Planned {} section rewrite(s).", plan.len()),
    });
    Ok(plan)
}

/// Rewrites one planned section and validates it against the contract.
async fn run_section_rewrite_phase(
    state: &mut DecomposedRewriteState<'_>,
    assembly: &AssistantContextAssembly,
    sections: &[DocumentSection],
    plan: &[AssistantRewriteSectionPlan],
    prepared_request: &mut AssistantPreparedRequest,
    semantic_contract: Option<&str>,
    initial_correction: Option<&str>,
    phase_name: &str,
) -> Result<(Vec<AssistantRewriteSectionTrace>, Vec<Value>), String> {
    let mut traces = Vec::new();
    let mut actions = Vec::new();
    let mut accepted_ranges = Vec::new();

    let total_sections = plan.len();
    for (section_index, section_plan) in plan.iter().enumerate() {
        let Some(section) = section_by_id(sections, &section_plan.section_id) else {
            traces.push(section_trace_from_plan(
                section_plan,
                "error",
                0,
                "Planned section was not found.",
                vec!["Planned section was not found.".to_string()],
            ));
            continue;
        };

        let blueprint = run_section_blueprint_phase(
            state,
            assembly,
            sections,
            section,
            section_plan,
            prepared_request,
            semantic_contract,
            initial_correction,
            section_index + 1,
            total_sections,
        )
        .await?;
        let mut correction: Option<String> = initial_correction.map(ToString::to_string);
        let mut validation_errors = Vec::new();
        let mut accepted_action = None;
        let mut attempts = 0;
        for attempt in 0..=SECTION_REPAIR_ATTEMPTS {
            attempts += 1;
            *prepared_request = build_decomposed_prepared_request(
                "section",
                assembly,
                &state.question,
                state.context_limit,
                state.model_profile,
                section_extra_blocks(
                    semantic_contract,
                    vec![
                        sections_catalog_block(sections),
                        blueprint.clone(),
                        target_section_block(
                            sections,
                            section,
                            section_plan,
                            correction.as_deref(),
                        ),
                        section_contract_check_block(),
                    ],
                ),
            );
            state.section_progress = Some(DecomposedSectionProgress {
                section_id: section.id.clone(),
                index: section_index + 1,
                total: total_sections,
                title: section.title.clone(),
            });
            let raw_result = state
                .next_model_response(prepared_request, broad_rewrite_options(state.model_profile))
                .await;
            state.section_progress = None;
            let raw = raw_result?;
            let response = parse_decomposed_response(&raw, WORKFLOW);
            let mut recovered_plain_text = false;
            let mut stage_actions = response
                .proposed_actions
                .iter()
                .filter(|action| action_type(action) == "stage_manuscript_text")
                .cloned()
                .collect::<Vec<_>>();
            if stage_actions.is_empty() {
                if let Some(action) = fallback_section_action_from_plain_text(
                    &raw,
                    &response,
                    section,
                    &mut state.warnings,
                ) {
                    recovered_plain_text = true;
                    stage_actions.push(action);
                }
            }
            canonicalize_section_stage_actions(section, &mut stage_actions);
            validation_errors = response_contract_errors(&response, recovered_plain_text);
            validation_errors.extend(validate_section_actions(
                &assembly.document,
                section,
                &stage_actions,
                &accepted_ranges,
            ));
            if validation_errors.is_empty() {
                accepted_action = stage_actions.first().cloned();
                break;
            }
            if attempt < SECTION_REPAIR_ATTEMPTS {
                correction = Some(format!(
                    "Your previous section edit was invalid: {}. Start over from the target section; do not patch the previous bad draft. Prefer returning only the complete revised target section text as plain Markdown. If you return JSON instead, return one corrected assistant_chat JSON response for only this section using this exact shape: {{\"workflow\":\"assistant_chat\",\"status\":\"success\",\"user_visible_text\":\"Section rewrite staged.\",\"proposed_actions\":[{{\"action_type\":\"stage_manuscript_text\",\"original_text\":\"<exact target section text>\",\"replacement_text\":\"<complete revised section text>\",\"review_mode\":\"replace\"}}],\"metadata\":{{}},\"warnings\":[],\"errors\":[]}}. Do not answer with validation JSON, do not put the replacement at the root, and do not nest the text fields inside a stage_manuscript_text object.",
                    validation_errors.join("; ")
                ));
            }
        }

        if let Some(action) = accepted_action {
            accepted_ranges.push((section.range_start, section.range_end));
            actions.push(action);
            traces.push(section_trace_from_section(
                section,
                "success",
                attempts,
                "Section rewrite validated.",
                Vec::new(),
            ));
        } else {
            state.errors.extend(validation_errors.clone());
            traces.push(section_trace_from_section(
                section,
                "error",
                attempts,
                "Section rewrite could not be validated.",
                validation_errors,
            ));
        }
    }

    state.phases.push(AssistantRewritePhaseTrace {
        phase: phase_name.to_string(),
        status: if actions.is_empty() { "error" } else { "success" }.to_string(),
        summary: format!(
            "Validated {} of {} planned section rewrite(s).",
            actions.len(),
            plan.len()
        ),
    });
    Ok((traces, actions))
}

/// Builds a focused blueprint for the section rewrite pass.
async fn run_section_blueprint_phase(
    state: &mut DecomposedRewriteState<'_>,
    assembly: &AssistantContextAssembly,
    sections: &[DocumentSection],
    section: &DocumentSection,
    section_plan: &AssistantRewriteSectionPlan,
    prepared_request: &mut AssistantPreparedRequest,
    semantic_contract: Option<&str>,
    initial_correction: Option<&str>,
    section_index: usize,
    section_total: usize,
) -> Result<String, String> {
    let fallback = fallback_section_blueprint(section_plan);
    let mut correction = initial_correction.map(ToString::to_string);
    let mut last_errors = Vec::new();
    for attempt in 0..=BLUEPRINT_REPAIR_ATTEMPTS {
        *prepared_request = build_decomposed_prepared_request(
            "blueprint",
            assembly,
            &state.question,
            state.context_limit,
            state.model_profile,
            section_extra_blocks(
                semantic_contract,
                vec![
                    sections_catalog_block(sections),
                    target_section_block(sections, section, section_plan, correction.as_deref()),
                    blueprint_contract_check_block(),
                ],
            ),
        );
        state.section_progress = Some(DecomposedSectionProgress {
            section_id: section.id.clone(),
            index: section_index,
            total: section_total,
            title: section.title.clone(),
        });
        let raw_result = state
            .next_model_response(prepared_request, ChatCompletionOptions::rewrite_planning())
            .await;
        state.section_progress = None;
        let raw = raw_result?;
        let response = parse_decomposed_response(&raw, "assistant_rewrite_blueprint");
        let Some(blueprint) = section_blueprint_from_metadata(&response.metadata) else {
            last_errors = vec!["Blueprint response did not include usable metadata.".to_string()];
            if attempt < BLUEPRINT_REPAIR_ATTEMPTS {
                correction = Some(format!(
                    "Your previous blueprint was invalid: {}. Return the required assistant_rewrite_blueprint JSON envelope with prose-free metadata arrays only.",
                    last_errors.join("; ")
                ));
            }
            continue;
        };

        last_errors = validate_section_blueprint(&blueprint);
        if last_errors.is_empty() {
            state.phases.push(AssistantRewritePhaseTrace {
                phase: "blueprint".to_string(),
                status: "success".to_string(),
                summary: format!("Prepared rewrite blueprint for {}.", section.id),
            });
            return Ok(format!("Validated section rewrite blueprint:\n{blueprint}"));
        }

        if attempt < BLUEPRINT_REPAIR_ATTEMPTS {
            correction = Some(format!(
                "Your previous blueprint was invalid: {}. Start over with a generic scene-function blueprint that uses metadata arrays only.",
                last_errors.join("; ")
            ));
        }
    }

    state.warnings.push(format!(
        "Recovered app-owned rewrite blueprint for {} after invalid model blueprint: {}",
        section.id,
        last_errors.join("; ")
    ));
    state.phases.push(AssistantRewritePhaseTrace {
        phase: "blueprint".to_string(),
        status: "fallback".to_string(),
        summary: format!("Recovered app-owned rewrite blueprint for {}.", section.id),
    });
    Ok(fallback)
}

/// The workflow determines each phase independently from provider responses.
impl DecomposedRewriteState<'_> {
    /// Consume the chosen phase only after composing its full, target-specific request.
    async fn next_model_response(
        &mut self,
        prepared_request: &AssistantPreparedRequest,
        options: ChatCompletionOptions,
    ) -> Result<String, String> {
        super::operations::checkpoint()?;
        self.model_pass_count += 1;
        let pass_number = self.model_pass_count;
        let task_name = decomposed_task_name(&prepared_request.instruction_template_id);
        let progress_task = self.progress.start_task(
            DECOMPOSED_WORKFLOW,
            &task_name,
            decomposed_task_label(&task_name, pass_number, self.section_progress.as_ref()),
            pass_number,
            None,
        );
        let Some(profile) = self.model_profile else {
            let error = "A model profile is required for decomposed broad rewrites.".to_string();
            progress_task.fail(error.clone());
            return Err(error);
        };

        let target = self.section_progress.as_ref().map(|section| section.section_id.clone());
        match super::model_client::phase(
            &task_name,
            target,
            send_chat_completion_with_options_and_timeout_detailed(
                profile,
                &prepared_request.messages,
                options,
                Duration::from_secs(DECOMPOSED_TIMEOUT_SECS),
                "Assistant broad rewrite phase timed out.",
            ),
        )
        .await
        {
            Ok(response) => {
                progress_task.complete(decomposed_transport_detail(
                    &response.transport,
                    &response.diagnostics,
                ));
                Ok(response.content)
            }
            Err(error) => {
                progress_task.fail(error.clone());
                Err(error)
            }
        }
    }
}

/// Implements the decomposed transport detail operation for Assistant rewrite decomposition.
fn decomposed_transport_detail(transport: &str, diagnostics: &[String]) -> String {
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

/// Implements the decomposed task name operation for Assistant rewrite decomposition.
fn decomposed_task_name(instruction_template_id: &str) -> String {
    instruction_template_id
        .strip_prefix("assistant-rewrite-")
        .unwrap_or(instruction_template_id)
        .trim_end_matches("-v1")
        .replace('-', "_")
}

/// Implements the decomposed task label operation for Assistant rewrite decomposition.
fn decomposed_task_label(
    task_name: &str,
    pass_number: usize,
    section_progress: Option<&DecomposedSectionProgress>,
) -> String {
    let label = match task_name {
        "semantic_contract" => "Preparing semantic rewrite contract",
        "analyze" => "Finding affected sections",
        "plan" => "Planning section rewrites",
        "blueprint" => "Preparing section blueprint",
        "section" => "Rewriting section",
        _ => "Running broad rewrite phase",
    };
    if let Some(progress) = section_progress {
        return format!(
            "{label} {}/{}: {} (pass {pass_number})",
            progress.index, progress.total, progress.title
        );
    }
    format!("{label} (pass {pass_number})")
}

/// Implements the build decomposed prepared request operation for Assistant rewrite
/// decomposition.
fn build_decomposed_prepared_request(
    phase: &str,
    assembly: &AssistantContextAssembly,
    question: &str,
    _context_limit: usize,
    model_profile: Option<&ModelProfile>,
    extra_blocks: Vec<String>,
) -> AssistantPreparedRequest {
    let document_catalog = build_document_catalog(&assembly.workspace);
    let catalog_block = document_catalog
        .iter()
        .map(|document| {
            format!(
                "- [{}] {}/{} | {} | status {} | pinned {}",
                document.document_type,
                document.story_id,
                document.document_id,
                document.title,
                document.status,
                document.pinned
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    // A bounded preview never copies the entire original back into a section prompt.
    let mut context_candidates = assembly.context_candidates.clone();
    let system_prompt = match phase {
        "semantic-contract" => SEMANTIC_REWRITE_CONTRACT_PROMPT,
        "analyze" => ANALYZE_PROMPT,
        "blueprint" => BLUEPRINT_PROMPT,
        "plan" => PLAN_PROMPT,
        _ => SECTION_PROMPT,
    };
    let render = |context_block: &str| {
        let mut user_content = format!(
            "Question:\n{question}\n\nActive document title:\n{}\n\nContext candidates:\n{}\n\nAvailable project documents:\n{}",
            assembly.active_document.title,context_block,if catalog_block.is_empty() {"None"} else {&catalog_block});
        for block in &extra_blocks {
            if !block.trim().is_empty() {
                user_content.push_str("\n\n");
                user_content.push_str(block);
            }
        }
        super::assistant_chat::creative::append_guidance(&mut user_content);
        user_content
    };
    let mut messages = vec![AssistantModelMessage {
        role: "system".into(),
        content: system_prompt.trim().to_owned(),
    }];
    let mut context_plan = assembly.context_plan.clone();
    context_plan.workflow = DECOMPOSED_WORKFLOW.to_owned();
    let options = if phase == "section" {
        broad_rewrite_options(model_profile)
    } else {
        ChatCompletionOptions::rewrite_planning()
    };
    super::budget::fit_rendered(
        &mut context_plan,
        &mut messages,
        &mut context_candidates,
        options.output_class,
        options.max_tokens,
        render,
    );

    AssistantPreparedRequest {
        workflow: DECOMPOSED_WORKFLOW.to_string(),
        instruction_template_id: format!("assistant-rewrite-{phase}-v1"),
        model_profile_id: model_profile.map(|profile| profile.id.clone()),
        model_profile_name: model_profile.map(|profile| profile.name.clone()),
        model_name: model_profile.map(|profile| profile.model_name.clone()),
        active_document: AssistantActiveDocument {
            story_id: assembly.active_document.story_id.clone(),
            document_id: assembly.active_document.document_id.clone(),
            title: assembly.active_document.title.clone(),
            excerpt: String::new(),
            word_count: assembly.active_document.word_count,
            scene_count: assembly.active_document.scene_count,
        },
        document_catalog,
        context_plan,
        context_candidates,
        messages,
    }
}

/// Implements the parse decomposed response operation for Assistant rewrite decomposition.
fn parse_decomposed_response(raw: &str, expected_workflow: &str) -> StructuredResponse {
    match parse_structured_response(raw) {
        Ok(mut response) => {
            if response.workflow != expected_workflow && expected_workflow != WORKFLOW {
                response.warnings.push(format!(
                    "Expected workflow {expected_workflow} but model returned {}.",
                    response.workflow
                ));
            }
            response
        }
        Err(error) => StructuredResponse {
            workflow: expected_workflow.to_string(),
            status: "error".to_string(),
            user_visible_text: format!("Could not parse broad rewrite phase response: {error}"),
            proposed_actions: Vec::new(),
            metadata: json!({ "summary": "Unparseable decomposed rewrite response" }),
            warnings: Vec::new(),
            errors: vec![error],
        },
    }
}

/// Implements the sections catalog block operation for Assistant rewrite decomposition.
fn sections_catalog_block(sections: &[DocumentSection]) -> String {
    let rows = sections
        .iter()
        .map(|section| {
            format!(
                "- {} | {} | chars {}..{} | {} words | source cue: {}",
                section.id,
                section.title,
                section.range_start,
                section.range_end,
                count_words(&section.text),
                section
                    .text
                    .lines()
                    .find(|line| !line.trim().is_empty() && !line.starts_with('#'))
                    .unwrap_or("")
                    .chars()
                    .take(36)
                    .collect::<String>()
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    format!("Detected document sections:\n{rows}")
}

/// Implements the target section block operation for Assistant rewrite decomposition.
fn target_section_block(
    sections: &[DocumentSection],
    section: &DocumentSection,
    plan: &AssistantRewriteSectionPlan,
    correction: Option<&str>,
) -> String {
    let index = sections.iter().position(|s| s.id == section.id).expect("validated target");
    let (before, after) = read_only_overlap(sections, index, 96);
    let mut block = format!(
        "Read-only neighbors (never rewrite):\nBefore: {before}\nAfter: {after}\n\nTarget section id:\n{}\n\nTarget section title:\n{}\n\nTarget section active-document char range:\n{}..{}\n\nRewrite reason:\n{}\n\nTarget section exact text:\n{}",
        section.id,
        section.title,
        section.range_start,
        section.range_end,
        plan.reason,
        section.text,
    );
    if let Some(correction) = correction {
        block.push_str("\n\nCorrection note:\n");
        block.push_str(correction);
    }
    block
}

/// Implements the section extra blocks operation for Assistant rewrite decomposition.
fn section_extra_blocks(semantic_contract: Option<&str>, mut blocks: Vec<String>) -> Vec<String> {
    if let Some(contract) = semantic_contract {
        blocks.insert(0, contract.to_string());
    }
    blocks
}

/// Implements the section contract check block operation for Assistant rewrite decomposition.
fn section_contract_check_block() -> String {
    "Section self-check before responding:\n- Preferred final output: only the complete revised target section text as plain Markdown.\n- If returning JSON instead, return exactly this envelope shape: workflow, status, user_visible_text, proposed_actions, metadata, warnings, errors.\n- JSON `proposed_actions` contains exactly one object with fields: `action_type`: `stage_manuscript_text`, `original_text`, `replacement_text`, `review_mode`: `replace`.\n- Do not put `stage_manuscript_text` at the root, and do not nest `original_text`/`replacement_text` inside a `stage_manuscript_text` object.\n- The JSON action's `original_text` is the exact target section text and `replacement_text` is the complete revised section.".to_string()
}

/// Implements the blueprint contract check block operation for Assistant rewrite
/// decomposition.
fn blueprint_contract_check_block() -> String {
    "Blueprint self-check before responding:\n- Return workflow `assistant_rewrite_blueprint`.\n- Do not write manuscript prose.\n- Do not propose staged edit actions.\n- Use metadata arrays for scene functions to remove, reassign, summarize, or rebuild.".to_string()
}

/// Implements the section blueprint from metadata operation for Assistant rewrite
/// decomposition.
fn section_blueprint_from_metadata(metadata: &Value) -> Option<String> {
    let mut rows = Vec::new();
    push_blueprint_array(
        &mut rows,
        "Remove scene functions",
        metadata,
        &["scene_functions_to_remove", "sceneFunctionsToRemove", "remove"],
    );
    push_blueprint_array(
        &mut rows,
        "Reassign scene functions",
        metadata,
        &["scene_functions_to_reassign", "sceneFunctionsToReassign", "reassign"],
    );
    push_blueprint_array(
        &mut rows,
        "Summarize as consequence or narration",
        metadata,
        &["scene_functions_to_summarize", "sceneFunctionsToSummarize", "summarize"],
    );
    push_blueprint_array(
        &mut rows,
        "Rebuild scene functions",
        metadata,
        &["scene_functions_to_rebuild", "sceneFunctionsToRebuild", "rebuild"],
    );
    if let Some(strategy) =
        string_field(metadata, &["revision_strategy", "revisionStrategy", "strategy"])
    {
        rows.push(format!("Revision strategy: {strategy}"));
    }
    (!rows.is_empty()).then(|| rows.join("\n"))
}

/// Implements the push blueprint array operation for Assistant rewrite decomposition.
fn push_blueprint_array(rows: &mut Vec<String>, label: &str, metadata: &Value, fields: &[&str]) {
    let values = array_strings(metadata, fields);
    if !values.is_empty() {
        rows.push(format!("{label}: {}", values.join("; ")));
    }
}

/// Implements the validate section blueprint operation for Assistant rewrite decomposition.
fn validate_section_blueprint(blueprint: &str) -> Vec<String> {
    let mut errors = Vec::new();
    if blueprint.trim().is_empty() {
        errors.push("Blueprint was empty.".to_string());
    }
    errors
}

/// Implements the fallback section blueprint operation for Assistant rewrite decomposition.
fn fallback_section_blueprint(section_plan: &AssistantRewriteSectionPlan) -> String {
    format!(
        "Validated section rewrite blueprint:\nPlan reason: {}\nRemove scene functions: any scene beat that no longer supports the requested broad rewrite.\nReassign scene functions: only when the action still belongs in the revised story logic.\nSummarize as consequence or narration: old exchanges or reactions that matter only as aftermath, habit, record, or emotional consequence.\nRebuild scene functions: beats whose old blocking cannot survive the requested premise.\nValid actor strategy: keep action grounded in the revised story logic; prefer deletion, consequence-summary, or new blocking over shallow relabeling."
        ,
        section_plan.reason
    )
}

/// Implements the section ids from metadata operation for Assistant rewrite decomposition.
fn section_ids_from_metadata(metadata: &Value) -> Vec<String> {
    array_strings(metadata, &["affected_section_ids", "affectedSectionIds", "section_ids"])
}

/// Implements the section plan from metadata operation for Assistant rewrite decomposition.
fn section_plan_from_metadata(
    metadata: &Value,
    sections: &[DocumentSection],
) -> Vec<AssistantRewriteSectionPlan> {
    let section_lookup =
        sections.iter().map(|section| (section.id.as_str(), section)).collect::<HashMap<_, _>>();
    metadata
        .get("sections")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|value| {
            let section_id = string_field(value, &["section_id", "sectionId", "id"])?;
            let section = section_lookup.get(section_id.as_str())?;
            let reason = string_field(value, &["reason"]).unwrap_or_else(|| {
                string_field(value, &["strategy"])
                    .unwrap_or_else(|| "Selected by broad rewrite plan.".to_string())
            });
            let mut reason_parts = vec![reason];
            if let Some(strategy) = string_field(value, &["strategy"]) {
                if !reason_parts.iter().any(|part| part == &strategy) {
                    reason_parts.push(format!("Strategy: {strategy}"));
                }
            }
            let required_changes = array_strings(value, &["required_changes", "requiredChanges"]);
            if !required_changes.is_empty() {
                reason_parts.push(format!("Required changes: {}", required_changes.join("; ")));
            }
            let forbidden_leftovers =
                array_strings(value, &["forbidden_leftovers", "forbiddenLeftovers"]);
            if !forbidden_leftovers.is_empty() {
                reason_parts
                    .push(format!("Forbidden leftovers: {}", forbidden_leftovers.join("; ")));
            }
            Some(plan_from_section(section, reason_parts.join("\n").as_str()))
        })
        .collect()
}

/// Implements the array strings operation for Assistant rewrite decomposition.
fn array_strings(value: &Value, fields: &[&str]) -> Vec<String> {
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

/// Implements the string field operation for Assistant rewrite decomposition.
fn string_field(value: &Value, fields: &[&str]) -> Option<String> {
    fields
        .iter()
        .find_map(|field| value.get(field).and_then(Value::as_str))
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string)
}

/// Implements the section by id operation for Assistant rewrite decomposition.
fn section_by_id<'a>(
    sections: &'a [DocumentSection],
    section_id: &str,
) -> Option<&'a DocumentSection> {
    sections.iter().find(|section| section.id == section_id)
}

/// Implements the plan from section operation for Assistant rewrite decomposition.
fn plan_from_section(section: &DocumentSection, reason: &str) -> AssistantRewriteSectionPlan {
    AssistantRewriteSectionPlan {
        section_id: section.id.clone(),
        title: section.title.clone(),
        range_start: section.range_start,
        range_end: section.range_end,
        reason: reason.to_string(),
    }
}

/// Implements the response contract errors operation for Assistant rewrite decomposition.
fn response_contract_errors(
    response: &StructuredResponse,
    recovered_plain_text: bool,
) -> Vec<String> {
    if recovered_plain_text {
        return Vec::new();
    }

    let mut errors = Vec::new();
    if response.workflow != WORKFLOW {
        errors.push(format!(
            "Expected workflow `{WORKFLOW}` for a section rewrite, got `{}`.",
            response.workflow
        ));
    }
    if !response.errors.is_empty() {
        errors.extend(response.errors.clone());
    }
    errors
}

/// Implements the canonicalize section stage actions operation for Assistant rewrite
/// decomposition.
fn canonicalize_section_stage_actions(section: &DocumentSection, actions: &mut [Value]) {
    for action in actions {
        if action_type(action) != "stage_manuscript_text" {
            continue;
        }
        if replacement_text_from_section_action(action).is_none() {
            continue;
        }
        if let Some(object) = action.as_object_mut() {
            object.insert("original_text".to_string(), Value::String(section.text.clone()));
            object.insert("review_mode".to_string(), Value::String("replace".to_string()));
        }
    }
}

/// Implements the replacement text from section action operation for Assistant rewrite
/// decomposition.
fn replacement_text_from_section_action(action: &Value) -> Option<String> {
    string_field(
        action,
        &["replacement_text", "replacementText", "new_text", "newText", "revised_text"],
    )
}

/// Implements the validate section actions operation for Assistant rewrite decomposition.
fn validate_section_actions(
    document: &ProjectDocumentContent,
    section: &DocumentSection,
    actions: &[Value],
    accepted_ranges: &[(usize, usize)],
) -> Vec<String> {
    let mut errors = Vec::new();
    if actions.len() != 1 {
        errors.push(format!(
            "Expected exactly one staged edit for {}, got {}.",
            section.id,
            actions.len()
        ));
        return errors;
    }

    let mut response = StructuredResponse {
        workflow: WORKFLOW.to_string(),
        status: "success".to_string(),
        user_visible_text: "Validating section edit.".to_string(),
        proposed_actions: actions.to_vec(),
        metadata: json!({}),
        warnings: Vec::new(),
        errors: Vec::new(),
    };
    let Some(staged) = staged_edit_from_response(document, &mut response, false) else {
        return response.errors;
    };
    let Some(hunk) = staged.hunks.first() else {
        return vec!["Section edit did not produce a hunk.".to_string()];
    };
    if hunk.range_start < section.range_start || hunk.range_end > section.range_end {
        errors.push(format!("Section edit for {} changed text outside its section.", section.id));
    }
    let section_text_matches = hunk.original_text == section.text
        || (hunk.range_start == section.range_start
            && hunk.original_text.trim_end() == section.text.trim_end());
    if !section_text_matches {
        errors.push(format!(
            "Section edit for {} must replace the complete target section.",
            section.id
        ));
    }
    if hunk.replacement_text.trim().is_empty() {
        errors.push(format!("Section edit for {} returned blank replacement text.", section.id));
    }
    if accepted_ranges.iter().any(|(start, end)| hunk.range_start < *end && *start < hunk.range_end)
    {
        errors.push(format!("Section edit for {} overlaps another accepted section.", section.id));
    }
    errors
}

/// Implements the fallback section action from plain text operation for Assistant rewrite
/// decomposition.
fn fallback_section_action_from_plain_text(
    raw: &str,
    response: &StructuredResponse,
    section: &DocumentSection,
    warnings: &mut Vec<String>,
) -> Option<Value> {
    let candidate = plain_section_replacement_candidate(raw)
        .or_else(|| plain_section_replacement_candidate(&response.user_visible_text))?;
    if !candidate_looks_like_rewritten_section(&candidate, section) {
        return None;
    }
    warnings.push(format!(
        "Recovered prose-only response as a bounded replacement for {}.",
        section.id
    ));
    Some(json!({
        "action_type": "stage_manuscript_text",
        "original_text": section.text,
        "replacement_text": candidate,
        "review_mode": "replace",
    }))
}

/// Implements the plain section replacement candidate operation for Assistant rewrite
/// decomposition.
fn plain_section_replacement_candidate(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty()
        || trimmed.starts_with('{')
        || trimmed.starts_with('[')
        || trimmed.contains("\"proposed_actions\"")
        || trimmed.contains("\"stage_manuscript_text\"")
        || trimmed.contains("\"workflow\"")
        || trimmed.contains("Could not parse broad rewrite phase response")
    {
        return None;
    }

    let unfenced = strip_markdown_fence(trimmed).trim().to_string();
    if unfenced.starts_with('{')
        || unfenced.starts_with('[')
        || unfenced.contains("\"proposed_actions\"")
        || unfenced.contains("\"stage_manuscript_text\"")
        || unfenced.contains("\"workflow\"")
        || unfenced.contains("Could not parse broad rewrite phase response")
    {
        return None;
    }
    (!unfenced.is_empty()).then_some(unfenced)
}

/// Implements the strip markdown fence operation for Assistant rewrite decomposition.
fn strip_markdown_fence(value: &str) -> String {
    let trimmed = value.trim();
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

/// Implements the candidate looks like rewritten section operation for Assistant rewrite
/// decomposition.
fn candidate_looks_like_rewritten_section(candidate: &str, section: &DocumentSection) -> bool {
    if candidate == section.text || candidate.split_whitespace().count() < 3 {
        return false;
    }
    let section_title = section.title.trim();
    if section_title.eq_ignore_ascii_case("Document") {
        return true;
    }
    candidate.contains(section_title)
        || candidate.starts_with('#')
        || !section.text.trim_start().starts_with('#')
}

/// Implements the action type operation for Assistant rewrite decomposition.
fn action_type(action: &Value) -> String {
    action
        .get("action_type")
        .or_else(|| action.get("type"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
        .to_lowercase()
}

/// Implements the assembled structured response operation for Assistant rewrite decomposition.
fn assembled_structured_response(
    state: &DecomposedRewriteState<'_>,
    actions: &[Value],
) -> StructuredResponse {
    StructuredResponse {
        workflow: WORKFLOW.to_string(),
        status: if actions.is_empty() { "error" } else { "success" }.to_string(),
        user_visible_text: if actions.is_empty() {
            "I could not stage a safe broad rewrite from the decomposed section results."
                .to_string()
        } else {
            format!("I decomposed the broad rewrite and staged {} section edit(s).", actions.len())
        },
        proposed_actions: actions.to_vec(),
        metadata: json!({
            "summary": "Decomposed broad Assistant rewrite",
            "decomposed": true,
        }),
        warnings: state.warnings.clone(),
        errors: state.errors.clone(),
    }
}

/// Implements the section trace from plan operation for Assistant rewrite decomposition.
fn section_trace_from_plan(
    plan: &AssistantRewriteSectionPlan,
    status: &str,
    attempts: usize,
    summary: &str,
    validation_errors: Vec<String>,
) -> AssistantRewriteSectionTrace {
    AssistantRewriteSectionTrace {
        section_id: plan.section_id.clone(),
        title: plan.title.clone(),
        range_start: plan.range_start,
        range_end: plan.range_end,
        status: status.to_string(),
        attempts,
        summary: summary.to_string(),
        validation_errors,
    }
}

/// Implements the section trace from section operation for Assistant rewrite decomposition.
fn section_trace_from_section(
    section: &DocumentSection,
    status: &str,
    attempts: usize,
    summary: &str,
    validation_errors: Vec<String>,
) -> AssistantRewriteSectionTrace {
    AssistantRewriteSectionTrace {
        section_id: section.id.clone(),
        title: section.title.clone(),
        range_start: section.range_start,
        range_end: section.range_end,
        status: status.to_string(),
        attempts,
        summary: summary.to_string(),
        validation_errors,
    }
}

/// Implements the failure response operation for Assistant rewrite decomposition.
fn failure_response(
    state: &DecomposedRewriteState<'_>,
    assembly: AssistantContextAssembly,
    prepared_request: AssistantPreparedRequest,
    message: &str,
    section_traces: Vec<AssistantRewriteSectionTrace>,
) -> AssistantChatResponse {
    let parsed_response = StructuredResponse {
        workflow: WORKFLOW.to_string(),
        status: "error".to_string(),
        user_visible_text: message.to_string(),
        proposed_actions: Vec::new(),
        metadata: json!({ "summary": "Decomposed broad rewrite failed safely" }),
        warnings: state.warnings.clone(),
        errors: vec![message.to_string()],
    };
    let trace = AssistantDecomposedRewriteTrace {
        status: "error".to_string(),
        phases: state.phases.clone(),
        planned_sections: Vec::new(),
        section_traces,
        warnings: state.warnings.clone(),
        errors: vec![message.to_string()],
    };
    build_decomposed_response(
        &state.question,
        assembly,
        prepared_request,
        parsed_response,
        state.retrieval_steps.clone(),
        None,
        Some(trace),
    )
}

/// Implements the build decomposed response operation for Assistant rewrite decomposition.
fn build_decomposed_response(
    question: &str,
    assembly: AssistantContextAssembly,
    prepared_request: AssistantPreparedRequest,
    parsed_response: StructuredResponse,
    retrieval_steps: Vec<AssistantRetrievalStep>,
    staged_edit: Option<InlineSelectionSuggestion>,
    decomposed_rewrite: Option<AssistantDecomposedRewriteTrace>,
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
        decomposed_rewrite,
        workspace: assembly.workspace,
    }
}

/// Implements the now rfc3339 operation for Assistant rewrite decomposition.
fn now_rfc3339() -> String {
    OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_else(|_| "1970-01-01T00:00:00Z".to_string())
}

/// Implements the count words operation for Assistant rewrite decomposition.
fn count_words(content: &str) -> usize {
    content
        .split_whitespace()
        .filter(|word| word.chars().any(|character| character.is_alphanumeric()))
        .count()
}

/// Implements the broad rewrite options operation for Assistant rewrite decomposition.
fn broad_rewrite_options(profile: Option<&ModelProfile>) -> ChatCompletionOptions {
    profile.map(ChatCompletionOptions::broad_markdown_rewrite).unwrap_or(ChatCompletionOptions {
        output_class: crate::models::context::OutputClass::Prose,
        temperature: 0.45,
        top_p: Some(0.85),
        seed: None,
        max_tokens: Some(12_288),
        json_response: false,
    })
}
/// Conservative initial cap for a section. Keep room for evolving planning context and
/// the response. Admission still validates every final prompt, including repair text.
pub fn rewrite_section_allowance(window: usize, question_bytes: usize, pin_bytes: usize) -> usize {
    let reserve =
        super::budget::plan_budget(window, 0, crate::models::context::OutputClass::Prose, None);
    let fixed = SECTION_PROMPT
        .len()
        .saturating_add(question_bytes)
        .saturating_add(pin_bytes)
        .saturating_add(reserve.margin)
        .saturating_add(reserve.minimum)
        .saturating_add(1024);
    window.saturating_sub(fixed) / 2
}
