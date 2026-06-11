// Guards Stress performance budgets with deterministic fixture projects.
use std::time::{Duration, Instant};

use storytelling_ai_canvas_lib::models::stress_runner_long_form_generation::{
    LongFormContextCombination, LongFormGenerationRequest, LongFormGenerationScenario,
    LongFormScenarioFixture, LongFormStoryPlan,
};
use storytelling_ai_canvas_lib::services::stress_runner::long_form_generation::run_long_form_generation_harness;

/// Checks that deterministic stress run completes under phase83 baseline.
#[test]
fn deterministic_stress_run_completes_under_phase83_baseline() {
    let output = tempfile::tempdir().expect("output dir");
    let request = LongFormGenerationRequest {
        scenario_path: None,
        scenario: Some(LongFormGenerationScenario {
            id: "phase83-stress-perf".to_string(),
            name: "Phase 83 Stress Perf".to_string(),
            genre: "adventure".to_string(),
            target_length_words: 600,
            story_count: 1,
            worldbuilding_density: "moderate".to_string(),
            timeline_complexity: "linear".to_string(),
            fixture: LongFormScenarioFixture {
                mode: "generate".to_string(),
                seed: "phase83".to_string(),
                required_categories: vec!["characters".to_string(), "locations".to_string()],
                intentional_contradictions: 1,
            },
            workflows: vec![
                "outline_story".to_string(),
                "draft_chapters".to_string(),
                "quality_evaluate".to_string(),
            ],
            context_combinations: vec![LongFormContextCombination {
                name: "automatic".to_string(),
                mode: "automatic".to_string(),
            }],
            evaluation_goals: vec!["baseline completes".to_string()],
            story_plan: Some(LongFormStoryPlan {
                title: "Phase 83 Baseline".to_string(),
                premise: "A deterministic stress fixture records local harness cost.".to_string(),
                chapter_titles: vec!["First Signal".to_string(), "Second Signal".to_string()],
            }),
        }),
        output_dir: output.path().to_string_lossy().to_string(),
        model_service_address: String::new(),
        model_profile: None,
        resume: false,
        max_chapters: Some(2),
        max_words: Some(360),
    };

    let started = Instant::now();
    let result = run_long_form_generation_harness(request).expect("stress harness");
    let elapsed = started.elapsed();
    eprintln!("PERF deterministic stress harness: {}ms (limit 10000ms)", elapsed.as_millis());
    assert!(elapsed <= Duration::from_secs(10));

    assert_eq!(result.status, "completed");
    assert_eq!(result.summary.chapters, 2);
    assert!(!result.outputs.run_report_path.is_empty());
}
