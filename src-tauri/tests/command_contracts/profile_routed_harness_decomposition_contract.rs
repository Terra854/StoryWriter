// Locks the Tauri command contract for Profile Routed Harness Decomposition and protects the
// payload shape consumed by the TypeScript frontend.
use std::path::{Path, PathBuf};

use storytelling_ai_canvas_lib::cmd::stress_runner_long_form_generation::run_long_form_generation_harness;
use storytelling_ai_canvas_lib::cmd::stress_runner_story_quality::evaluate_story_quality;
use storytelling_ai_canvas_lib::models::stress_runner_long_form_generation::{
    LongFormGenerationRequest, LongFormModelProfileInput,
};
use storytelling_ai_canvas_lib::models::stress_runner_story_quality::{
    StoryQualityDocumentInput, StoryQualityEvaluationRequest,
};
use storytelling_ai_canvas_lib::services::stress_runner::step_store::read_durable_step;

/// Returns the repository fixture path shared by backend integration tests.
fn repo_fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("repo root")
        .join("tests")
        .join("fixtures")
        .join("stress")
        .join("long-form-generation-harness.scenario.json")
}

/// Builds a decomposed profile fixture used by this test module.
fn decomposed_profile() -> LongFormModelProfileInput {
    LongFormModelProfileInput {
        name: "Contract sparse profile".to_string(),
        model_name: "mock-contract-sparse".to_string(),
        decomposition_enabled: true,
        broad_rewrite_strategy: "full_document_markdown".to_string(),
        context_limit: 16_000,
    }
}

/// Checks that command contract exposes decomposed long form phase trace and resume records.
#[test]
fn command_contract_exposes_decomposed_long_form_phase_trace_and_resume_records() {
    let output = tempfile::tempdir().expect("output dir");
    let result = run_long_form_generation_harness(LongFormGenerationRequest {
        scenario_path: Some(repo_fixture_path().to_string_lossy().to_string()),
        scenario: None,
        output_dir: output.path().to_string_lossy().to_string(),
        model_service_address: "mock://profile-routed-command".to_string(),
        model_profile: Some(decomposed_profile()),
        resume: false,
        max_chapters: Some(2),
        max_words: Some(420),
    })
    .expect("command result");

    assert_eq!(result.route_mode, "decomposed");
    assert!(result.route_reason.contains("large-task decomposition"));
    assert!(result.phase_trace.iter().any(|phase| phase.phase_id == "assembly"));
    let resume_point = result.safe_resume_point.as_ref().expect("safe resume point");
    assert_eq!(resume_point.phase_id, "assembly");
    assert!(Path::new(&resume_point.artifact_path).exists());

    let run_root = Path::new(&result.outputs.trace_path).parent().expect("run root");
    let durable_path = run_root.join("resume").join("durable_steps").join("assembly.json");
    let durable = read_durable_step(&durable_path).expect("durable step");
    assert_eq!(durable.id, "assembly");
    assert_eq!(durable.route_mode.as_deref(), Some("decomposed"));

    let envelope = serde_json::to_value(&result).expect("json contract");
    assert_eq!(envelope["route_mode"], "decomposed");
    assert!(envelope["phase_trace"].as_array().is_some_and(|phases| phases.len() >= 7));
    assert!(envelope["safe_resume_point"]["artifact_path"].as_str().is_some());
}

/// Checks that command contract exposes decomposed story quality phase trace.
#[test]
fn command_contract_exposes_decomposed_story_quality_phase_trace() {
    let output = tempfile::tempdir().expect("output dir");
    let result = evaluate_story_quality(StoryQualityEvaluationRequest {
        run_id: "profile-routed-quality-command".to_string(),
        rubric_version: "story-quality-v1".to_string(),
        evaluator_type: "automated_local_rubric".to_string(),
        output_dir: output.path().to_string_lossy().to_string(),
        genre: "mystery".to_string(),
        evaluation_goals: vec!["check section aggregation".to_string()],
        model_profile: Some(decomposed_profile()),
        documents: vec![StoryQualityDocumentInput {
            document_id: "chapter-1".to_string(),
            title: "Chapter 1".to_string(),
            content: "# Chapter 1\n\nMara crossed the bridge because the bell had rung. \"You heard it too,\" she said, and the lantern hissed in her hand.\n\nThe city below answered with smoke, so she chose the stairs and accepted the cost.".to_string(),
        }],
    })
    .expect("quality command");

    assert_eq!(result.route_mode, "decomposed");
    assert!(result.phase_trace.iter().any(|phase| phase.phase_id == "section_scoring"));
    assert!(result.phase_trace.iter().any(|phase| phase.phase_id == "final_summary"));
    assert_eq!(
        result.safe_resume_point.as_ref().map(|point| point.phase_id.as_str()),
        Some("final_summary")
    );

    let envelope = serde_json::to_value(&result).expect("json contract");
    assert_eq!(envelope["route_mode"], "decomposed");
    assert!(envelope["aggregation_summary"]["finding_count"].as_u64().is_some());
    assert!(envelope["phase_artifacts"].as_array().is_some_and(|artifacts| artifacts.len() >= 5));
}
