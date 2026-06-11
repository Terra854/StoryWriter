// Defines Rust backend wiring for Story quality.
use crate::models::stress_runner_story_quality::{
    StoryQualityEvaluationRequest, StoryQualityEvaluationResult,
};

/// Implements the evaluate story quality cli operation for Story quality.
pub fn evaluate_story_quality_cli(
    request: StoryQualityEvaluationRequest,
) -> Result<StoryQualityEvaluationResult, String> {
    crate::services::stress_runner::story_quality::evaluate_story_quality(request)
}
