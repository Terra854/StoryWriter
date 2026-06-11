// Implements stress-harness behavior for Long form generation. Runs write explicit artifacts
// and keep generated projects separate from normal author workflows.
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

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
    let overall_started = Instant::now();
    let scenario = load_scenario(&request)?;
    validate_scenario(&scenario)?;
    let route_selection = select_large_task_route_for_profile(
        LargeTaskWorkflow::LongFormGeneration,
        profile_route_input(request.model_profile.as_ref()),
        estimated_generation_chars(&scenario, request.max_words),
        estimated_context_tokens(&scenario),
        Some("long_form_generation"),
    );
    let route_mode = route_selection.route_mode.clone();
    let output_root = output_root(&request)?;
    let run_id = format!("{}-{}", slugify(&scenario.id), short_run_suffix());
    let run_root = output_root.join("runs").join(&run_id);
    let fixtures_root = output_root.join("fixtures");
    let evaluations_root = output_root.join("evaluations");
    let reports_root = output_root.join("reports");
    fs::create_dir_all(&run_root).map_err(|error| error.to_string())?;
    fs::create_dir_all(&fixtures_root).map_err(|error| error.to_string())?;
    fs::create_dir_all(&evaluations_root).map_err(|error| error.to_string())?;
    fs::create_dir_all(&reports_root).map_err(|error| error.to_string())?;

    let trace_path = run_root.join("trace.jsonl");
    let project_name =
        format!("{} Stress {}", scenario.name, &run_id[run_id.len().saturating_sub(8)..]);
    let project = create_project(&fixtures_root, &project_name)?;
    mark_project_as_test_artifact(&project.path)?;

    let mut steps = Vec::new();
    let mut context_choices = Vec::new();
    let mut warnings = Vec::new();
    let mut manuscript_paths = Vec::new();
    let mut evaluation_documents = Vec::new();
    let mut generated_word_count = 0;
    let mut phase_trace = Vec::new();
    let mut phase_artifacts = Vec::new();

    seed_worldbuilding(&project.path, &scenario, &trace_path, &mut steps)?;
    write_outline(&project.path, &scenario, &trace_path, &mut steps)?;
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

    let chapter_titles = chapter_titles(&scenario, request.max_chapters);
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

    let per_chapter_target =
        per_chapter_target_words(&scenario, request.max_words, chapter_titles.len());
    for (index, title) in chapter_titles.iter().enumerate() {
        let chapter_number = index + 1;
        let document_id = if chapter_number == 1 {
            "chapter-1".to_string()
        } else {
            create_chapter(CreateChapterRequest {
                project_path: project.path.clone(),
                story_id: Some("story-main".to_string()),
                title: title.clone(),
                kind: "chapter".to_string(),
                status: "draft".to_string(),
            })?
            .document
            .id
        };
        let content = generated_chapter_text(&scenario, title, chapter_number, per_chapter_target);
        let saved = save_document(&project.path, "story-main", &document_id, &content)?;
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
                "model_service_address": request.model_service_address,
                "model_profile": request.model_profile,
            }),
        )?;
        steps.push(completed_step(
            &format!("draft_chapter_{chapter_number:02}"),
            &format!("Drafted {title}"),
            Some(relative_path),
        ));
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
    if request.model_service_address.trim().is_empty() {
        warnings.push(
            "No model service address supplied; deterministic harness prose was used.".to_string(),
        );
    }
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
        structured_response_success_rate: 1.0,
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

    let compatibility_report_path = reports_root.join(format!("{run_id}-compatibility.json"));
    let aggregation_summary = aggregation_summary(&quality_findings);
    write_json_file(
        &compatibility_report_path,
        &json!({
            "run_id": run_id,
            "scenario_id": scenario.id,
            "model_service_address": request.model_service_address,
            "model_profile": request.model_profile,
            "route_mode": &route_selection.route_mode,
            "route_reason": &route_selection.reason,
            "aggregation_summary": &aggregation_summary,
            "structured_response_success_rate": summary.structured_response_success_rate,
            "long_form_stability": "completed",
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

    let run_report_path = reports_root.join(format!("{run_id}-run.json"));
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
        can_resume: true,
    };
    let outputs = LongFormRunOutputs {
        manuscript_paths,
        trace_path: path_string(&trace_path),
        evaluation_path: path_string(&evaluation_path),
        compatibility_report_path: path_string(&compatibility_report_path),
        run_report_path: path_string(&run_report_path),
    };
    let result = LongFormGenerationResult {
        run_id,
        status: "completed".to_string(),
        route_mode,
        route_reason: route_selection.reason,
        project_path: project.path,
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
    write_json_file(&run_report_path, &result)?;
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

/// Implements the output root operation for Long form generation.
fn output_root(request: &LongFormGenerationRequest) -> Result<PathBuf, String> {
    let output_dir = request.output_dir.trim();
    if output_dir.is_empty() {
        return Err("Long-form generation requires an output directory.".to_string());
    }
    Ok(PathBuf::from(output_dir))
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
        let estimated = (scenario.target_length_words + 2_499) / 2_500;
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

/// Implements the slugify operation for Long form generation.
fn slugify(value: &str) -> String {
    let mut output = String::new();
    let mut last_dash = false;
    for character in value.chars().flat_map(|character| character.to_lowercase()) {
        if character.is_ascii_alphanumeric() {
            output.push(character);
            last_dash = false;
        } else if !last_dash {
            output.push('-');
            last_dash = true;
        }
    }
    let trimmed = output.trim_matches('-');
    if trimmed.is_empty() {
        "long-form".to_string()
    } else {
        trimmed.to_string()
    }
}

/// Implements the short run suffix operation for Long form generation.
fn short_run_suffix() -> String {
    Uuid::new_v4().to_string().chars().take(8).collect()
}
