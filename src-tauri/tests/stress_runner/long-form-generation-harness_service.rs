// Exercises Long Form Generation Harness service behavior below the Tauri command layer.
use std::fs;
use std::path::Path;

use storytelling_ai_canvas_lib::models::project_manifest::ProjectManifest;
use storytelling_ai_canvas_lib::models::stress_runner_long_form_generation::{
    LongFormContextCombination, LongFormGenerationRequest, LongFormGenerationScenario,
    LongFormScenarioFixture, LongFormStoryPlan,
};
use storytelling_ai_canvas_lib::services::stress_runner::long_form_generation::run_long_form_generation_harness;

/// Builds a deterministic scenario fixture for harness and stress-runner tests.
fn scenario() -> LongFormGenerationScenario {
    LongFormGenerationScenario {
        id: "service-long-form".to_string(),
        name: "Service Long Form".to_string(),
        genre: "mystery".to_string(),
        target_length_words: 640,
        story_count: 1,
        worldbuilding_density: "dense".to_string(),
        timeline_complexity: "linear".to_string(),
        fixture: LongFormScenarioFixture {
            mode: "generate".to_string(),
            seed: "service-seed".to_string(),
            required_categories: vec!["characters".to_string(), "locations".to_string()],
            intentional_contradictions: 2,
        },
        workflows: vec![
            "outline_story".to_string(),
            "draft_chapters".to_string(),
            "quality_evaluate".to_string(),
        ],
        context_combinations: vec![LongFormContextCombination {
            name: "automatic evidence".to_string(),
            mode: "automatic".to_string(),
        }],
        evaluation_goals: vec!["trace complete artifact".to_string()],
        story_plan: Some(LongFormStoryPlan {
            title: "Service Trial".to_string(),
            premise: "A test story exercises durable harness output.".to_string(),
            chapter_titles: vec!["First Signal".to_string(), "Second Signal".to_string()],
        }),
    }
}

/// Asserts that a harness output artifact was written to disk.
fn assert_file(path: &str) {
    assert!(Path::new(path).exists(), "{path} should exist");
}

/// Checks that service creates test project trace evaluation and report outputs.
#[test]
fn service_creates_test_project_trace_evaluation_and_report_outputs() {
    let output = tempfile::tempdir().expect("output dir");
    let result = run_long_form_generation_harness(LongFormGenerationRequest {
        scenario_path: None,
        scenario: Some(scenario()),
        output_dir: output.path().to_string_lossy().to_string(),
        model_service_address: String::new(),
        model_profile: None,
        resume: false,
        max_chapters: Some(2),
        max_words: Some(360),
    })
    .expect("service result");

    assert_eq!(result.status, "completed");
    assert_eq!(result.summary.chapters, 2);
    assert_eq!(result.summary.continuity_issues_open, 2);
    assert!(result.warnings.iter().any(|warning| warning.contains("deterministic harness prose")));
    assert_file(&result.outputs.trace_path);
    assert_file(&result.outputs.evaluation_path);
    assert_file(&result.outputs.compatibility_report_path);
    assert_file(&result.outputs.run_report_path);

    let manifest: ProjectManifest = serde_json::from_str(
        &fs::read_to_string(Path::new(&result.project_path).join("storywriter.project.json"))
            .expect("manifest"),
    )
    .expect("manifest json");
    assert!(manifest.is_test_artifact);

    let trace = fs::read_to_string(&result.outputs.trace_path).expect("trace");
    assert!(trace.contains("\"step\":\"create_fixture\""));
    assert!(trace.contains("\"step\":\"draft_chapters\""));
    assert!(trace.contains("\"context_choice\""));

    let report = fs::read_to_string(&result.outputs.run_report_path).expect("run report");
    assert!(report.contains("\"status\": \"completed\""));
    assert!(report.contains("\"context_choices\""));
}
