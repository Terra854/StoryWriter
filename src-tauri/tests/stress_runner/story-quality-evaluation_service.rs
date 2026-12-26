// Exercises Story Quality Evaluation service behavior below the Tauri command layer.
use std::path::Path;

use storytelling_ai_canvas_lib::models::stress_runner_story_quality::{
    StoryQualityDocumentInput, StoryQualityEvaluationRequest,
};
use storytelling_ai_canvas_lib::services::stress_runner::story_quality::evaluate_story_quality;

/// Builds a request fixture for the workflow under test.
fn request(output_dir: String) -> StoryQualityEvaluationRequest {
    StoryQualityEvaluationRequest {
        run_id: "service-quality".to_string(),
        rubric_version: "story-quality-v1".to_string(),
        evaluator_type: "automated_local_rubric".to_string(),
        output_dir,
        genre: "mystery".to_string(),
        evaluation_goals: vec!["find weak scene craft".to_string()],
        model_profile: None,
        documents: vec![
            StoryQualityDocumentInput {
                document_id: "chapter-rich".to_string(),
                title: "Rich Chapter".to_string(),
                content: "# Rich Chapter\n\nLena crossed the cold platform before dawn, the iron rail wet under her palm. \"You heard it too,\" she said, holding back the fear that would make her voice shake.\n\nBecause the bell had rung from the sealed tower, she stepped through smoke and followed the warm thread of light to the stairs. She wanted proof, but what waited above was grief wearing her brother's coat.".to_string(),
            },
            StoryQualityDocumentInput {
                document_id: "chapter-thin".to_string(),
                title: "Thin Chapter".to_string(),
                content: "# Thin Chapter\n\nThe scene happens. The scene happens.\n\nThe character does things. TODO: improve this.".to_string(),
            },
        ],
    }
}

/// Checks that service scores documents and writes durable evaluation report.
#[test]
fn service_scores_documents_and_writes_durable_evaluation_report() {
    let output = tempfile::tempdir().expect("output dir");
    let result = evaluate_story_quality(request(output.path().to_string_lossy().to_string()))
        .expect("service result");

    assert_eq!(result.status, "completed");
    assert_eq!(result.metrics.len(), 2);
    assert!(result.scores.scene_craft.is_none());
    assert!(result.scores.response_format_adherence < 5.0);
    assert!(result.summary.contains("Format adherence"));
    assert!(result.findings.iter().any(|finding| finding.document_id == "chapter-thin"));
    assert!(result.report_path.as_ref().is_some_and(|path| Path::new(path).exists()));
}

/// Checks that service rejects empty document sets.
#[test]
fn service_rejects_empty_document_sets() {
    let output = tempfile::tempdir().expect("output dir");
    let error = evaluate_story_quality(StoryQualityEvaluationRequest {
        run_id: "empty-quality".to_string(),
        rubric_version: String::new(),
        evaluator_type: String::new(),
        output_dir: output.path().to_string_lossy().to_string(),
        genre: String::new(),
        evaluation_goals: Vec::new(),
        model_profile: None,
        documents: Vec::new(),
    })
    .expect_err("empty docs should fail");

    assert!(error.contains("requires at least one document"));
}

/// Descriptive style signals do not influence structural results or rank creative prose.
#[test]
fn dialogue_and_keyword_counts_are_descriptive_only() {
    let mut data = request(String::new());
    data.documents.truncate(1);
    let first = evaluate_story_quality(data.clone()).unwrap();
    data.documents[0].content = "No one spoke.".into();
    let second = evaluate_story_quality(data).unwrap();
    assert_ne!(first.metrics[0].dialogue_count, second.metrics[0].dialogue_count);
    assert_eq!(first.scores, second.scores);
    assert_eq!(first.overall_score, second.overall_score);
    assert_eq!(first.scores.voice, None);
}
