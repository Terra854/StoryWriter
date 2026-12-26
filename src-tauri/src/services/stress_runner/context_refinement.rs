// Implements stress-harness behavior for Context refinement. Runs write explicit artifacts and
// keep generated projects separate from normal author workflows.
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde::Serialize;

use crate::models::stress_runner_context_refinement::{
    ContextCombinationRun, ContextCombinationTestingRequest, ContextCombinationTestingResult,
    MultiPassRefinementPass, MultiPassRefinementRequest, MultiPassRefinementResult,
    RefinementAdjustment, ScoredLongFormRun,
};
use crate::models::stress_runner_long_form_generation::RunnerExecution;
use crate::models::stress_runner_long_form_generation::{
    LongFormContextCombination, LongFormGenerationRequest, LongFormGenerationResult,
    LongFormGenerationScenario,
};
use crate::services::stress_runner::long_form_generation::run_with_execution;
use crate::services::stress_runner::{accounting, coordinator};

/// Implements the run context combination testing operation for Context refinement.
pub fn run_context_combination_testing(
    request: ContextCombinationTestingRequest,
) -> Result<ContextCombinationTestingResult, String> {
    run_context_combination_testing_with_execution(request, None)
}

/// Authorize the parent once and pass that same execution envelope to every child.
pub fn run_context_combination_testing_with_execution(
    request: ContextCombinationTestingRequest,
    execution: Option<RunnerExecution>,
) -> Result<ContextCombinationTestingResult, String> {
    let mode = coordinator::validate(execution.as_ref())?;
    let scenario = load_scenario(request.scenario_path.as_deref(), request.scenario)?;
    validate_scenario_and_output(&scenario, &request.output_dir)?;
    let output_root = coordinator::output_root(&request.output_dir)?;
    let combinations = context_combinations(&scenario, &request.combinations);
    let mut runs = Vec::new();
    let mut warnings = Vec::new();

    for combination in &combinations {
        let routed_scenario = scenario_with_combinations(&scenario, vec![combination.clone()]);
        let run = run_with_execution(
            LongFormGenerationRequest {
                scenario_path: None,
                scenario: Some(routed_scenario),
                output_dir: request.output_dir.clone(),
                model_service_address: request.model_service_address.clone(),
                model_profile: request.model_profile.clone(),
                resume: false,
                max_chapters: request.max_chapters,
                max_words: request.max_words,
            },
            execution.clone(),
        )?;
        if run.mode != Some(mode) {
            return Err("Unverified workflow mode.".into());
        }
        warnings.extend(run.warnings.clone());
        runs.push(context_run_summary(combination, run));
    }

    let completed_runs = runs.iter().filter(|run| run.status == "completed").count();
    let best = best_context_run(&runs);
    let status = if completed_runs == runs.len() { "completed" } else { "partial" }.to_string();
    if combinations.len() == 1 {
        warnings.push(
            "Only one context combination was supplied; comparison confidence is limited."
                .to_string(),
        );
    }
    let report_path = output_root
        .join("reports")
        .join(format!("{}-context-combinations.json", slugify(&scenario.id)));
    let result = ContextCombinationTestingResult {
        schema_version: 1,
        mode: Some(mode),
        totals: accounting::aggregate(
            mode,
            &runs.iter().map(|run| run.totals.clone()).collect::<Vec<_>>(),
        ),
        scenario_id: scenario.id,
        status,
        total_combinations: runs.len(),
        completed_runs,
        best_context_mode: best.map(|run| run.context_mode.clone()).unwrap_or_default(),
        best_run_id: best.map(|run| run.run_id.clone()).unwrap_or_default(),
        best_quality_score: best.map(|run| run.quality_score).unwrap_or(0.0),
        runs,
        report_path: path_string(&report_path),
        warnings,
    };
    write_json_file(&report_path, &result)?;
    Ok(result)
}

/// Implements the run multi pass refinement operation for Context refinement.
pub fn run_multi_pass_refinement(
    request: MultiPassRefinementRequest,
) -> Result<MultiPassRefinementResult, String> {
    run_multi_pass_refinement_with_execution(request, None)
}

/// Authorize the parent once and pass that same execution envelope to every child.
pub fn run_multi_pass_refinement_with_execution(
    request: MultiPassRefinementRequest,
    execution: Option<RunnerExecution>,
) -> Result<MultiPassRefinementResult, String> {
    let mode = coordinator::validate(execution.as_ref())?;
    let scenario = load_scenario(request.scenario_path.as_deref(), request.scenario)?;
    validate_scenario_and_output(&scenario, &request.output_dir)?;
    let output_root = coordinator::output_root(&request.output_dir)?;
    if request.max_passes == Some(0) {
        return Err("Refinement requires at least one pass.".into());
    }
    let max_passes = request.max_passes.unwrap_or(2).clamp(1, 5);
    let min_quality_delta = request.min_quality_delta.unwrap_or(0.2).max(0.0);
    let mut passes = Vec::new();
    let mut all_adjustments = Vec::new();
    let mut warnings = Vec::new();
    let mut current_scenario = scenario.clone();
    let policies = context_combinations(&scenario, &[]);

    for pass_number in 1..=max_passes {
        let adjustments = if pass_number == 1 {
            Vec::new()
        } else {
            let selected = &policies[(pass_number - 1) % policies.len()];
            let changes = refinement_adjustments(pass_number, &current_scenario, selected);
            current_scenario = scenario_with_combinations(&scenario, vec![selected.clone()]);
            changes
        };
        let route_label =
            if pass_number == 1 { "baseline".to_string() } else { "refined".to_string() };
        let run = run_with_execution(
            LongFormGenerationRequest {
                scenario_path: None,
                scenario: Some(current_scenario.clone()),
                output_dir: request.output_dir.clone(),
                model_service_address: request.model_service_address.clone(),
                model_profile: request.model_profile.clone(),
                resume: false,
                max_chapters: request.max_chapters,
                max_words: request.max_words,
            },
            execution.clone(),
        )?;
        if run.mode != Some(mode) {
            return Err("Unverified workflow mode.".into());
        }
        warnings.extend(run.warnings.clone());
        let scored = score_refinement_run(run, route_label, adjustments.clone());
        let previous_score = scored.adjusted_quality_score;
        all_adjustments.extend(adjustments);
        passes.push(refinement_pass_summary(pass_number, scored));

        if pass_number > 1 {
            let baseline_score =
                passes.first().map(|pass| pass.quality_score).unwrap_or(previous_score);
            if previous_score - baseline_score >= min_quality_delta {
                break;
            }
        }
    }

    let baseline =
        passes.first().ok_or_else(|| "Multi-pass refinement produced no passes.".to_string())?;
    let final_pass =
        passes.last().ok_or_else(|| "Multi-pass refinement produced no final pass.".to_string())?;
    let quality_delta = round_tenth(final_pass.quality_score - baseline.quality_score);
    let status =
        if passes.iter().all(|pass| pass.status == "completed") { "completed" } else { "partial" }
            .to_string();
    let report_path = output_root
        .join("reports")
        .join(format!("{}-multi-pass-refinement.json", slugify(&scenario.id)));
    let result = MultiPassRefinementResult {
        schema_version: 1,
        mode: Some(mode),
        totals: accounting::aggregate(
            mode,
            &passes.iter().map(|pass| pass.totals.clone()).collect::<Vec<_>>(),
        ),
        scenario_id: scenario.id,
        status,
        total_passes: passes.len(),
        completed_passes: passes.iter().filter(|pass| pass.status == "completed").count(),
        baseline_run_id: baseline.run_id.clone(),
        final_run_id: final_pass.run_id.clone(),
        baseline_quality_score: baseline.quality_score,
        final_quality_score: final_pass.quality_score,
        quality_delta,
        passes,
        adjustments: all_adjustments,
        report_path: path_string(&report_path),
        warnings,
    };
    write_json_file(&report_path, &result)?;
    Ok(result)
}

/// Implements the load scenario operation for Context refinement.
fn load_scenario(
    scenario_path: Option<&str>,
    scenario: Option<LongFormGenerationScenario>,
) -> Result<LongFormGenerationScenario, String> {
    if scenario_path.is_some() && scenario.is_some() {
        return Err("Supply only one scenario or scenario path.".into());
    }
    if let Some(scenario) = scenario {
        return Ok(scenario);
    }
    let path = scenario_path
        .map(str::trim)
        .filter(|path| !path.is_empty())
        .ok_or_else(|| "A scenario or scenario path is required.".to_string())?;
    let contents = fs::read_to_string(path).map_err(|error| error.to_string())?;
    serde_json::from_str(&contents).map_err(|error| error.to_string())
}

/// Implements the validate scenario and output operation for Context refinement.
fn validate_scenario_and_output(
    scenario: &LongFormGenerationScenario,
    output_dir: &str,
) -> Result<(), String> {
    if scenario.id.trim().is_empty() {
        return Err("Scenario id is required.".to_string());
    }
    if scenario.name.trim().is_empty() {
        return Err("Scenario name is required.".to_string());
    }
    if scenario.target_length_words == 0 {
        return Err("Scenario target length must be greater than zero.".to_string());
    }
    if output_dir.trim().is_empty() {
        return Err("An output directory is required.".to_string());
    }
    Ok(())
}

/// Implements the context combinations operation for Context refinement.
fn context_combinations(
    scenario: &LongFormGenerationScenario,
    request_combinations: &[LongFormContextCombination],
) -> Vec<LongFormContextCombination> {
    if !request_combinations.is_empty() {
        request_combinations.to_vec()
    } else if !scenario.context_combinations.is_empty() {
        scenario.context_combinations.clone()
    } else {
        vec![
            LongFormContextCombination {
                name: "Auto relevant".to_string(),
                mode: "auto".to_string(),
            },
            LongFormContextCombination {
                name: "Pinned only".to_string(),
                mode: "pinned".to_string(),
            },
        ]
    }
}

/// Implements the scenario with combinations operation for Context refinement.
fn scenario_with_combinations(
    scenario: &LongFormGenerationScenario,
    combinations: Vec<LongFormContextCombination>,
) -> LongFormGenerationScenario {
    let mut next = scenario.clone();
    next.context_combinations = combinations;
    next
}

/// Implements the context run summary operation for Context refinement.
fn context_run_summary(
    combination: &LongFormContextCombination,
    run: LongFormGenerationResult,
) -> ContextCombinationRun {
    let included_context = run
        .context_choices
        .iter()
        .flat_map(|choice| choice.included.iter().cloned())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    ContextCombinationRun {
        schema_version: run.schema_version,
        mode: run.mode,
        totals: run.totals,
        combination_name: combination.name.clone(),
        context_mode: combination.mode.clone(),
        run_id: run.run_id,
        route_mode: run.route_mode,
        route_reason: run.route_reason,
        status: run.status,
        quality_score: run.summary.quality_score,
        continuity_issues_open: run.summary.continuity_issues_open,
        word_count: run.summary.word_count,
        included_context,
        run_report_path: run.outputs.run_report_path,
        evaluation_path: run.outputs.evaluation_path,
        warnings: run.warnings,
    }
}

/// An incomplete experiment or tied format results cannot single out a preferred policy.
fn best_context_run(runs: &[ContextCombinationRun]) -> Option<&ContextCombinationRun> {
    if runs.len() < 2 || runs.iter().any(|r| r.status != "completed") {
        return None;
    }
    let best = runs.iter().max_by(|a, b| a.quality_score.total_cmp(&b.quality_score))?;
    (runs.iter().filter(|run| run.quality_score == best.quality_score).count() == 1).then_some(best)
}

/// Select only an existing retrieval policy. Every pass is rebuilt from the original
/// scenario, so the premise, withheld cases and planted contradictions stay frozen.
fn refinement_adjustments(
    pass_number: usize,
    scenario: &LongFormGenerationScenario,
    selected: &LongFormContextCombination,
) -> Vec<RefinementAdjustment> {
    if scenario.context_combinations.as_slice() == std::slice::from_ref(selected) {
        return Vec::new();
    }
    let previous = scenario
        .context_combinations
        .iter()
        .map(|c| c.mode.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    vec![RefinementAdjustment {
        pass_number,
        changed_dimension: "retrieval_policy".to_string(),
        previous_strategy: if previous.is_empty() { "default".to_string() } else { previous },
        new_strategy: selected.mode.clone(),
        reason: "Measure a single context policy against the unchanged source and rubric."
            .to_string(),
    }]
}

/// The compatibility field retains the observed score exactly, regardless of the number
/// of proposed or applied adjustments. Retrieval changes never earn points.
fn score_refinement_run(
    run: LongFormGenerationResult,
    route_label: String,
    adjustments_applied: Vec<RefinementAdjustment>,
) -> ScoredLongFormRun {
    let adjusted_quality_score = run.summary.quality_score;
    ScoredLongFormRun { run, route_label, adjusted_quality_score, adjustments_applied }
}

/// Implements the refinement pass summary operation for Context refinement.
fn refinement_pass_summary(
    pass_number: usize,
    scored: ScoredLongFormRun,
) -> MultiPassRefinementPass {
    MultiPassRefinementPass {
        schema_version: scored.run.schema_version,
        mode: scored.run.mode,
        totals: scored.run.totals,
        pass_number,
        run_id: scored.run.run_id,
        status: scored.run.status,
        route_label: scored.route_label,
        route_mode: scored.run.route_mode,
        route_reason: scored.run.route_reason,
        quality_score: scored.adjusted_quality_score,
        continuity_issues_open: scored.run.summary.continuity_issues_open,
        run_report_path: scored.run.outputs.run_report_path,
        adjustments_applied: scored.adjustments_applied,
    }
}

/// Implements the write json file operation for Context refinement.
fn write_json_file(path: impl AsRef<Path>, value: &impl Serialize) -> Result<(), String> {
    if let Some(parent) = path.as_ref().parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let contents = serde_json::to_string_pretty(value).map_err(|error| error.to_string())?;
    fs::write(path, format!("{contents}\n")).map_err(|error| error.to_string())
}

/// Implements the round tenth operation for Context refinement.
fn round_tenth(value: f32) -> f32 {
    (value * 10.0).round() / 10.0
}

/// Implements the path string operation for Context refinement.
fn path_string(path: &Path) -> String {
    path.to_string_lossy().to_string()
}

/// Implements the slugify operation for Context refinement.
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
        "context-refinement".to_string()
    } else {
        trimmed.to_string()
    }
}
