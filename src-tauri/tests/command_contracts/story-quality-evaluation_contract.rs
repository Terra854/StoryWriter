// Locks the Tauri command contract for Story Quality Evaluation and protects the payload shape
// consumed by the TypeScript frontend.
use std::fs;
use std::path::{Path, PathBuf};

use storytelling_ai_canvas_lib::cmd::stress_runner_story_quality::evaluate_story_quality;
use storytelling_ai_canvas_lib::models::stress_runner_story_quality::StoryQualityEvaluationRequest;

/// Returns the repository fixture path shared by backend integration tests.
fn repo_fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("repo root")
        .join("tests")
        .join("fixtures")
        .join("stress")
        .join("story-quality-evaluation.scenario.json")
}

/// Checks that story quality command returns structured rubric report.
#[test]
fn story_quality_command_returns_structured_rubric_report() {
    let output = tempfile::tempdir().expect("output dir");
    let fixture = fs::read_to_string(repo_fixture_path()).expect("fixture");
    let mut request: StoryQualityEvaluationRequest =
        serde_json::from_str(&fixture).expect("scenario json");
    request.output_dir = output.path().to_string_lossy().to_string();

    let result = evaluate_story_quality(request).expect("quality command result");

    assert_eq!(result.status, "completed");
    assert_eq!(result.rubric_version, "story-quality-v1");
    assert!(result.overall_score >= 1.0 && result.overall_score <= 5.0);
    assert!(result.findings.iter().any(|finding| finding.kind == "strength"));
    assert!(result.findings.iter().any(|finding| finding.kind == "weakness"));
    assert!(result.report_path.as_ref().is_some_and(|path| Path::new(path).exists()));

    let envelope = serde_json::to_value(&result).expect("json contract");
    assert!(envelope["scores"]["scene_craft"].as_f64().is_some());
    assert!(envelope["findings"].as_array().is_some());
    assert!(envelope["metrics"].as_array().is_some());
}
