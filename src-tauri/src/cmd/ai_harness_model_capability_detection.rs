// Exposes Ai harness model capability detection operations as Tauri commands. Command
// functions deserialize renderer payloads, delegate to services, and return frontend-safe
// errors.
use crate::models::ai_harness_model_capability_detection::{
    DetectModelCapabilitiesRequest, ModelCapabilityDetectionResult,
};
use crate::services::ai_harness::model_capability_detection;

/// Handles the detect model capabilities Tauri command by delegating to the service layer.
#[tauri::command]
pub async fn detect_model_capabilities(
    request: DetectModelCapabilitiesRequest,
) -> Result<ModelCapabilityDetectionResult, String> {
    model_capability_detection::detect_model_capabilities(request).await
}
