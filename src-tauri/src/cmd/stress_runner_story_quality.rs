// Exposes Stress runner story quality operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::stress_runner_story_quality::{
    StoryQualityEvaluationRequest, StoryQualityEvaluationResult,
};

/// Handles the evaluate story quality Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn evaluate_story_quality(
    request: StoryQualityEvaluationRequest,
) -> Result<StoryQualityEvaluationResult, String> {
    crate::services::stress_runner::story_quality::evaluate_story_quality(request)
}
