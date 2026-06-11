// Implements AI harness behavior for Model client. Model output is parsed, repaired, traced,
// or staged so author content is never silently overwritten.
use crate::models::model_profile::ModelProfile;

/// Implements the validate profile operation for Model client.
pub fn validate_profile(profile: &ModelProfile) -> Result<(), String> {
    if profile.model_service_address.trim().is_empty() {
        return Err("Model service address is required".to_string());
    }
    if profile.model_name.trim().is_empty() {
        return Err("Model name is required".to_string());
    }
    Ok(())
}
