// Exercises the Story Quality Evaluation CLI entrypoint and its durable report output.
use std::fs;
use std::path::{Path, PathBuf};

use storytelling_ai_canvas_lib::harness_cli::story_quality::evaluate_story_quality_cli;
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

/// Checks that cli entrypoint writes quality report.
#[test]
fn cli_entrypoint_writes_quality_report() {
    let output = tempfile::tempdir().expect("output dir");
    let fixture = fs::read_to_string(repo_fixture_path()).expect("fixture");
    let mut request: StoryQualityEvaluationRequest =
        serde_json::from_str(&fixture).expect("scenario json");
    request.output_dir = output.path().to_string_lossy().to_string();

    let result = evaluate_story_quality_cli(request).expect("cli result");

    assert_eq!(result.status, "completed");
    assert!(result.report_path.as_ref().is_some_and(|path| Path::new(path).exists()));
}
