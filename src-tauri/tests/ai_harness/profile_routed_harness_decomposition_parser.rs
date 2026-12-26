// Validates Profile Routed Harness Decomposition parser recovery for model responses that arrive in imperfect formats.
use storytelling_ai_canvas_lib::models::stress_runner_decomposition::{
    StressHarnessAggregationSummary, StressHarnessPhaseTrace,
};
use storytelling_ai_canvas_lib::models::stress_runner_long_form_generation::LongFormModelProfileInput;
use storytelling_ai_canvas_lib::models::stress_runner_story_quality::{
    StoryQualityDocumentInput, StoryQualityEvaluationRequest,
};
use storytelling_ai_canvas_lib::services::stress_runner::story_quality::evaluate_story_quality;

/// Checks that incomplete phase trace records recover default optional fields.
#[test]
fn incomplete_phase_trace_records_recover_default_optional_fields() {
    let trace: StressHarnessPhaseTrace = serde_json::from_value(serde_json::json!({
        "phase_id": "section_scoring",
        "phase_label": "Section Scoring",
        "route_mode": "decomposed",
        "status": "completed",
        "summary": "Recovered incomplete model phase artifact."
    }))
    .expect("phase trace");

    assert_eq!(trace.elapsed_task_ms, 0);
    assert_eq!(trace.elapsed_overall_ms, 0);
    assert!(trace.artifact_path.is_none());
    assert!(trace.safe_resume_point.is_none());
}

/// Checks that aggregation summary recovers from minimal phase response.
#[test]
fn aggregation_summary_recovers_from_minimal_phase_response() {
    let summary: StressHarnessAggregationSummary = serde_json::from_value(serde_json::json!({
        "summary": "Model returned no counts; app defaults recover safe zeros."
    }))
    .expect("aggregation summary");

    assert_eq!(summary.finding_count, 0);
    assert_eq!(summary.high_count, 0);
    assert_eq!(summary.warning_count, 0);
    assert_eq!(summary.info_count, 0);
}

/// Checks that decomposed quality evaluation collapses duplicate findings before aggregation.
#[test]
fn decomposed_quality_evaluation_collapses_duplicate_findings_before_aggregation() {
    let output = tempfile::tempdir().expect("output dir");
    let result = evaluate_story_quality(StoryQualityEvaluationRequest {
        run_id: "profile-routed-parser".to_string(),
        rubric_version: "story-quality-v1".to_string(),
        evaluator_type: "automated_local_rubric".to_string(),
        output_dir: output.path().to_string_lossy().to_string(),
        genre: "mystery".to_string(),
        evaluation_goals: vec![
            "same diagnostic goal".to_string(),
            "same diagnostic goal".to_string(),
            "a distinct private goal".to_string(),
        ],
        model_profile: Some(LongFormModelProfileInput {
            name: "Parser sparse profile".to_string(),
            model_name: "mock-parser-sparse".to_string(),
            decomposition_enabled: true,
            broad_rewrite_strategy: "full_document_markdown".to_string(),
            context_limit: 8_000,
        }),
        documents: vec![StoryQualityDocumentInput {
            document_id: "chapter-thin".to_string(),
            title: "Thin Chapter".to_string(),
            content:
                "# Thin Chapter\n\nThe scene happens. The scene happens.\n\nTODO: improve this."
                    .to_string(),
        }],
    })
    .expect("quality evaluation");

    assert_eq!(result.route_mode, "decomposed");
    let goals: Vec<_> =
        result.findings.iter().filter(|f| f.dimension == "evaluation_goals").collect();
    assert_eq!(goals.len(), 2);
    assert_eq!(result.aggregation_summary.duplicate_findings_removed, 1);
    assert!(goals
        .iter()
        .all(|g| !g.message.contains("private") && !g.message.contains("diagnostic")));
    assert!(result.phase_trace.iter().any(|phase| phase.phase_id == "deduplication"));
}
