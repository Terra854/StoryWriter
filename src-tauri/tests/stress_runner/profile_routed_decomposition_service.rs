// Exercises Profile Routed Decomposition service behavior below the Tauri command layer.
use std::path::Path;

use storytelling_ai_canvas_lib::models::stress_runner_long_form_generation::{
    LongFormContextCombination, LongFormGenerationRequest, LongFormGenerationScenario,
    LongFormModelProfileInput, LongFormScenarioFixture, LongFormStoryPlan,
};
use storytelling_ai_canvas_lib::models::stress_runner_story_quality::{
    StoryQualityDocumentInput, StoryQualityEvaluationRequest,
};
use storytelling_ai_canvas_lib::services::ai_harness::large_task_routing::{
    select_large_task_route_for_profile, LargeTaskProfileRouteInput, LargeTaskWorkflow,
};
use storytelling_ai_canvas_lib::services::stress_runner::long_form_generation::run_long_form_generation_harness;
use storytelling_ai_canvas_lib::services::stress_runner::story_quality::evaluate_story_quality;

/// Builds a deterministic scenario fixture for harness and stress-runner tests.
fn scenario(id: &str) -> LongFormGenerationScenario {
    LongFormGenerationScenario {
        id: id.to_string(),
        name: "Profile Routed Decomposition".to_string(),
        genre: "fantasy".to_string(),
        target_length_words: 2_400,
        story_count: 1,
        worldbuilding_density: "dense".to_string(),
        timeline_complexity: "branching".to_string(),
        fixture: LongFormScenarioFixture {
            mode: "generate".to_string(),
            seed: "profile-routed".to_string(),
            required_categories: vec!["characters".to_string(), "locations".to_string()],
            intentional_contradictions: 1,
        },
        workflows: vec!["outline_story".to_string(), "quality_evaluate".to_string()],
        context_combinations: vec![LongFormContextCombination {
            name: "automatic context".to_string(),
            mode: "automatic".to_string(),
        }],
        evaluation_goals: vec!["compare direct and decomposed routes".to_string()],
        story_plan: Some(LongFormStoryPlan {
            title: "Profile Routed Trial".to_string(),
            premise: "A constrained model profile must process a large harness scenario in parts."
                .to_string(),
            chapter_titles: vec!["First Phase".to_string(), "Second Phase".to_string()],
        }),
    }
}

/// Builds a profile fixture used by this test module.
fn profile(decomposition_enabled: bool) -> LongFormModelProfileInput {
    LongFormModelProfileInput {
        name: if decomposition_enabled {
            "Sparse decomposed".to_string()
        } else {
            "Dense direct".to_string()
        },
        model_name: "mock-profile-routed".to_string(),
        decomposition_enabled,
        broad_rewrite_strategy: "full_document_markdown".to_string(),
        context_limit: 16_000,
    }
}

/// Checks that route selector chooses decomposed or direct by model profile.
#[test]
fn route_selector_chooses_decomposed_or_direct_by_model_profile() {
    let decomposed = select_large_task_route_for_profile(
        LargeTaskWorkflow::LongFormGeneration,
        Some(LargeTaskProfileRouteInput {
            decomposition_enabled: true,
            broad_rewrite_strategy: "full_document_markdown",
            context_limit: 16_000,
        }),
        14_000,
        2_000,
        Some("long_form_generation"),
    );
    assert_eq!(decomposed.route_mode, "decomposed");
    assert!(decomposed.reason.contains("large-task decomposition"));

    let direct = select_large_task_route_for_profile(
        LargeTaskWorkflow::StoryQualityEvaluation,
        Some(LargeTaskProfileRouteInput {
            decomposition_enabled: false,
            broad_rewrite_strategy: "full_document_markdown",
            context_limit: 128_000,
        }),
        14_000,
        2_000,
        Some("story_quality_evaluation"),
    );
    assert_eq!(direct.route_mode, "direct");
    assert!(direct.reason.contains("disabled"));
}

/// Checks that long form generation records decomposed phase artifacts and resume point.
#[test]
fn long_form_generation_records_decomposed_phase_artifacts_and_resume_point() {
    let output = tempfile::tempdir().expect("output dir");
    let result = run_long_form_generation_harness(LongFormGenerationRequest {
        scenario_path: None,
        scenario: Some(scenario("profile-routed-long-form")),
        output_dir: output.path().to_string_lossy().to_string(),
        model_service_address: "mock://profile-routed".to_string(),
        model_profile: Some(profile(true)),
        resume: false,
        max_chapters: Some(2),
        max_words: Some(600),
    })
    .expect("decomposed long-form result");

    assert_eq!(result.route_mode, "decomposed");
    assert_eq!(result.phase_trace.first().map(|phase| phase.phase_id.as_str()), Some("outline"));
    assert!(result.phase_trace.iter().any(|phase| phase.phase_id == "assembly"));
    assert!(result
        .phase_artifacts
        .iter()
        .all(|artifact| Path::new(&artifact.artifact_path).exists()));
    assert_eq!(
        result.safe_resume_point.as_ref().map(|point| point.phase_id.as_str()),
        Some("assembly")
    );
    assert!(result.aggregation_summary.finding_count >= result.quality_findings.len());
}

/// Checks that story quality records decomposed section scoring and aggregation.
#[test]
fn story_quality_records_decomposed_section_scoring_and_aggregation() {
    let output = tempfile::tempdir().expect("output dir");
    let result = evaluate_story_quality(StoryQualityEvaluationRequest {
        run_id: "profile-routed-quality".to_string(),
        rubric_version: "story-quality-v1".to_string(),
        evaluator_type: "automated_local_rubric".to_string(),
        output_dir: output.path().to_string_lossy().to_string(),
        genre: "fantasy".to_string(),
        evaluation_goals: vec!["confirm findings aggregate".to_string()],
        model_profile: Some(profile(true)),
        documents: vec![
            StoryQualityDocumentInput {
                document_id: "chapter-a".to_string(),
                title: "Chapter A".to_string(),
                content: "# Chapter A\n\nMara crossed the cold bridge before dawn. \"The bell has rung,\" she said, gripping the wet rail while the lantern smoked behind her.\n\nBecause the city below had gone quiet, she stepped forward and made the choice that would cost her home.".to_string(),
            },
            StoryQualityDocumentInput {
                document_id: "chapter-b".to_string(),
                title: "Chapter B".to_string(),
                content: "# Chapter B\n\nThe scene happens. The scene happens.\n\nTODO: improve this before evaluation.".to_string(),
            },
        ],
    })
    .expect("quality result");

    assert_eq!(result.route_mode, "decomposed");
    assert!(result.phase_trace.iter().any(|phase| phase.phase_id == "section_scoring"));
    assert!(result.phase_trace.iter().any(|phase| phase.phase_id == "rubric_aggregation"));
    assert_eq!(
        result.safe_resume_point.as_ref().map(|point| point.phase_id.as_str()),
        Some("final_summary")
    );
    assert!(result.aggregation_summary.finding_count >= 1);
    assert!(result
        .phase_artifacts
        .iter()
        .all(|artifact| Path::new(&artifact.artifact_path).exists()));
}

/// Checks that direct profile uses direct harness route with fallback trace.
#[test]
fn direct_profile_uses_direct_harness_route_with_fallback_trace() {
    let output = tempfile::tempdir().expect("output dir");
    let result = run_long_form_generation_harness(LongFormGenerationRequest {
        scenario_path: None,
        scenario: Some(scenario("profile-routed-direct")),
        output_dir: output.path().to_string_lossy().to_string(),
        model_service_address: "mock://profile-routed".to_string(),
        model_profile: Some(profile(false)),
        resume: false,
        max_chapters: Some(1),
        max_words: Some(240),
    })
    .expect("direct long-form result");

    assert_eq!(result.route_mode, "direct");
    assert_eq!(result.phase_trace.len(), 1);
    assert_eq!(result.phase_trace[0].phase_id, "direct_generation");
    assert!(result.phase_artifacts.is_empty());
    assert!(result.safe_resume_point.is_none());
}
