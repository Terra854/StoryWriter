// Implements stress-harness behavior for Step store. Runs write explicit artifacts and keep
// generated projects separate from normal author workflows.
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// Carries Durable Step data across the Step store backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DurableStep {
    pub id: String,
    pub status: String,
    pub completed_at: Option<String>,
    #[serde(default)]
    pub route_mode: Option<String>,
    #[serde(default)]
    pub artifact_path: Option<String>,
    #[serde(default)]
    pub safe_resume_point: Option<String>,
    #[serde(default)]
    pub summary: Option<String>,
}

/// Implements the write durable step operation for Step store.
pub fn write_durable_step(root: impl AsRef<Path>, step: &DurableStep) -> Result<String, String> {
    let path = durable_step_path(root, &step.id);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let contents = serde_json::to_string_pretty(step).map_err(|error| error.to_string())?;
    fs::write(&path, format!("{contents}\n")).map_err(|error| error.to_string())?;
    Ok(path.to_string_lossy().to_string())
}

/// Implements the read durable step operation for Step store.
pub fn read_durable_step(path: impl AsRef<Path>) -> Result<DurableStep, String> {
    let contents = fs::read_to_string(path).map_err(|error| error.to_string())?;
    serde_json::from_str(&contents).map_err(|error| error.to_string())
}

/// Implements the durable step path operation for Step store.
pub fn durable_step_path(root: impl AsRef<Path>, step_id: &str) -> PathBuf {
    root.as_ref().join("durable_steps").join(format!("{}.json", sanitize_step_id(step_id)))
}

/// Implements the sanitize step id operation for Step store.
fn sanitize_step_id(step_id: &str) -> String {
    let mut output = String::new();
    for character in step_id.chars() {
        if character.is_ascii_alphanumeric() || character == '-' || character == '_' {
            output.push(character);
        } else if !output.ends_with('-') {
            output.push('-');
        }
    }
    let trimmed = output.trim_matches('-');
    if trimmed.is_empty() {
        "step".to_string()
    } else {
        trimmed.to_string()
    }
}
