// Implements stress-harness behavior for Batch. Runs write explicit artifacts and keep
// generated projects separate from normal author workflows.
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::models::harness_execution::ExecutionMode;
use crate::models::stress_runner_batch::{
    BatchStressRunSummary, BatchStressSuite, BatchStressTestingRequest, BatchStressTestingResult,
    GeneratedTestProjectFixtureRequest, GeneratedTestProjectFixtureResult, LongRunResumeRequest,
    LongRunResumeResult, QualityRegression, QualityRegressionTrackingRequest,
    QualityRegressionTrackingResult,
};
use crate::models::stress_runner_long_form_generation::RunnerExecution;
use crate::models::stress_runner_long_form_generation::{
    LongFormContextCombination, LongFormGenerationRequest, LongFormGenerationResult,
    LongFormGenerationScenario, LongFormModelProfileInput,
};
use crate::services::stress_runner::long_form_generation::{
    run_long_form_generation_harness, run_with_execution,
};
use crate::services::stress_runner::{accounting, coordinator};

/// Implements the generate test project fixture operation for Batch.
pub fn generate_test_project_fixture(
    request: GeneratedTestProjectFixtureRequest,
) -> Result<GeneratedTestProjectFixtureResult, String> {
    let scenario = load_fixture_scenario(request.scenario_path.as_deref(), request.scenario)?;
    let result = run_long_form_generation_harness(LongFormGenerationRequest {
        scenario_path: None,
        scenario: Some(scenario.clone()),
        output_dir: request.output_dir,
        model_service_address: request.model_service_address,
        model_profile: request.model_profile,
        resume: false,
        max_chapters: request.max_chapters.or(Some(2)),
        max_words: request.max_words.or(Some(800)),
    })?;
    fixture_result_from_run(&scenario, result)
}

/// Implements the run batch stress testing operation for Batch.
pub fn run_batch_stress_testing(
    request: BatchStressTestingRequest,
) -> Result<BatchStressTestingResult, String> {
    run_batch_stress_testing_with_execution(request, None)
}

/// Authorize the parent once and pass that same execution envelope to every child.
pub fn run_batch_stress_testing_with_execution(
    request: BatchStressTestingRequest,
    execution: Option<RunnerExecution>,
) -> Result<BatchStressTestingResult, String> {
    let mode = coordinator::validate(execution.as_ref())?;
    validate_batch_request(&request)?;
    if mode == ExecutionMode::Live && request.suite.model_profiles.is_empty() {
        return Err("Live batch execution requires an explicit model profile.".into());
    }
    let output_root = coordinator::output_root(&request.output_dir)?;
    let report_root = output_root.join("reports");

    let scenarios = load_batch_scenarios(&request.suite)?;
    let model_profiles = model_profiles_or_default(&request.suite);
    let context_modes = context_modes_or_default(&request.suite);
    let max_runs = request.suite.limits.max_runs.unwrap_or(usize::MAX);
    let mut runs = Vec::new();
    let mut warnings = Vec::new();

    'scenario_loop: for scenario in scenarios {
        for model_profile in &model_profiles {
            for context_mode in &context_modes {
                if runs.len() >= max_runs {
                    break 'scenario_loop;
                }
                // An omitted override must preserve the exact replay request fingerprint.
                let routed_scenario = if request.suite.context_modes.is_empty() {
                    scenario.clone()
                } else {
                    scenario_with_context_mode(&scenario, context_mode)
                };
                let run = run_with_execution(
                    LongFormGenerationRequest {
                        scenario_path: None,
                        scenario: Some(routed_scenario),
                        output_dir: request.output_dir.clone(),
                        model_service_address: request.model_service_address.clone(),
                        model_profile: (!request.suite.model_profiles.is_empty())
                            .then(|| model_profile.clone()),
                        resume: false,
                        max_chapters: request.suite.limits.max_chapters_per_run,
                        max_words: request.suite.limits.max_words_per_run,
                    },
                    execution.clone(),
                )?;
                if run.mode != Some(mode) {
                    return Err(
                        "Batch child returned a different or unverified execution mode.".into()
                    );
                }
                warnings.extend(run.warnings.clone());
                runs.push(BatchStressRunSummary {
                    schema_version: run.schema_version,
                    mode: run.mode,
                    totals: run.totals,
                    run_id: run.run_id,
                    scenario_id: scenario.id.clone(),
                    model_profile: profile_label(model_profile),
                    context_mode: context_mode.clone(),
                    route_mode: run.route_mode,
                    route_reason: run.route_reason,
                    status: run.status,
                    quality_score: run.summary.quality_score,
                    word_count: run.summary.word_count,
                    structured_response_success_rate: run.summary.structured_response_success_rate,
                    continuity_issues_open: run.summary.continuity_issues_open,
                    run_report_path: run.outputs.run_report_path,
                    warnings: run.warnings,
                });
            }
        }
    }

    let completed_runs = runs.iter().filter(|run| run.status == "completed").count();
    let aggregate_quality_score = average_f32(runs.iter().map(|run| run.quality_score));
    // Pool task denominators within this mode, never average percentages from different workloads.
    let totals =
        accounting::aggregate(mode, &runs.iter().map(|run| run.totals.clone()).collect::<Vec<_>>());
    let structured_response_success_rate = totals.model_success_rate;
    let status = if completed_runs == runs.len() { "completed" } else { "partial" }.to_string();
    if runs.len() >= max_runs {
        warnings.push(format!("Batch suite stopped at max_runs limit ({max_runs})."));
    }

    let report_path = report_root.join(format!("{}-batch.json", slugify(&request.suite.suite_id)));
    let result = BatchStressTestingResult {
        schema_version: 1,
        mode: Some(mode),
        totals,
        suite_id: request.suite.suite_id,
        status,
        total_runs: runs.len(),
        completed_runs,
        aggregate_quality_score,
        structured_response_success_rate,
        runs,
        report_path: path_string(&report_path),
        warnings,
    };
    write_json_file(&report_path, &result)?;
    Ok(result)
}

/// Implements the resume long run operation for Batch.
pub fn resume_long_run(request: LongRunResumeRequest) -> Result<LongRunResumeResult, String> {
    let run_report_path = resolve_run_report_path(&request)?;
    let run = read_run_report(run_report_path.to_str().ok_or("invalid_report_path")?)?;
    let status = if run.mode.is_none() { "unverified".to_string() } else { run.status.clone() };
    let mut warnings = Vec::new();
    if run.status == "completed" {
        warnings.push("Run is already completed; no additional work was resumed.".to_string());
    }
    Ok(LongRunResumeResult {
        status,
        run_id: run.run_id.clone(),
        resumed_from_step: run.run_status.current_step.clone(),
        completed_steps: run.run_status.completed_steps,
        total_steps: run.run_status.total_steps,
        run_report_path: path_string(&run_report_path),
        run: Some(run),
        warnings,
    })
}

/// Implements the compare quality regression operation for Batch.
pub fn compare_quality_regression(
    request: QualityRegressionTrackingRequest,
) -> Result<QualityRegressionTrackingResult, String> {
    let baseline = read_run_report(&request.baseline_run_report_path)?;
    let candidate = read_run_report(&request.candidate_run_report_path)?;
    if baseline.mode.is_none()
        || baseline.mode != candidate.mode
        || baseline.schema_version != 1
        || candidate.schema_version != 1
    {
        return Err(
            "Comparison requires matching verified execution modes and report versions.".into()
        );
    }
    // Legacy requests do not declare a changed variable, so only matched runs can support a verdict.
    let compatible = baseline.source_revision == candidate.source_revision
        && baseline.evidence_revision == candidate.evidence_revision
        && baseline.scoring_revision == candidate.scoring_revision
        && baseline.scenario_revision == candidate.scenario_revision
        && baseline.status == "completed"
        && candidate.status == "completed"
        && baseline.prompt_revision == candidate.prompt_revision
        && baseline.retrieval_policy == candidate.retrieval_policy
        && baseline.settings_revision == candidate.settings_revision
        && baseline.model_identity == candidate.model_identity;
    let quality_score_delta =
        round_tenth(candidate.summary.quality_score - baseline.summary.quality_score);
    let continuity_delta = candidate.summary.continuity_issues_open as isize
        - baseline.summary.continuity_issues_open as isize;
    let format_reliability_delta = candidate
        .summary
        .structured_response_success_rate
        .zip(baseline.summary.structured_response_success_rate)
        .map(|(after, before)| after - before);
    let regressions =
        quality_regressions(quality_score_delta, continuity_delta, format_reliability_delta);
    let status = if !compatible {
        "incompatible"
    } else if regressions.iter().any(|regression| regression.severity == "High") {
        "regressed"
    } else if regressions.is_empty() {
        "stable"
    } else {
        "warning"
    }
    .to_string();
    let summary = if compatible {
        regression_summary(&status, quality_score_delta, continuity_delta)
    } else {
        "Inputs differ. Raw deltas are descriptive only. No winner.".into()
    };
    let mut result = QualityRegressionTrackingResult {
        mode: baseline.mode,
        status,
        baseline_run_id: baseline.run_id,
        candidate_run_id: candidate.run_id,
        baseline_route_mode: baseline.route_mode,
        candidate_route_mode: candidate.route_mode,
        quality_score_delta,
        continuity_delta,
        format_reliability_delta,
        regressions: if compatible { regressions } else { vec![] },
        summary,
        report_path: None,
        warnings: Vec::new(),
    };

    if !request.output_dir.trim().is_empty() {
        let report_path =
            coordinator::output_root(&request.output_dir)?.join("reports").join(format!(
                "{}-vs-{}-quality-regression.json",
                slugify(&result.baseline_run_id),
                slugify(&result.candidate_run_id)
            ));
        write_json_file(&report_path, &result)?;
        result.report_path = Some(path_string(&report_path));
        write_json_file(&report_path, &result)?;
    }
    Ok(result)
}

/// Implements the load fixture scenario operation for Batch.
fn load_fixture_scenario(
    scenario_path: Option<&str>,
    scenario: Option<LongFormGenerationScenario>,
) -> Result<LongFormGenerationScenario, String> {
    if scenario_path.is_some() && scenario.is_some() {
        return Err("Supply only one fixture scenario or scenario path.".into());
    }
    if let Some(scenario) = scenario {
        return Ok(scenario);
    }
    let path = scenario_path
        .map(str::trim)
        .filter(|path| !path.is_empty())
        .ok_or_else(|| "Fixture generation requires a scenario or scenario path.".to_string())?;
    read_scenario_path(path)
}

/// Implements the load batch scenarios operation for Batch.
fn load_batch_scenarios(
    suite: &BatchStressSuite,
) -> Result<Vec<LongFormGenerationScenario>, String> {
    let mut scenarios = suite.scenarios.clone();
    for path in &suite.scenario_paths {
        scenarios.push(read_scenario_path(path)?);
    }
    if scenarios.is_empty() {
        return Err("Batch stress testing requires at least one scenario.".to_string());
    }
    Ok(scenarios)
}

/// Implements the read scenario path operation for Batch.
fn read_scenario_path(path: &str) -> Result<LongFormGenerationScenario, String> {
    let contents = fs::read_to_string(path).map_err(|error| error.to_string())?;
    serde_json::from_str(&contents).map_err(|error| error.to_string())
}

/// Implements the validate batch request operation for Batch.
fn validate_batch_request(request: &BatchStressTestingRequest) -> Result<(), String> {
    if request.suite.limits.max_runs == Some(0) {
        return Err("Batch selection must include at least one run.".into());
    }
    if request.suite.suite_id.trim().is_empty() {
        return Err("Batch suite id is required.".to_string());
    }
    if request.output_dir.trim().is_empty() {
        return Err("Batch stress testing requires an output directory.".to_string());
    }
    Ok(())
}

/// Implements the fixture result from run operation for Batch.
fn fixture_result_from_run(
    scenario: &LongFormGenerationScenario,
    run: LongFormGenerationResult,
) -> Result<GeneratedTestProjectFixtureResult, String> {
    let generated_world_count = if scenario.fixture.required_categories.is_empty() {
        3
    } else {
        scenario.fixture.required_categories.len()
    };
    Ok(GeneratedTestProjectFixtureResult {
        schema_version: run.schema_version,
        mode: run.mode,
        totals: run.totals,
        status: run.status,
        scenario_id: scenario.id.clone(),
        project_path: run.project_path,
        story_count: scenario.story_count.max(1),
        document_count: run.summary.chapters,
        world_category_count: generated_world_count,
        world_entry_count: generated_world_count,
        run_report_path: run.outputs.run_report_path,
        trace_path: run.outputs.trace_path,
        warnings: run.warnings,
    })
}

/// Implements the model profiles or default operation for Batch.
fn model_profiles_or_default(suite: &BatchStressSuite) -> Vec<LongFormModelProfileInput> {
    if suite.model_profiles.is_empty() {
        vec![LongFormModelProfileInput {
            name: "Default deterministic profile".to_string(),
            model_name: "deterministic-harness".to_string(),
            decomposition_enabled: false,
            broad_rewrite_strategy: "full_document_markdown".to_string(),
            context_limit: 0,
        }]
    } else {
        suite.model_profiles.clone()
    }
}

/// Implements the context modes or default operation for Batch.
fn context_modes_or_default(suite: &BatchStressSuite) -> Vec<String> {
    if suite.context_modes.is_empty() {
        vec!["auto".to_string()]
    } else {
        suite.context_modes.clone()
    }
}

/// Implements the scenario with context mode operation for Batch.
fn scenario_with_context_mode(
    scenario: &LongFormGenerationScenario,
    context_mode: &str,
) -> LongFormGenerationScenario {
    let mut next = scenario.clone();
    next.context_combinations = vec![LongFormContextCombination {
        name: format!("{context_mode} context"),
        mode: context_mode.to_string(),
    }];
    next
}

/// Implements the profile label operation for Batch.
fn profile_label(profile: &LongFormModelProfileInput) -> String {
    if !profile.name.trim().is_empty() {
        profile.name.clone()
    } else if !profile.model_name.trim().is_empty() {
        profile.model_name.clone()
    } else {
        "deterministic-harness".to_string()
    }
}

/// Implements the resolve run report path operation for Batch.
fn resolve_run_report_path(request: &LongRunResumeRequest) -> Result<PathBuf, String> {
    if let Some(path) =
        request.run_report_path.as_deref().map(str::trim).filter(|path| !path.is_empty())
    {
        return Ok(PathBuf::from(path));
    }
    let run_id = request
        .run_id
        .as_deref()
        .map(str::trim)
        .filter(|run_id| !run_id.is_empty())
        .ok_or_else(|| "Resume requires a run id or run report path.".to_string())?;
    if !run_id.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_')) {
        return Err("invalid_run_id".into());
    }
    if request.output_dir.trim().is_empty() {
        return Err("Resume by run id requires an output directory.".to_string());
    }
    Ok(PathBuf::from(request.output_dir.trim()).join("reports").join(format!("{run_id}-run.json")))
}

/// Implements the read run report operation for Batch.
pub(crate) fn read_run_report(report: &str) -> Result<LongFormGenerationResult, String> {
    let file = std::fs::File::open(report).map_err(|_| "report_unavailable")?;
    let record: LongFormGenerationResult =
        serde_json::from_reader(std::io::BufReader::new(file)).map_err(|_| "invalid_report")?;
    if record.schema_version > 1 {
        return Err("unsupported_report".into());
    }
    let current = record.schema_version == 1 && record.mode.is_some();
    let safe_legacy_id = !record.run_id.is_empty()
        && record.run_id.len() <= 128
        && record.run_id.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'));
    if (current && uuid::Uuid::parse_str(&record.run_id).is_err())
        || (!current && !safe_legacy_id)
        || record.run_id != record.run_status.run_id
        || !matches!(
            record.status.as_str(),
            "completed"
                | "failed"
                | "cancelled"
                | "partial"
                | "interrupted"
                | "running"
                | "uncertain"
        )
    {
        return Err("invalid_report".into());
    }
    Ok(record)
}

/// Implements the quality regressions operation for Batch.
fn quality_regressions(
    quality_score_delta: f32,
    continuity_delta: isize,
    format_reliability_delta: Option<f32>,
) -> Vec<QualityRegression> {
    let mut regressions = Vec::new();
    if quality_score_delta <= -0.5 {
        regressions.push(QualityRegression {
            dimension: "quality_score".to_string(),
            severity: "High".to_string(),
            message: format!("Candidate quality score dropped by {quality_score_delta:.1}."),
        });
    } else if quality_score_delta < 0.0 {
        regressions.push(QualityRegression {
            dimension: "quality_score".to_string(),
            severity: "Warning".to_string(),
            message: format!("Candidate quality score dipped by {quality_score_delta:.1}."),
        });
    }
    if continuity_delta > 0 {
        regressions.push(QualityRegression {
            dimension: "continuity".to_string(),
            severity: if continuity_delta > 1 { "High" } else { "Warning" }.to_string(),
            message: format!(
                "Candidate introduced {continuity_delta} additional continuity issue(s)."
            ),
        });
    }
    if let Some(delta) = format_reliability_delta.filter(|delta| *delta < -0.05) {
        regressions.push(QualityRegression {
            dimension: "structured_response_success_rate".to_string(),
            severity: "Warning".to_string(),
            message: format!("Structured response reliability changed by {delta:.3}."),
        });
    }
    regressions
}

/// Implements the regression summary operation for Batch.
fn regression_summary(status: &str, quality_score_delta: f32, continuity_delta: isize) -> String {
    match status {
        "stable" => "Candidate is stable or improved against the baseline.".to_string(),
        "regressed" => format!(
            "Candidate has high-severity regressions: quality delta {quality_score_delta:.1}, continuity delta {continuity_delta}."
        ),
        _ => format!(
            "Candidate has warning-level changes: quality delta {quality_score_delta:.1}, continuity delta {continuity_delta}."
        ),
    }
}

/// Implements the average f32 operation for Batch.
fn average_f32(values: impl Iterator<Item = f32>) -> f32 {
    let collected = values.collect::<Vec<_>>();
    if collected.is_empty() {
        0.0
    } else {
        round_tenth(collected.iter().sum::<f32>() / collected.len() as f32)
    }
}

/// Implements the round tenth operation for Batch.
fn round_tenth(value: f32) -> f32 {
    (value * 10.0).round() / 10.0
}

/// Implements the write json file operation for Batch.
fn write_json_file(path: impl AsRef<Path>, value: &impl Serialize) -> Result<(), String> {
    if let Some(parent) = path.as_ref().parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let contents = serde_json::to_string_pretty(value).map_err(|error| error.to_string())?;
    fs::write(path, format!("{contents}\n")).map_err(|error| error.to_string())
}

/// Implements the path string operation for Batch.
fn path_string(path: &Path) -> String {
    path.to_string_lossy().to_string()
}

/// Implements the slugify operation for Batch.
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
        "stress-run".to_string()
    } else {
        trimmed.to_string()
    }
}
