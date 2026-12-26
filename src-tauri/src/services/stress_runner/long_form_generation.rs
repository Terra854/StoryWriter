// Implements stress-harness behavior for Long form generation. Runs write explicit artifacts
// and keep generated projects separate from normal author workflows.
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

use super::{
    accounting::{account, record_attempts},
    coordinator::{output_root, Coordinator},
};
use crate::models::harness_execution::ExecutionMode;
use crate::models::stress_runner_long_form_generation::RunnerExecution;
use crate::services::ai_harness::request_identity::fingerprint;
use serde::Serialize;
use serde_json::json;
use uuid::Uuid;

use crate::models::document_store_create_chapters::CreateChapterRequest;
use crate::models::stress_runner_decomposition::{
    StressHarnessAggregationSummary, StressHarnessPhaseArtifact, StressHarnessPhaseTrace,
    StressHarnessResumePoint,
};
use crate::models::stress_runner_long_form_generation::{
    LongFormContextChoice, LongFormContextCombination, LongFormGenerationRequest,
    LongFormGenerationResult, LongFormGenerationScenario, LongFormModelProfileInput,
    LongFormQualityFinding, LongFormRunOutputs, LongFormRunStatus, LongFormRunStep,
    LongFormRunSummary,
};
use crate::models::stress_runner_story_quality::{
    StoryQualityDocumentInput, StoryQualityEvaluationRequest,
};
use crate::models::world_store_create_world_categories::CreateWorldCategoryRequest;
use crate::models::world_store_create_world_entries::CreateWorldEntryRequest;
use crate::services::ai_harness::large_task_routing::{
    select_large_task_route_for_profile, LargeTaskProfileRouteInput, LargeTaskWorkflow,
};
use crate::services::document_store::create_chapters::create_chapter;
use crate::services::project_store::manifest_repository::{read_manifest, write_manifest};
use crate::services::project_store::project_lifecycle::{
    create_project, now_rfc3339, save_document,
};
use crate::services::stress_runner::step_store::{write_durable_step, DurableStep};
use crate::services::stress_runner::story_quality::evaluate_story_quality;
use crate::services::world_store::create_world_categories::create_world_category;
use crate::services::world_store::create_world_entries::create_world_entry;

/// Defines the WORKFLOW CREATE FIXTURE constant used by Long form generation.
const WORKFLOW_CREATE_FIXTURE: &str = "create_fixture";
/// Defines the WORKFLOW OUTLINE STORY constant used by Long form generation.
const WORKFLOW_OUTLINE_STORY: &str = "outline_story";
/// Defines the WORKFLOW CHAPTER PLAN constant used by Long form generation.
const WORKFLOW_CHAPTER_PLAN: &str = "chapter_plan";
/// Defines the WORKFLOW DRAFT CHAPTERS constant used by Long form generation.
const WORKFLOW_DRAFT_CHAPTERS: &str = "draft_chapters";
/// Defines the WORKFLOW CONTINUITY AUDIT constant used by Long form generation.
const WORKFLOW_CONTINUITY_AUDIT: &str = "continuity_audit";
/// Defines the WORKFLOW REVISE CHAPTERS constant used by Long form generation.
const WORKFLOW_REVISE_CHAPTERS: &str = "revise_chapters";
/// Defines the WORKFLOW QUALITY EVALUATE constant used by Long form generation.
const WORKFLOW_QUALITY_EVALUATE: &str = "quality_evaluate";
/// Defines the WORKFLOW COMPATIBILITY REPORT constant used by Long form generation.
const WORKFLOW_COMPATIBILITY_REPORT: &str = "compatibility_report";

/// Implements the run long form generation harness operation for Long form generation.
pub fn run_long_form_generation_harness(
    request: LongFormGenerationRequest,
) -> Result<LongFormGenerationResult, String> {
    run_with_execution(request, None)
}

/// Run one scenario with explicit provenance. Legacy calls remain offline regardless of address.
pub fn run_with_execution(
    request: LongFormGenerationRequest,
    execution: Option<RunnerExecution>,
) -> Result<LongFormGenerationResult, String> {
    if request.scenario.is_some() == request.scenario_path.is_some() || request.resume {
        return Err("choose_one_scenario_or_explicit_continuation".into());
    }
    if request.max_chapters == Some(0)
        || request.max_words == Some(0)
        || request.max_chapters.is_some_and(|count| count > 10_000)
    {
        return Err("invalid_scenario_limits".into());
    }
    let scenario = load_scenario(&request)?;
    validate_scenario(&scenario)?;
    let chapter_titles = chapter_titles(&scenario, request.max_chapters);
    super::coordinator::validate(execution.as_ref())?;
    let output_root = output_root(&request.output_dir)?;
    let coordinator = Coordinator::new(execution.as_ref(), chapter_titles.len())?;
    let run_id = Uuid::new_v4().to_string();
    execute_run(
        request,
        scenario,
        chapter_titles,
        coordinator,
        execution.is_none(),
        output_root,
        run_id.clone(),
    )
    .map_err(|_| format!("run_failed:{run_id}"))
}

/// Reopen only operator-generated paths and the frozen fixture. Never execute a legacy report.
pub fn continue_saved(
    input: crate::models::stress_runner_batch::ContinueRun,
) -> Result<LongFormGenerationResult, String> {
    use super::step_store::{confined, RunStore};
    let report = std::path::absolute(&input.report).map_err(|_| "invalid_report_path")?;
    let root = report
        .parent()
        .filter(|p| p.file_name().is_some_and(|n| n == "reports"))
        .and_then(Path::parent)
        .ok_or("invalid_report_path")?;
    let id = report
        .file_name()
        .and_then(|n| n.to_str())
        .and_then(|n| n.strip_suffix("-run.json"))
        .ok_or("invalid_report_path")?;
    let run_id = Uuid::parse_str(id).map_err(|_| "invalid_report_id")?.to_string();
    if run_id != id {
        return Err("invalid_report_id".into());
    }
    let run_root = confined(root, &format!("runs/{run_id}"))?;
    let mut store = RunStore::open(&run_root, &run_id)?;
    let path = confined(root, &format!("reports/{run_id}-run.json"))?;
    let prior = super::batch::read_run_report(path.to_str().ok_or("invalid_path")?)?;
    if prior.run_id != run_id
        || prior.run_status.run_id != run_id
        || prior.schema_version != 1
        || prior.mode != Some(store.state.execution.mode)
        || !prior.run_status.can_resume
        || !matches!(prior.status.as_str(), "partial" | "running" | "uncertain")
        || prior.project_path != store.state.project_path
        || prior.outputs.run_report_path != path_string(&report)
    {
        return Err("incompatible_report".into());
    }
    let project = Path::new(&store.state.project_path);
    if project.parent() != Some(root.join("fixtures").as_path())
        || !read_manifest(project)?.is_test_artifact
        || confined(
            root,
            &format!(
                "fixtures/{}",
                project.file_name().and_then(|s| s.to_str()).ok_or("invalid_project")?
            ),
        )? != project
    {
        return Err("incompatible_fixture".into());
    }
    let request = store.state.request.clone();
    if std::path::absolute(&request.output_dir).map_err(|_| "invalid_output")? != root {
        return Err("output_path_changed".into());
    }
    let scenario = load_scenario(&request)?;
    let titles = chapter_titles(&scenario, request.max_chapters);
    store.check_inputs(&scenario, titles.len())?;
    let options = &store.state.execution;
    if options.mode == ExecutionMode::Live {
        if options.confirm_endpoint != input.confirm_endpoint
            || options.runtime_manifest.as_deref().map(Path::new)
                != input.runtime_manifest.as_deref()
            || options.model_file.as_deref().map(Path::new) != input.model_file.as_deref()
        {
            return Err("runtime_mismatch".into());
        }
    } else if input.confirm_endpoint.is_some()
        || input.model_file.is_some()
        || input.runtime_manifest.is_some()
    {
        return Err("unexpected_live_options".into());
    }
    // Check the operator's local evidence before contacting even the metadata endpoints.
    store.verify_runtime(&prior.runtime)?;
    store.reconcile()?;
    if prior.totals.completed_tasks > store.state.completed.len()
        || prior.run_status.total_steps != titles.len()
    {
        return Err("checkpoint_report_mismatch".into());
    }
    store.check_retry(input.retry_uncertain.as_deref())?;
    let mut coordinator = Coordinator::new(Some(&store.state.execution), titles.len())?;
    store.verify_runtime(&coordinator.runtime())?;
    coordinator.restore(store, input.retry_uncertain.as_deref())?;
    execute_run(request, scenario, titles, coordinator, false, root.into(), run_id.clone())
        .map_err(|_| format!("run_failed:{run_id}"))
}

/// Once a run ID is allocated, report that ID on failure without forwarding raw I/O errors or paths.
fn execute_run(
    request: LongFormGenerationRequest,
    scenario: LongFormGenerationScenario,
    chapter_titles: Vec<String>,
    mut coordinator: Coordinator,
    legacy: bool,
    output_root: PathBuf,
    run_id: String,
) -> Result<LongFormGenerationResult, String> {
    let overall_started = Instant::now();
    let mode = coordinator.mode;
    let mut route_selection = select_large_task_route_for_profile(
        LargeTaskWorkflow::LongFormGeneration,
        profile_route_input(request.model_profile.as_ref()),
        estimated_generation_chars(&scenario, request.max_words),
        estimated_context_tokens(&scenario),
        Some("long_form_generation"),
    );
    // The default simulated profile uses section processing for the three-target exercise.
    if mode == ExecutionMode::Replay && request.model_profile.is_none() && chapter_titles.len() > 2
    {
        route_selection.route_mode = "decomposed".into();
        route_selection.reason = "Simulated profile processing planned sections.".into();
    }
    let route_mode = route_selection.route_mode.clone();
    let run_root = output_root.join("runs").join(&run_id);
    let fixtures_root = output_root.join("fixtures");
    let evaluations_root = output_root.join("evaluations");
    let reports_root = output_root.join("reports");
    let resuming = coordinator.store.is_some();
    if !resuming {
        fs::create_dir(&run_root).map_err(|error| error.to_string())?;
    }
    let trace_path = run_root.join("trace.jsonl");
    let run_report_path = reports_root.join(format!("{run_id}-run.json"));
    let project_path = if let Some(store) = coordinator.store.as_ref() {
        store.state.project_path.clone()
    } else {
        let project_name = format!("{} Stress {}", scenario.name, &run_id[run_id.len() - 8..]);
        let project = create_project(&fixtures_root, &project_name)?;
        mark_project_as_test_artifact(&project.path)?;
        if mode != ExecutionMode::Synthetic {
            let mut store = super::step_store::RunStore::start(
                &run_root,
                &run_id,
                &project.path,
                &request,
                &scenario,
                coordinator.options.as_ref().ok_or("missing_execution")?,
                chapter_titles.len(),
            )?;
            store.pin_runtime(&coordinator.runtime())?;
            coordinator.store = Some(store);
        }
        project.path
    };

    let mut steps = Vec::new();
    let mut context_choices = Vec::new();
    let mut warnings = Vec::new();
    if legacy {
        warnings.push("Legacy call without mode. Using synthetic execution.".into());
    }
    if mode == ExecutionMode::Synthetic {
        warnings.push("Synthetic run. Only deterministic harness prose was used. Model compatibility is unverified.".into());
    }
    let mut manuscript_paths = Vec::new();
    let mut evaluation_documents = Vec::new();
    let mut generated_word_count = 0;
    let mut phase_trace = Vec::new();
    let mut phase_artifacts = Vec::new();

    if !resuming {
        seed_worldbuilding(&project_path, &scenario, &trace_path, &mut steps)?;
        write_outline(&project_path, &scenario, &trace_path, &mut steps)?;
        if route_mode == "decomposed" {
            record_phase(
            &run_root,
            &trace_path,
            &mut phase_trace,
            &mut phase_artifacts,
            &route_mode,
            overall_started,
            PhaseRecord {
                id: "outline",
                label: "Outline",
                summary: "Scenario premise, genre, workflows, and seeded worldbuilding were accepted for generation.",
                changed_dimension: Some("prompt_strategy"),
                payload: json!({
                    "scenario_id": scenario.id,
                    "genre": scenario.genre,
                    "premise": scenario.story_plan.as_ref().map(|plan| plan.premise.as_str()).unwrap_or("Synthetic long-form stress scenario"),
                    "workflows": &scenario.workflows,
                }),
            },
        )?;
        }

        append_trace(
            &trace_path,
            &json!({
                "step": WORKFLOW_CHAPTER_PLAN,
                "status": "completed",
                "chapter_count": chapter_titles.len(),
                "target_words": capped_target_words(&scenario, request.max_words),
            }),
        )?;
        steps.push(completed_step(WORKFLOW_CHAPTER_PLAN, "Planned chapter sequence", None));
        if route_mode == "decomposed" {
            record_phase(
                &run_root,
                &trace_path,
                &mut phase_trace,
                &mut phase_artifacts,
                &route_mode,
                overall_started,
                PhaseRecord {
                    id: "chapter_plan",
                    label: "Chapter Plan",
                    summary: "Chapter count and target budget were split before prose drafting.",
                    changed_dimension: Some("route_selection"),
                    payload: json!({
                        "chapter_titles": &chapter_titles,
                        "target_words": capped_target_words(&scenario, request.max_words),
                        "route_reason": &route_selection.reason,
                    }),
                },
            )?;
            record_phase(
                &run_root,
                &trace_path,
                &mut phase_trace,
                &mut phase_artifacts,
                &route_mode,
                overall_started,
                PhaseRecord {
                    id: "scene_plan",
                    label: "Scene Plan",
                    summary: "Scene-level drafting context was assigned for each chapter.",
                    changed_dimension: Some("context_strategy"),
                    payload: json!({
                        "chapters": chapter_titles
                            .iter()
                            .enumerate()
                            .map(|(index, title)| {
                                let document_id = format!("chapter-{}", index + 1);
                                let choice = context_choice_for_chapter(&scenario, index + 1, &document_id);
                                json!({
                                    "chapter_number": index + 1,
                                    "title": title,
                                    "context_mode": choice.context_mode,
                                    "included": choice.included,
                                })
                            })
                            .collect::<Vec<_>>(),
                    }),
                },
            )?;
        }
    } else {
        let prior =
            super::batch::read_run_report(run_report_path.to_str().ok_or("invalid_report_path")?)?;
        steps = prior.steps.into_iter().filter(|s| !s.id.starts_with("draft_chapter_")).collect();
        phase_trace = prior.phase_trace;
        phase_artifacts = prior.phase_artifacts;
    }
    // The report exists before the first intent so a crash during a send remains inspectable.
    if !resuming && coordinator.store.is_some() {
        let pending = LongFormGenerationResult {
            schema_version: 1,
            runtime: coordinator.runtime(),
            mode: Some(mode),
            status: "running".into(),
            run_id: run_id.clone(),
            route_mode: route_mode.clone(),
            route_reason: route_selection.reason.clone(),
            project_path: project_path.clone(),
            steps: steps.clone(),
            phase_trace: phase_trace.clone(),
            phase_artifacts: phase_artifacts.clone(),
            totals: account(mode, chapter_titles.len(), &[]),
            tasks: vec![],
            run_status: LongFormRunStatus {
                run_id: run_id.clone(),
                status: "running".into(),
                current_step: "draft_chapters".into(),
                completed_steps: 0,
                total_steps: chapter_titles.len(),
                current_document_id: None,
                word_count_generated: 0,
                last_trace_id: None,
                can_resume: true,
            },
            outputs: LongFormRunOutputs {
                manuscript_paths: vec![],
                trace_path: path_string(&trace_path),
                evaluation_path: String::new(),
                compatibility_report_path: String::new(),
                run_report_path: path_string(&run_report_path),
            },
            summary: LongFormRunSummary {
                word_count: 0,
                chapters: 0,
                structured_response_success_rate: None,
                quality_score: 0.0,
                continuity_issues_open: 0,
            },
            synthetic_inputs: false,
            scenario_revision: String::new(),
            source_revision: String::new(),
            evidence_revision: String::new(),
            scoring_revision: String::new(),
            prompt_revision: String::new(),
            retrieval_policy: String::new(),
            model_identity: String::new(),
            settings_revision: String::new(),
            case_outputs: Default::default(),
            reason: None,
            aggregation_summary: Default::default(),
            safe_resume_point: None,
            context_choices: vec![],
            quality_findings: vec![],
            warnings: vec![],
        };
        super::step_store::publish(&run_report_path, &pending)?;
    }
    let per_chapter_target =
        per_chapter_target_words(&scenario, request.max_words, chapter_titles.len());
    for (index, title) in chapter_titles.iter().enumerate() {
        let chapter_number = index + 1;
        if let Some(done) = coordinator.store.as_ref().and_then(|s| s.state.completed.get(index)) {
            // Restore committed sections without calling the provider or writing the document again.
            let path = super::step_store::confined(Path::new(&project_path), &done.relative_path)?;
            let content = fs::read_to_string(path).map_err(|_| "missing_output")?;
            if fingerprint(&content)? != done.digest {
                return Err("changed_output".into());
            }
            generated_word_count += done.word_count;
            manuscript_paths.push(done.relative_path.clone());
            evaluation_documents.push(StoryQualityDocumentInput {
                document_id: done.document_id.clone(),
                title: title.clone(),
                content,
            });
            context_choices.push(context_choice_for_chapter(
                &scenario,
                chapter_number,
                &done.document_id,
            ));
            steps.push(completed_step(
                &done.task.task_id,
                &format!("Drafted {title}"),
                Some(done.relative_path.clone()),
            ));
            continue;
        }
        let premise = scenario.story_plan.as_ref().map_or("", |plan| plan.premise.as_str());
        let prompt = crate::services::ai_harness::instruction_packs::chapter_prompt(
            chapter_number,
            title,
            per_chapter_target,
            premise,
        );
        let content =
            coordinator.draft(&request, &scenario, &route_mode, chapter_number, &prompt, || {
                generated_chapter_text(&scenario, title, chapter_number, per_chapter_target)
            })?;
        let Some(content) = content else {
            break;
        };
        let document_id = if chapter_number == 1 {
            "chapter-1".to_string()
        } else {
            create_chapter(CreateChapterRequest {
                project_path: project_path.clone(),
                story_id: Some("story-main".to_string()),
                title: title.clone(),
                kind: "chapter".to_string(),
                status: "draft".to_string(),
            })?
            .document
            .id
        };
        let saved = save_document(&project_path, "story-main", &document_id, &content)?;
        generated_word_count += saved.word_count;
        let relative_path = format!("stories/story-main/manuscript/{document_id}.md");
        manuscript_paths.push(relative_path.clone());
        evaluation_documents.push(StoryQualityDocumentInput {
            document_id: document_id.clone(),
            title: title.clone(),
            content,
        });

        let context_choice = context_choice_for_chapter(&scenario, chapter_number, &document_id);
        context_choices.push(context_choice.clone());
        append_trace(
            &trace_path,
            &json!({
                "step": WORKFLOW_DRAFT_CHAPTERS,
                "status": "completed",
                "document_id": document_id,
                "chapter_number": chapter_number,
                "word_count": saved.word_count,
                "context_choice": context_choice,
                "prompt": super::prompt_library::chapter_provenance(
                    &prompt, &scenario, &context_choice, &request, mode, &route_mode,
                )?,
                "mode":mode,
            }),
        )?;
        steps.push(completed_step(
            &format!("draft_chapter_{chapter_number:02}"),
            &format!("Drafted {title}"),
            Some(relative_path.clone()),
        ));
        if coordinator.commit(&document_id, &relative_path, saved.word_count)? {
            break;
        }
    }
    coordinator.finish();
    let runtime = coordinator.runtime();
    let mut totals = account(mode, chapter_titles.len(), &coordinator.tasks);
    totals.preflight_contacts = runtime["preflight_contacts"].as_u64().unwrap_or(0) as usize;
    totals.counting_contacts = runtime["counting_contacts"].as_u64().unwrap_or(0) as usize;
    let status = match coordinator.reason.as_deref() {
        None => "completed",
        Some("cancelled") => "cancelled",
        Some(_) if manuscript_paths.is_empty() => "failed",
        Some(_) => "partial",
    };
    let compatibility_report_path = reports_root.join(format!("{run_id}-compatibility.json"));
    let mut known: LongFormGenerationScenario = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/stress/long-form-generation-harness.scenario.json"
    ))
    .map_err(|_| "invalid_builtin_scenario")?;
    let case_outputs = manuscript_paths
        .iter()
        .enumerate()
        .map(|(i, path)| (format!("chapter-{}", i + 1), path.clone()))
        .collect();
    let mut revision_source = scenario.clone();
    revision_source.context_combinations.clear();
    let safe_context =
        scenario.context_combinations.iter().all(|c| known.context_combinations.contains(c));
    known.context_combinations.clear();
    let identity = (
        revision_source == known && safe_context,
        fingerprint(&revision_source)?,
        fingerprint(&(
            &revision_source.story_plan,
            &revision_source.fixture,
            request.max_chapters,
            request.max_words,
        ))?,
        fingerprint(&(&scenario.evaluation_goals, scenario.fixture.intentional_contradictions))?,
        "evidence-1".to_string(),
        super::prompt_library::chapter_revision()?,
        fingerprint(&scenario.context_combinations)?,
        runtime["model_alias"]
            .as_str()
            .map(str::to_owned)
            .or_else(|| request.model_profile.as_ref().map(|p| p.model_name.clone()))
            .unwrap_or_else(|| {
                if mode == ExecutionMode::Replay {
                    "artificial-replay".into()
                } else {
                    "synthetic".into()
                }
            }),
        fingerprint(&(
            request
                .model_profile
                .as_ref()
                .map(|p| (&p.broad_rewrite_strategy, p.context_limit, p.decomposition_enabled)),
            &route_mode,
            &runtime["effective_window"],
            &runtime["settings"],
        ))?,
    );
    if let Some(reason) = coordinator.reason.as_ref() {
        warnings.push(reason.clone());
        // Never score incomplete text, invent missing sections or issue a compatibility verdict.
        let result = LongFormGenerationResult {
            schema_version: 1,
            runtime: coordinator.runtime(),
            mode: Some(mode),
            synthetic_inputs: identity.0,
            scenario_revision: identity.1,
            source_revision: identity.2,
            evidence_revision: identity.3,
            scoring_revision: identity.4,
            prompt_revision: identity.5,
            retrieval_policy: identity.6,
            model_identity: identity.7,
            settings_revision: identity.8,
            case_outputs,
            reason: coordinator.reason.clone(),
            status: status.into(),
            run_id: run_id.clone(),
            route_mode,
            route_reason: route_selection.reason,
            project_path: project_path,
            run_status: LongFormRunStatus {
                run_id: run_id.clone(),
                status: status.into(),
                current_step: "draft_chapters".into(),
                completed_steps: manuscript_paths.len(),
                total_steps: chapter_titles.len(),
                current_document_id: None,
                word_count_generated: generated_word_count,
                last_trace_id: None,
                can_resume: reason == "replay_interrupted",
            },
            summary: LongFormRunSummary {
                word_count: generated_word_count,
                chapters: manuscript_paths.len(),
                structured_response_success_rate: totals.model_success_rate,
                quality_score: 0.0,
                continuity_issues_open: 0,
            },
            outputs: LongFormRunOutputs {
                manuscript_paths,
                trace_path: path_string(&trace_path),
                evaluation_path: String::new(),
                compatibility_report_path: String::new(),
                run_report_path: path_string(&run_report_path),
            },
            totals,
            tasks: coordinator.tasks,
            steps,
            phase_trace,
            phase_artifacts,
            aggregation_summary: Default::default(),
            safe_resume_point: None,
            context_choices,
            quality_findings: vec![],
            warnings,
        };
        record_attempts(&trace_path, &result)?;
        super::step_store::publish(&run_report_path, &result)?;
        return Ok(result);
    }
    if route_mode == "decomposed" {
        record_phase(
            &run_root,
            &trace_path,
            &mut phase_trace,
            &mut phase_artifacts,
            &route_mode,
            overall_started,
            PhaseRecord {
                id: "scene_draft",
                label: "Scene Draft",
                summary: "Chapter drafts were generated as bounded pieces before final assembly.",
                changed_dimension: Some("prompt_strategy"),
                payload: json!({
                    "document_count": manuscript_paths.len(),
                    "word_count": generated_word_count,
                    "manuscript_paths": &manuscript_paths,
                }),
            },
        )?;
    }

    let mut quality_findings = quality_findings(&scenario, &chapter_titles);
    let continuity_issues_open = quality_findings
        .iter()
        .filter(|finding| finding.category == "continuity" && finding.severity != "Info")
        .count();

    append_trace(
        &trace_path,
        &json!({
            "step": WORKFLOW_CONTINUITY_AUDIT,
            "status": "completed",
            "open_issues": continuity_issues_open,
        }),
    )?;
    steps.push(completed_step(WORKFLOW_CONTINUITY_AUDIT, "Recorded continuity findings", None));
    if route_mode == "decomposed" {
        record_phase(
            &run_root,
            &trace_path,
            &mut phase_trace,
            &mut phase_artifacts,
            &route_mode,
            overall_started,
            PhaseRecord {
                id: "local_continuity_check",
                label: "Local Continuity Check",
                summary: "Continuity findings were checked locally before revision planning.",
                changed_dimension: Some("validation_policy"),
                payload: json!({
                    "open_issues": continuity_issues_open,
                    "findings": &quality_findings,
                }),
            },
        )?;
    }
    append_trace(
        &trace_path,
        &json!({
            "step": WORKFLOW_REVISE_CHAPTERS,
            "status": "completed",
            "revision_policy": "diagnostic-only",
        }),
    )?;
    steps.push(completed_step(WORKFLOW_REVISE_CHAPTERS, "Prepared diagnostic revision pass", None));
    if route_mode == "decomposed" {
        record_phase(
            &run_root,
            &trace_path,
            &mut phase_trace,
            &mut phase_artifacts,
            &route_mode,
            overall_started,
            PhaseRecord {
                id: "revision",
                label: "Revision",
                summary: "Revision remained diagnostic-only for deterministic harness output.",
                changed_dimension: Some("validation_policy"),
                payload: json!({
                    "revision_policy": "diagnostic-only",
                    "continuity_issues_open": continuity_issues_open,
                }),
            },
        )?;
    }

    let quality_evaluation = evaluate_story_quality(StoryQualityEvaluationRequest {
        run_id: run_id.clone(),
        rubric_version: "story-quality-v1".to_string(),
        evaluator_type: "automated_local_rubric".to_string(),
        output_dir: path_string(&output_root),
        genre: scenario.genre.clone(),
        evaluation_goals: scenario.evaluation_goals.clone(),
        model_profile: request.model_profile.clone(),
        documents: evaluation_documents,
    })?;
    warnings.extend(quality_evaluation.warnings.clone());
    quality_findings.extend(quality_evaluation.findings.iter().map(|finding| {
        LongFormQualityFinding {
            id: finding.id.clone(),
            severity: finding.severity.clone(),
            category: finding.dimension.clone(),
            message: finding.message.clone(),
            document_id: finding.document_id.clone(),
        }
    }));

    let summary = LongFormRunSummary {
        word_count: generated_word_count,
        chapters: chapter_titles.len(),
        structured_response_success_rate: totals.model_success_rate,
        quality_score: quality_evaluation.overall_score,
        continuity_issues_open,
    };
    let evaluation_path = quality_evaluation
        .report_path
        .as_ref()
        .map(PathBuf::from)
        .unwrap_or_else(|| evaluations_root.join(format!("{run_id}.json")));
    append_trace(
        &trace_path,
        &json!({
            "step": WORKFLOW_QUALITY_EVALUATE,
            "status": "completed",
            "quality_score": summary.quality_score,
            "rubric_version": quality_evaluation.rubric_version,
            "report_path": path_string(&evaluation_path),
        }),
    )?;
    steps.push(completed_step(
        WORKFLOW_QUALITY_EVALUATE,
        "Wrote quality evaluation",
        Some(path_string(&evaluation_path)),
    ));

    let aggregation_summary = aggregation_summary(&quality_findings);
    write_json_file(
        &compatibility_report_path,
        &json!({
            "run_id": run_id,
            "scenario_id": scenario.id,
            "schema_version":1, "mode":mode, "totals":totals, "runtime":runtime,
            "route_mode": &route_selection.route_mode,
            "route_reason": &route_selection.reason,
            "aggregation_summary": &aggregation_summary,
            "structured_response_success_rate": summary.structured_response_success_rate,
            "long_form_stability": if mode==ExecutionMode::Live {"completed"}else{"unverified"},
            "known_limitations": warnings,
        }),
    )?;
    append_trace(
        &trace_path,
        &json!({
            "step": WORKFLOW_COMPATIBILITY_REPORT,
            "status": "completed",
            "report_path": path_string(&compatibility_report_path),
        }),
    )?;
    steps.push(completed_step(
        WORKFLOW_COMPATIBILITY_REPORT,
        "Wrote compatibility report",
        Some(path_string(&compatibility_report_path)),
    ));

    if route_mode == "decomposed" {
        record_phase(
            &run_root,
            &trace_path,
            &mut phase_trace,
            &mut phase_artifacts,
            &route_mode,
            overall_started,
            PhaseRecord {
                id: "assembly",
                label: "Assembly",
                summary: "Phase artifacts, quality evaluation, compatibility report, and generated manuscript paths were assembled.",
                changed_dimension: Some("validation_policy"),
                payload: json!({
                    "manuscript_paths": &manuscript_paths,
                    "evaluation_path": path_string(&evaluation_path),
                    "compatibility_report_path": path_string(&compatibility_report_path),
                    "quality_score": summary.quality_score,
                }),
            },
        )?;
    } else {
        phase_trace.push(StressHarnessPhaseTrace {
            phase_id: "direct_generation".to_string(),
            phase_label: "Direct generation".to_string(),
            route_mode: route_mode.clone(),
            status: "completed".to_string(),
            elapsed_task_ms: overall_started.elapsed().as_millis() as u64,
            elapsed_overall_ms: overall_started.elapsed().as_millis() as u64,
            artifact_path: Some(path_string(&trace_path)),
            safe_resume_point: Some(WORKFLOW_COMPATIBILITY_REPORT.to_string()),
            changed_dimension: Some("route_selection".to_string()),
            summary: "Direct harness route completed without decomposed phase artifacts."
                .to_string(),
        });
    }
    let safe_resume_point = phase_artifacts.last().map(|artifact| StressHarnessResumePoint {
        step_id: artifact.phase_id.clone(),
        phase_id: artifact.phase_id.clone(),
        artifact_path: artifact.artifact_path.clone(),
    });
    let run_status = LongFormRunStatus {
        run_id: run_id.clone(),
        status: "completed".to_string(),
        current_step: WORKFLOW_COMPATIBILITY_REPORT.to_string(),
        completed_steps: steps.len(),
        total_steps: steps.len(),
        current_document_id: Some(
            manuscript_paths
                .last()
                .and_then(|path| path.rsplit('/').next())
                .unwrap_or("chapter-1.md")
                .trim_end_matches(".md")
                .to_string(),
        ),
        word_count_generated: generated_word_count,
        last_trace_id: Some(WORKFLOW_COMPATIBILITY_REPORT.to_string()),
        can_resume: false,
    };
    let outputs = LongFormRunOutputs {
        manuscript_paths,
        trace_path: path_string(&trace_path),
        evaluation_path: path_string(&evaluation_path),
        compatibility_report_path: path_string(&compatibility_report_path),
        run_report_path: path_string(&run_report_path),
    };
    let result = LongFormGenerationResult {
        schema_version: 1,
        runtime: runtime.clone(),
        mode: Some(mode),
        synthetic_inputs: identity.0,
        scenario_revision: identity.1,
        source_revision: identity.2,
        evidence_revision: identity.3,
        scoring_revision: identity.4,
        prompt_revision: identity.5,
        retrieval_policy: identity.6,
        model_identity: identity.7,
        settings_revision: identity.8,
        case_outputs,
        totals,
        tasks: coordinator.tasks,
        reason: None,
        run_id,
        status: "completed".to_string(),
        route_mode,
        route_reason: route_selection.reason,
        project_path: project_path,
        outputs,
        summary,
        run_status,
        steps,
        phase_trace,
        phase_artifacts,
        aggregation_summary,
        safe_resume_point,
        context_choices,
        quality_findings,
        warnings,
    };
    record_attempts(&trace_path, &result)?;
    super::step_store::publish(&run_report_path, &result)?;
    Ok(result)
}

/// Carries Phase Record data across the Long form generation backend boundary.
struct PhaseRecord {
    id: &'static str,
    label: &'static str,
    summary: &'static str,
    changed_dimension: Option<&'static str>,
    payload: serde_json::Value,
}

/// Implements the record phase operation for Long form generation.
fn record_phase(
    run_root: &Path,
    trace_path: &Path,
    phase_trace: &mut Vec<StressHarnessPhaseTrace>,
    phase_artifacts: &mut Vec<StressHarnessPhaseArtifact>,
    route_mode: &str,
    overall_started: Instant,
    record: PhaseRecord,
) -> Result<(), String> {
    let phase_started = Instant::now();
    let phase_root = run_root.join("phases");
    let artifact_path = phase_root.join(format!("{}.json", record.id));
    let durable_root = run_root.join("resume");
    let artifact_value = json!({
        "phase_id": record.id,
        "phase_label": record.label,
        "route_mode": route_mode,
        "status": "completed",
        "summary": record.summary,
        "changed_dimension": record.changed_dimension,
        "payload": record.payload,
    });
    write_json_file(&artifact_path, &artifact_value)?;
    let artifact_path_string = path_string(&artifact_path);
    let durable_path = write_durable_step(
        &durable_root,
        &DurableStep {
            id: record.id.to_string(),
            status: "completed".to_string(),
            completed_at: Some(now_rfc3339()),
            route_mode: Some(route_mode.to_string()),
            artifact_path: Some(artifact_path_string.clone()),
            safe_resume_point: Some(record.id.to_string()),
            summary: Some(record.summary.to_string()),
        },
    )?;
    append_trace(
        trace_path,
        &json!({
            "step": "decomposed_phase",
            "phase_id": record.id,
            "phase_label": record.label,
            "route_mode": route_mode,
            "status": "completed",
            "artifact_path": artifact_path_string,
            "durable_step_path": durable_path,
            "safe_resume_point": record.id,
            "summary": record.summary,
        }),
    )?;
    let elapsed_task_ms = phase_started.elapsed().as_millis() as u64;
    let elapsed_overall_ms = overall_started.elapsed().as_millis() as u64;
    phase_trace.push(StressHarnessPhaseTrace {
        phase_id: record.id.to_string(),
        phase_label: record.label.to_string(),
        route_mode: route_mode.to_string(),
        status: "completed".to_string(),
        elapsed_task_ms,
        elapsed_overall_ms,
        artifact_path: Some(artifact_path_string.clone()),
        safe_resume_point: Some(record.id.to_string()),
        changed_dimension: record.changed_dimension.map(ToString::to_string),
        summary: record.summary.to_string(),
    });
    phase_artifacts.push(StressHarnessPhaseArtifact {
        phase_id: record.id.to_string(),
        artifact_path: artifact_path_string,
        summary: record.summary.to_string(),
    });
    Ok(())
}

/// Implements the profile route input operation for Long form generation.
fn profile_route_input(
    profile: Option<&LongFormModelProfileInput>,
) -> Option<LargeTaskProfileRouteInput<'_>> {
    profile.map(|profile| LargeTaskProfileRouteInput {
        decomposition_enabled: profile.decomposition_enabled,
        broad_rewrite_strategy: profile.broad_rewrite_strategy.as_str(),
        context_limit: profile.context_limit,
    })
}

/// Implements the estimated generation chars operation for Long form generation.
fn estimated_generation_chars(
    scenario: &LongFormGenerationScenario,
    max_words: Option<usize>,
) -> usize {
    capped_target_words(scenario, max_words).saturating_mul(6)
}

/// Implements the estimated context tokens operation for Long form generation.
fn estimated_context_tokens(scenario: &LongFormGenerationScenario) -> usize {
    scenario.fixture.required_categories.len().saturating_mul(600)
        + scenario.context_combinations.len().saturating_mul(400)
        + scenario.evaluation_goals.len().saturating_mul(200)
}

/// Implements the aggregation summary operation for Long form generation.
fn aggregation_summary(findings: &[LongFormQualityFinding]) -> StressHarnessAggregationSummary {
    let high_count = findings.iter().filter(|finding| finding.severity == "High").count();
    let warning_count = findings.iter().filter(|finding| finding.severity == "Warning").count();
    let info_count = findings.iter().filter(|finding| finding.severity == "Info").count();
    StressHarnessAggregationSummary {
        finding_count: findings.len(),
        high_count,
        warning_count,
        info_count,
        duplicate_findings_removed: 0,
        summary: format!(
            "{} finding(s): {high_count} high, {warning_count} warning, {info_count} info.",
            findings.len()
        ),
    }
}

/// Implements the load scenario operation for Long form generation.
fn load_scenario(
    request: &LongFormGenerationRequest,
) -> Result<LongFormGenerationScenario, String> {
    if let Some(scenario) = request.scenario.clone() {
        return Ok(scenario);
    }
    let scenario_path = request
        .scenario_path
        .as_deref()
        .map(str::trim)
        .filter(|path| !path.is_empty())
        .ok_or_else(|| "Long-form generation requires a scenario or scenario path.".to_string())?;
    let contents = fs::read_to_string(scenario_path).map_err(|error| error.to_string())?;
    serde_json::from_str(&contents).map_err(|error| error.to_string())
}

/// Implements the validate scenario operation for Long form generation.
fn validate_scenario(scenario: &LongFormGenerationScenario) -> Result<(), String> {
    if scenario.id.trim().is_empty() {
        return Err("Scenario id is required.".to_string());
    }
    if scenario.name.trim().is_empty() {
        return Err("Scenario name is required.".to_string());
    }
    if scenario.target_length_words == 0 {
        return Err("Scenario target length must be greater than zero.".to_string());
    }
    Ok(())
}

/// Implements the seed worldbuilding operation for Long form generation.
fn seed_worldbuilding(
    project_path: &str,
    scenario: &LongFormGenerationScenario,
    trace_path: &Path,
    steps: &mut Vec<LongFormRunStep>,
) -> Result<(), String> {
    let categories = if scenario.fixture.required_categories.is_empty() {
        vec!["characters".to_string(), "locations".to_string(), "conflicts".to_string()]
    } else {
        scenario.fixture.required_categories.clone()
    };
    for (index, category) in categories.iter().enumerate() {
        let category_response = create_world_category(CreateWorldCategoryRequest {
            project_path: project_path.to_string(),
            name: title_case(category),
            plural_name: Some(title_case(category)),
            icon_key: category_icon(category),
            accent_color: category_color(index),
        })?;
        create_world_entry(CreateWorldEntryRequest {
            project_path: project_path.to_string(),
            category_id: category_response.category.id,
            name: format!("{} Seed {}", title_case(category), index + 1),
            status: "canon".to_string(),
            summary: format!(
                "Stress fixture {} seeded for {} with {} density.",
                category,
                scenario.name,
                empty_fallback(&scenario.worldbuilding_density, "medium")
            ),
        })?;
    }
    append_trace(
        trace_path,
        &json!({
            "step": WORKFLOW_CREATE_FIXTURE,
            "status": "completed",
            "categories": categories,
            "fixture_mode": &scenario.fixture.mode,
            "seed": &scenario.fixture.seed,
        }),
    )?;
    steps.push(completed_step(
        WORKFLOW_CREATE_FIXTURE,
        "Created test-artifact project and worldbuilding seeds",
        None,
    ));
    Ok(())
}

/// Implements the write outline operation for Long form generation.
fn write_outline(
    project_path: &str,
    scenario: &LongFormGenerationScenario,
    trace_path: &Path,
    steps: &mut Vec<LongFormRunStep>,
) -> Result<(), String> {
    let outline_path =
        Path::new(project_path).join("stories").join("story-main").join("outline.json");
    write_json_file(
        &outline_path,
        &json!({
            "scenario_id": scenario.id,
            "genre": scenario.genre,
            "premise": scenario.story_plan.as_ref().map(|plan| plan.premise.as_str()).unwrap_or("Synthetic long-form stress scenario"),
            "workflows": &scenario.workflows,
        }),
    )?;
    append_trace(
        trace_path,
        &json!({
            "step": WORKFLOW_OUTLINE_STORY,
            "status": "completed",
            "outline_path": outline_path,
        }),
    )?;
    steps.push(completed_step(
        WORKFLOW_OUTLINE_STORY,
        "Wrote scenario outline",
        Some(path_string(&outline_path)),
    ));
    Ok(())
}

/// Implements the chapter titles operation for Long form generation.
fn chapter_titles(
    scenario: &LongFormGenerationScenario,
    max_chapters: Option<usize>,
) -> Vec<String> {
    let requested = max_chapters.unwrap_or_else(|| {
        if let Some(plan) = &scenario.story_plan {
            if !plan.chapter_titles.is_empty() {
                return plan.chapter_titles.len();
            }
        }
        let estimated = scenario.target_length_words.div_ceil(2_500);
        estimated.clamp(1, 20)
    });
    let count = requested.max(1);
    let mut titles =
        scenario.story_plan.as_ref().map(|plan| plan.chapter_titles.clone()).unwrap_or_default();
    if titles.is_empty() {
        titles = (1..=count).map(|index| format!("Chapter {index}")).collect();
    }
    titles.truncate(count);
    while titles.len() < count {
        titles.push(format!("Chapter {}", titles.len() + 1));
    }
    titles
}

/// Implements the capped target words operation for Long form generation.
fn capped_target_words(scenario: &LongFormGenerationScenario, max_words: Option<usize>) -> usize {
    max_words.map_or(scenario.target_length_words, |max| scenario.target_length_words.min(max))
}

/// Implements the per chapter target words operation for Long form generation.
fn per_chapter_target_words(
    scenario: &LongFormGenerationScenario,
    max_words: Option<usize>,
    chapter_count: usize,
) -> usize {
    (capped_target_words(scenario, max_words) / chapter_count.max(1)).max(120)
}

/// Implements the generated chapter text operation for Long form generation.
fn generated_chapter_text(
    scenario: &LongFormGenerationScenario,
    chapter_title: &str,
    chapter_number: usize,
    target_words: usize,
) -> String {
    let premise = scenario
        .story_plan
        .as_ref()
        .map(|plan| empty_fallback(&plan.premise, "the stress-test premise"))
        .unwrap_or("the stress-test premise");
    let genre = empty_fallback(&scenario.genre, "long-form fiction");
    let seed = empty_fallback(&scenario.fixture.seed, "deterministic-seed");
    let mut paragraphs = vec![format!("# {chapter_title}\n")];
    let mut generated_words = word_count(&paragraphs.join("\n"));
    let mut beat = 1;
    while generated_words < target_words {
        let paragraph = format!(
            "Scene beat {beat} of chapter {chapter_number} tests {genre} continuity through {premise}. The seeded worldbuilding reference `{seed}` remains visible while the protagonist makes a concrete choice, faces a consequence, and leaves a traceable hook for the next harness pass."
        );
        generated_words += word_count(&paragraph);
        paragraphs.push(paragraph);
        beat += 1;
    }
    paragraphs.join("\n\n")
}

/// Implements the context choice for chapter operation for Long form generation.
fn context_choice_for_chapter(
    scenario: &LongFormGenerationScenario,
    chapter_number: usize,
    document_id: &str,
) -> LongFormContextChoice {
    let combination = scenario
        .context_combinations
        .get((chapter_number - 1) % scenario.context_combinations.len().max(1))
        .cloned()
        .unwrap_or_else(default_context_combination);
    LongFormContextChoice {
        step_id: format!("draft_chapter_{chapter_number:02}"),
        document_id: document_id.to_string(),
        context_mode: combination.mode,
        included: scenario.fixture.required_categories.clone(),
        reason: format!("{} context selected for chapter {}", combination.name, chapter_number),
    }
}

/// Implements the quality findings operation for Long form generation.
fn quality_findings(
    scenario: &LongFormGenerationScenario,
    chapter_titles: &[String],
) -> Vec<LongFormQualityFinding> {
    let mut findings = Vec::new();
    if scenario.fixture.intentional_contradictions > 0 {
        for index in 0..scenario.fixture.intentional_contradictions {
            findings.push(LongFormQualityFinding {
                id: format!("continuity-{}", index + 1),
                severity: if index == 0 { "High" } else { "Warning" }.to_string(),
                category: "continuity".to_string(),
                message: "Intentional fixture contradiction reserved for audit calibration."
                    .to_string(),
                document_id: format!("chapter-{}", (index % chapter_titles.len().max(1)) + 1),
            });
        }
    }
    findings.push(LongFormQualityFinding {
        id: "prose-coverage".to_string(),
        severity: "Info".to_string(),
        category: "prose_quality".to_string(),
        message: "Generated chapters reached the requested deterministic harness coverage."
            .to_string(),
        document_id: "story-main".to_string(),
    });
    findings
}

/// Implements the mark project as test artifact operation for Long form generation.
fn mark_project_as_test_artifact(project_path: &str) -> Result<(), String> {
    let mut manifest = read_manifest(project_path)?;
    manifest.is_test_artifact = true;
    manifest.updated_at = now_rfc3339();
    write_manifest(project_path, &manifest)
}

/// Implements the append trace operation for Long form generation.
fn append_trace(path: &Path, value: &serde_json::Value) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|error| error.to_string())?;
    let line = serde_json::to_string(value).map_err(|error| error.to_string())?;
    writeln!(file, "{line}").map_err(|error| error.to_string())
}

/// Implements the write json file operation for Long form generation.
fn write_json_file(path: impl AsRef<Path>, value: &impl Serialize) -> Result<(), String> {
    if let Some(parent) = path.as_ref().parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let contents = serde_json::to_string_pretty(value).map_err(|error| error.to_string())?;
    fs::write(path, format!("{contents}\n")).map_err(|error| error.to_string())
}

/// Implements the completed step operation for Long form generation.
fn completed_step(id: &str, label: &str, artifact_path: Option<String>) -> LongFormRunStep {
    LongFormRunStep {
        id: id.to_string(),
        label: label.to_string(),
        status: "completed".to_string(),
        artifact_path,
    }
}

/// Implements the default context combination operation for Long form generation.
fn default_context_combination() -> LongFormContextCombination {
    LongFormContextCombination { name: "auto-relevant".to_string(), mode: "auto".to_string() }
}

/// Implements the title case operation for Long form generation.
fn title_case(value: &str) -> String {
    value
        .split(['-', '_', ' '])
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => {
                    first.to_uppercase().chain(chars.flat_map(char::to_lowercase)).collect()
                }
                None => String::new(),
            }
        })
        .collect::<Vec<String>>()
        .join(" ")
}

/// Implements the category icon operation for Long form generation.
fn category_icon(category: &str) -> String {
    match category {
        "characters" | "character" => "user",
        "locations" | "location" => "map-pin",
        "factions" | "faction" => "users",
        "artifacts" | "artifact" => "scroll",
        _ => "book",
    }
    .to_string()
}

/// Implements the category color operation for Long form generation.
fn category_color(index: usize) -> String {
    const COLORS: [&str; 6] = ["#d8a76f", "#7fc8a9", "#7bb7df", "#c7a4e8", "#d98fa6", "#d6c36f"];
    COLORS[index % COLORS.len()].to_string()
}

/// Implements the word count operation for Long form generation.
fn word_count(content: &str) -> usize {
    content
        .split(|character: char| {
            !character.is_alphanumeric() && character != '\'' && character != '’'
        })
        .filter(|token| token.chars().any(char::is_alphanumeric))
        .count()
}

/// Implements the path string operation for Long form generation.
fn path_string(path: &Path) -> String {
    path.to_string_lossy().to_string()
}

/// Implements the empty fallback operation for Long form generation.
fn empty_fallback<'a>(value: &'a str, fallback: &'a str) -> &'a str {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        fallback
    } else {
        trimmed
    }
}
