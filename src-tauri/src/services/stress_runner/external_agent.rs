// Implements stress-harness behavior for External agent. Runs write explicit artifacts and
// keep generated projects separate from normal author workflows.
use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

use serde::Serialize;
use serde_json::json;
use uuid::Uuid;

use crate::models::document_store_create_chapters::CreateChapterRequest;
use crate::models::document_store_create_stories::CreateStoryRequest;
use crate::models::harness_execution::ExecutionMode;
use crate::models::stress_runner_external_agent::{
    ExternalAgentChapterSeed, ExternalAgentCreatedArtifacts, ExternalAgentHarnessRequest,
    ExternalAgentHarnessResult, ExternalAgentModelProfileInput, ExternalAgentScenario,
    ExternalAgentWorkflowResult,
};
use crate::models::stress_runner_long_form_generation::{
    LongFormContextCombination, LongFormGenerationRequest, LongFormGenerationScenario,
    LongFormModelProfileInput, LongFormScenarioFixture, LongFormStoryPlan,
};
use crate::models::stress_runner_long_form_generation::{RunTotals, RunnerExecution};
use crate::models::world_store_create_world_categories::CreateWorldCategoryRequest;
use crate::models::world_store_create_world_entries::CreateWorldEntryRequest;
use crate::services::document_store::create_chapters::create_chapter;
use crate::services::document_store::create_stories::create_story;
use crate::services::project_store::manifest_repository::{read_manifest, write_manifest};
use crate::services::project_store::project_lifecycle::{
    create_project, now_rfc3339, read_workspace, save_document_with_title,
};
use crate::services::stress_runner::long_form_generation::run_with_execution;
use crate::services::stress_runner::{accounting, coordinator};
use crate::services::world_store::create_world_categories::create_world_category;
use crate::services::world_store::create_world_entries::create_world_entry;

/// Defines the WORKFLOW LONG FORM constant used by External agent.
const WORKFLOW_LONG_FORM: &str = "long_form_generation";
/// Defines the WORKFLOW COLLECT RESULTS constant used by External agent.
const WORKFLOW_COLLECT_RESULTS: &str = "collect_results";

/// Implements the run external agent harness operation for External agent.
pub fn run_external_agent_harness(
    request: ExternalAgentHarnessRequest,
) -> Result<ExternalAgentHarnessResult, String> {
    run_external_agent_harness_with_execution(request, None)
}

/// Authorize the parent once and pass that same execution envelope to every child.
pub fn run_external_agent_harness_with_execution(
    request: ExternalAgentHarnessRequest,
    execution: Option<RunnerExecution>,
) -> Result<ExternalAgentHarnessResult, String> {
    let mode = coordinator::validate(execution.as_ref())?;
    let scenario = load_scenario(&request)?;
    validate_scenario(&scenario)?;
    if mode != ExecutionMode::Synthetic
        && !scenario.workflows.is_empty()
        && !scenario.workflows.iter().any(|item| normalize_workflow(item) == WORKFLOW_LONG_FORM)
    {
        return Err("Explicit replay or live execution requires a generation workflow.".into());
    }
    let output_root = coordinator::output_root(&request.output_dir)?;
    let run_id = format!("{}-{}", slugify(&scenario.id), short_run_suffix());
    let run_root = output_root.join("runs").join(&run_id);
    let fixtures_root = output_root.join("fixtures");
    let reports_root = output_root.join("reports");
    fs::create_dir_all(&run_root).map_err(|error| error.to_string())?;
    fs::create_dir_all(&fixtures_root).map_err(|error| error.to_string())?;
    fs::create_dir_all(&reports_root).map_err(|error| error.to_string())?;

    let trace_path = run_root.join("trace.jsonl");
    append_trace(
        &trace_path,
        &json!({
            "step": "load_scenario",
            "status": "completed",
            "mode": mode,
            "resume": request.resume,
        }),
    )?;

    let project_name = format!(
        "{} Agent {}",
        empty_fallback(&scenario.project_name, &scenario.name),
        &run_id[run_id.len().saturating_sub(8)..]
    );
    let project = create_project(&fixtures_root, &project_name)?;
    mark_project_as_test_artifact(&project.path)?;
    append_trace(
        &trace_path,
        &json!({
            "step": "create_project",
            "status": "completed",
            "is_test_artifact": true,
        }),
    )?;

    let mut created = ExternalAgentCreatedArtifacts::default();
    let mut warnings = Vec::new();
    seed_worldbuilding(&project.path, &scenario, &trace_path, &mut created)?;
    seed_stories(&project.path, &scenario, &trace_path, &mut created)?;

    let (workflow_results, child_totals) = run_workflows(
        &request,
        &scenario,
        &output_root,
        &trace_path,
        &mut warnings,
        &project.path,
        execution.as_ref(),
    )?;
    if execution.is_none() && child_totals.is_empty() {
        warnings.push(
            "Legacy external request has no mode. Only synthetic fixture work was permitted."
                .into(),
        );
    }
    let complete = workflow_results.iter().all(|result| result.status == "completed");

    let report_path = reports_root.join(format!("{run_id}-external-agent.json"));
    let result = ExternalAgentHarnessResult {
        schema_version: 1,
        mode: Some(mode),
        totals: accounting::aggregate(mode, &child_totals),
        run_id: run_id.clone(),
        status: if complete { "completed" } else { "partial" }.into(),
        project_path: project.path,
        trace_path: path_string(&trace_path),
        report_path: path_string(&report_path),
        created,
        workflow_results,
        warnings,
    };
    write_json_file(&report_path, &result)?;
    append_trace(
        &trace_path,
        &json!({
            "step": "write_report",
            "status": "completed",
        }),
    )?;
    Ok(result)
}

/// Implements the load scenario operation for External agent.
fn load_scenario(request: &ExternalAgentHarnessRequest) -> Result<ExternalAgentScenario, String> {
    if request.scenario_path.is_some() && request.scenario.is_some() {
        return Err("Supply only one external scenario or scenario path.".into());
    }
    if let Some(scenario) = request.scenario.clone() {
        return Ok(scenario);
    }
    let scenario_path = request
        .scenario_path
        .as_deref()
        .map(str::trim)
        .filter(|path| !path.is_empty())
        .ok_or_else(|| {
            "External agent harness requires a scenario or scenario path.".to_string()
        })?;
    let contents = fs::read_to_string(scenario_path).map_err(|error| error.to_string())?;
    serde_json::from_str(&contents).map_err(|error| error.to_string())
}

/// Implements the validate scenario operation for External agent.
fn validate_scenario(scenario: &ExternalAgentScenario) -> Result<(), String> {
    if scenario.id.trim().is_empty() {
        return Err("External agent scenario id is required.".to_string());
    }
    if scenario.name.trim().is_empty() {
        return Err("External agent scenario name is required.".to_string());
    }
    Ok(())
}

/// Implements the seed worldbuilding operation for External agent.
fn seed_worldbuilding(
    project_path: &str,
    scenario: &ExternalAgentScenario,
    trace_path: &Path,
    created: &mut ExternalAgentCreatedArtifacts,
) -> Result<(), String> {
    let mut category_ids = HashMap::new();
    for (index, category) in scenario.fixture.world_categories.iter().enumerate() {
        let response = create_world_category(CreateWorldCategoryRequest {
            project_path: project_path.to_string(),
            name: category.name.clone(),
            plural_name: category.plural_name.clone(),
            icon_key: empty_fallback(&category.icon_key, "book").to_string(),
            accent_color: empty_fallback(&category.accent_color, category_color(index)).to_string(),
        })?;
        category_ids.insert(normalize_key(&category.name), response.category.id.clone());
        created.category_ids.push(response.category.id.clone());
        append_trace(
            trace_path,
            &json!({
                "step": "seed_world_category",
                "status": "completed",
                "category_id": response.category.id,
            }),
        )?;
    }

    for entry in &scenario.fixture.world_entries {
        let category_id =
            category_ids.get(&normalize_key(&entry.category_name)).cloned().ok_or_else(|| {
                format!(
                    "World entry '{}' references unknown category '{}'.",
                    entry.name, entry.category_name
                )
            })?;
        let response = create_world_entry(CreateWorldEntryRequest {
            project_path: project_path.to_string(),
            category_id,
            name: entry.name.clone(),
            status: empty_fallback(&entry.status, "draft").to_string(),
            summary: entry.summary.clone(),
        })?;
        if !entry.notes.trim().is_empty() {
            fs::write(Path::new(project_path).join(&response.entry.notes_path), &entry.notes)
                .map_err(|error| error.to_string())?;
        }
        created.entry_ids.push(response.entry.id.clone());
        append_trace(
            trace_path,
            &json!({
                "step": "seed_world_entry",
                "status": "completed",
                "entry_id": response.entry.id,
            }),
        )?;
    }
    Ok(())
}

/// Implements the seed stories operation for External agent.
fn seed_stories(
    project_path: &str,
    scenario: &ExternalAgentScenario,
    trace_path: &Path,
    created: &mut ExternalAgentCreatedArtifacts,
) -> Result<(), String> {
    for story in &scenario.fixture.stories {
        let response = create_story(CreateStoryRequest {
            project_path: project_path.to_string(),
            name: story.name.clone(),
            kind: empty_fallback(&story.kind, "novel").to_string(),
            status: empty_fallback(&story.status, "draft").to_string(),
            timeline_anchor: None,
            logline: story.logline.clone(),
        })?;
        created.story_ids.push(response.story.id.clone());
        append_trace(
            trace_path,
            &json!({
                "step": "create_story",
                "status": "completed",
                "story_id": response.story.id,
            }),
        )?;

        if story.chapters.is_empty() {
            created.document_ids.push(response.active_document.document_id);
            continue;
        }

        let first = &story.chapters[0];
        let saved = save_seed_chapter(
            project_path,
            &response.story.id,
            &response.active_document.document_id,
            first,
        )?;
        created.document_ids.push(saved.document_id.clone());
        append_trace(
            trace_path,
            &json!({
                "step": "seed_chapter",
                "status": "completed",
                "story_id": response.story.id,
                "document_id": saved.document_id,
                "word_count": saved.word_count,
            }),
        )?;

        for chapter in story.chapters.iter().skip(1) {
            let chapter_response = create_chapter(CreateChapterRequest {
                project_path: project_path.to_string(),
                story_id: Some(response.story.id.clone()),
                title: empty_fallback(&chapter.title, "Chapter").to_string(),
                kind: empty_fallback(&chapter.kind, "chapter").to_string(),
                status: empty_fallback(&chapter.status, "draft").to_string(),
            })?;
            let saved = save_seed_chapter(
                project_path,
                &response.story.id,
                &chapter_response.document.id,
                chapter,
            )?;
            created.document_ids.push(saved.document_id.clone());
            append_trace(
                trace_path,
                &json!({
                    "step": "seed_chapter",
                    "status": "completed",
                    "story_id": response.story.id,
                    "document_id": saved.document_id,
                    "word_count": saved.word_count,
                }),
            )?;
        }
    }
    Ok(())
}

/// Implements the save seed chapter operation for External agent.
fn save_seed_chapter(
    project_path: &str,
    story_id: &str,
    document_id: &str,
    chapter: &ExternalAgentChapterSeed,
) -> Result<crate::models::project_workspace::ProjectDocumentContent, String> {
    save_document_with_title(
        project_path,
        story_id,
        document_id,
        &chapter.content,
        Some(empty_fallback(&chapter.title, "Chapter")),
    )
}

/// Implements the run workflows operation for External agent.
fn run_workflows(
    request: &ExternalAgentHarnessRequest,
    scenario: &ExternalAgentScenario,
    output_root: &Path,
    trace_path: &Path,
    warnings: &mut Vec<String>,
    project_path: &str,
    execution: Option<&RunnerExecution>,
) -> Result<(Vec<ExternalAgentWorkflowResult>, Vec<RunTotals>), String> {
    let mut child_totals = Vec::new();
    let workflows = if scenario.workflows.is_empty() {
        vec![WORKFLOW_LONG_FORM.to_string()]
    } else {
        scenario.workflows.clone()
    };
    let mut results = Vec::new();
    for workflow in workflows {
        match normalize_workflow(&workflow).as_str() {
            WORKFLOW_LONG_FORM => {
                append_trace(
                    trace_path,
                    &json!({
                        "step": "invoke_workflow",
                        "status": "started",
                        "workflow": WORKFLOW_LONG_FORM,
                    }),
                )?;
                let long_form_result = run_with_execution(
                    LongFormGenerationRequest {
                        scenario_path: None,
                        scenario: Some(long_form_scenario(scenario, request.max_words)),
                        output_dir: path_string(output_root.join("long-form")),
                        model_service_address: request.model_service_address.clone(),
                        model_profile: request.model_profile.clone().map(long_form_model_profile),
                        resume: request.resume,
                        max_chapters: request.max_chapters,
                        max_words: request.max_words,
                    },
                    execution.cloned(),
                )?;
                if long_form_result.mode
                    != Some(execution.map_or(ExecutionMode::Synthetic, |options| options.mode))
                {
                    return Err("External generation returned an unverified execution mode.".into());
                }
                child_totals.push(long_form_result.totals);
                warnings.extend(long_form_result.warnings);
                append_trace(
                    trace_path,
                    &json!({
                        "step": "invoke_workflow",
                        "status": long_form_result.status,
                        "workflow": WORKFLOW_LONG_FORM,
                    }),
                )?;
                results.push(ExternalAgentWorkflowResult {
                    workflow: WORKFLOW_LONG_FORM.to_string(),
                    status: long_form_result.status,
                    artifact_path: Some(long_form_result.outputs.run_report_path),
                    summary: format!(
                        "{} chapters, {} words, {} quality findings",
                        long_form_result.summary.chapters,
                        long_form_result.summary.word_count,
                        long_form_result.quality_findings.len()
                    ),
                });
            }
            WORKFLOW_COLLECT_RESULTS => {
                let workspace = summarize_fixture(project_path)?;
                results.push(ExternalAgentWorkflowResult {
                    workflow: WORKFLOW_COLLECT_RESULTS.to_string(),
                    status: "completed".to_string(),
                    artifact_path: None,
                    summary: workspace,
                });
                append_trace(
                    trace_path,
                    &json!({
                        "step": "invoke_workflow",
                        "status": "completed",
                        "workflow": WORKFLOW_COLLECT_RESULTS,
                    }),
                )?;
            }
            other => {
                let warning = format!("Unknown external agent workflow '{other}' was skipped.");
                warnings.push(warning.clone());
                append_trace(
                    trace_path,
                    &json!({
                        "step": "invoke_workflow",
                        "status": "skipped",
                        "workflow": other,
                    }),
                )?;
                results.push(ExternalAgentWorkflowResult {
                    workflow: other.to_string(),
                    status: "skipped".to_string(),
                    artifact_path: None,
                    summary: warning,
                });
            }
        }
    }
    Ok((results, child_totals))
}

/// Implements the long form scenario operation for External agent.
fn long_form_scenario(
    scenario: &ExternalAgentScenario,
    max_words: Option<usize>,
) -> LongFormGenerationScenario {
    if let Some(long_form) = scenario.long_form_scenario.clone() {
        return long_form;
    }

    let story = scenario.fixture.stories.first();
    let chapter_titles = story
        .map(|story| {
            story
                .chapters
                .iter()
                .map(|chapter| empty_fallback(&chapter.title, "Chapter").to_string())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let categories = scenario
        .fixture
        .world_categories
        .iter()
        .map(|category| normalize_key(&category.name))
        .collect::<Vec<_>>();

    LongFormGenerationScenario {
        id: format!("{}-long-form", scenario.id),
        name: format!("{} Long Form", scenario.name),
        genre: "agentic stress fiction".to_string(),
        target_length_words: max_words.unwrap_or(480).max(160),
        story_count: 1,
        worldbuilding_density: "scenario-seeded".to_string(),
        timeline_complexity: "scenario-defined".to_string(),
        fixture: LongFormScenarioFixture {
            mode: "external_agent".to_string(),
            seed: scenario.id.clone(),
            required_categories: categories,
            intentional_contradictions: 0,
        },
        workflows: vec![
            "outline_story".to_string(),
            "draft_chapters".to_string(),
            "quality_evaluate".to_string(),
        ],
        context_combinations: vec![LongFormContextCombination {
            name: "external agent seeded context".to_string(),
            mode: "automatic".to_string(),
        }],
        evaluation_goals: vec![
            "external agent traceability".to_string(),
            "writing workflow artifact collection".to_string(),
        ],
        story_plan: Some(LongFormStoryPlan {
            title: story.map(|story| story.name.clone()).unwrap_or_else(|| scenario.name.clone()),
            premise: story
                .map(|story| empty_fallback(&story.logline, &scenario.name).to_string())
                .unwrap_or_else(|| scenario.name.clone()),
            chapter_titles,
        }),
    }
}

/// Summarize only the project created for this run, even if other agents share an output root.
fn summarize_fixture(project_path: &str) -> Result<String, String> {
    let workspace = read_workspace(project_path)?;
    Ok(format!(
        "{} stories, {} documents, {} world entries",
        workspace.stories.len(),
        workspace.documents.len(),
        workspace.world_entries.len()
    ))
}

/// Implements the normalize workflow operation for External agent.
fn normalize_workflow(workflow: &str) -> String {
    match workflow.trim().to_lowercase().as_str() {
        "long-form" | "long_form" | "stress_long_form_generation" | "generation" => {
            WORKFLOW_LONG_FORM.to_string()
        }
        "collect" | "collect_results" | "results" => WORKFLOW_COLLECT_RESULTS.to_string(),
        other => other.to_string(),
    }
}

/// Implements the long form model profile operation for External agent.
fn long_form_model_profile(profile: ExternalAgentModelProfileInput) -> LongFormModelProfileInput {
    LongFormModelProfileInput {
        name: profile.name,
        model_name: profile.model_name,
        decomposition_enabled: false,
        broad_rewrite_strategy: "full_document_markdown".to_string(),
        context_limit: 0,
    }
}

/// Implements the mark project as test artifact operation for External agent.
fn mark_project_as_test_artifact(project_path: &str) -> Result<(), String> {
    let mut manifest = read_manifest(project_path)?;
    manifest.is_test_artifact = true;
    manifest.updated_at = now_rfc3339();
    write_manifest(project_path, &manifest)
}

/// Implements the append trace operation for External agent.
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

/// Implements the write json file operation for External agent.
fn write_json_file(path: impl AsRef<Path>, value: &impl Serialize) -> Result<(), String> {
    if let Some(parent) = path.as_ref().parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let contents = serde_json::to_string_pretty(value).map_err(|error| error.to_string())?;
    fs::write(path, format!("{contents}\n")).map_err(|error| error.to_string())
}

/// Implements the path string operation for External agent.
fn path_string(path: impl AsRef<Path>) -> String {
    path.as_ref().to_string_lossy().to_string()
}

/// Implements the empty fallback operation for External agent.
fn empty_fallback<'a>(value: &'a str, fallback: &'a str) -> &'a str {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        fallback
    } else {
        trimmed
    }
}

/// Implements the normalize key operation for External agent.
fn normalize_key(value: &str) -> String {
    slugify(value)
}

/// Implements the category color operation for External agent.
fn category_color(index: usize) -> &'static str {
    const COLORS: [&str; 6] = ["gold", "blue", "green", "violet", "rose", "cyan"];
    COLORS[index % COLORS.len()]
}

/// Implements the slugify operation for External agent.
fn slugify(value: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for ch in value.chars().flat_map(|ch| ch.to_lowercase()) {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            last_dash = false;
        } else if !last_dash {
            out.push('-');
            last_dash = true;
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "external-agent".to_string()
    } else {
        trimmed
    }
}

/// Implements the short run suffix operation for External agent.
fn short_run_suffix() -> String {
    Uuid::new_v4().simple().to_string().chars().take(8).collect()
}
