// Implements continuity-review behavior for Continuity issue state. Findings and suggested
// edits stay reviewable instead of mutating manuscript files directly.
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::models::continuity_issue::ContinuityIssue;
use crate::models::continuity_issue_state::{
    ContinuityIssueState, ContinuityIssueStateResponse, PlannedRevisionFromContinuityIssueRequest,
    UpdateContinuityIssueStateRequest,
};
use crate::services::project_store::json_store::{read_json, write_json};
use crate::services::project_store::project_lifecycle::{now_rfc3339, read_workspace};

/// Carries Continuity Issue State File data across the Continuity issue state backend
/// boundary.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
struct ContinuityIssueStateFile {
    #[serde(default)]
    issues: Vec<ContinuityIssueState>,
}

/// Implements the update continuity issue state operation for Continuity issue state.
pub fn update_continuity_issue_state(
    request: UpdateContinuityIssueStateRequest,
) -> Result<ContinuityIssueStateResponse, String> {
    let root = Path::new(&request.project_path);
    let status = normalize_issue_status(&request.status)?;
    let mut file = read_state_file(root)?;
    let state = ContinuityIssueState {
        document_id: required_text(
            &request.document_id,
            "Continuity issue document id is required.",
        )?,
        issue_id: required_text(&request.issue_id, "Continuity issue id is required.")?,
        status,
        note: request.note.filter(|note| !note.trim().is_empty()),
        updated_at: now_rfc3339(),
    };
    upsert_state(&mut file.issues, state.clone());
    write_state_file(root, &file)?;
    Ok(ContinuityIssueStateResponse {
        state,
        states: file.issues,
        workspace: read_workspace(root)?,
    })
}

/// Implements the create planned revision from continuity issue operation for Continuity issue
/// state.
pub fn create_planned_revision_from_continuity_issue(
    request: PlannedRevisionFromContinuityIssueRequest,
) -> Result<ContinuityIssueStateResponse, String> {
    let note = request.note.or_else(|| {
        request.issue.suggested_action.clone().or_else(|| Some(request.issue.message.clone()))
    });
    update_continuity_issue_state(UpdateContinuityIssueStateRequest {
        project_path: request.project_path,
        document_id: request.document_id,
        issue_id: request.issue.id,
        status: "planned_revision".to_string(),
        note,
    })
}

/// Implements the apply persisted issue states operation for Continuity issue state.
pub fn apply_persisted_issue_states(
    root: &Path,
    issues: &mut [ContinuityIssue],
) -> Result<Vec<ContinuityIssueState>, String> {
    let states = read_continuity_issue_states(root)?;
    for issue in issues {
        if let Some(state) = states
            .iter()
            .find(|state| state.document_id == issue.document_id && state.issue_id == issue.id)
        {
            issue.status = state.status.clone();
        }
    }
    Ok(states)
}

/// Implements the read continuity issue states operation for Continuity issue state.
pub fn read_continuity_issue_states(root: &Path) -> Result<Vec<ContinuityIssueState>, String> {
    Ok(read_state_file(root)?.issues)
}

/// Implements the normalize issue status operation for Continuity issue state.
pub fn normalize_issue_status(status: &str) -> Result<String, String> {
    let normalized = status.trim().to_ascii_lowercase().replace('-', "_");
    match normalized.as_str() {
        "open" => Ok("open".to_string()),
        "resolved" => Ok("resolved".to_string()),
        "ignored" | "ignore" | "ignored_for_now" => Ok("ignored".to_string()),
        "planned" | "planned_revision" | "revision_planned" => Ok("planned_revision".to_string()),
        _ => Err("Continuity issue status must be open, resolved, ignored, or planned_revision."
            .to_string()),
    }
}

/// Implements the upsert state operation for Continuity issue state.
fn upsert_state(states: &mut Vec<ContinuityIssueState>, state: ContinuityIssueState) {
    if let Some(existing) = states.iter_mut().find(|existing| {
        existing.document_id == state.document_id && existing.issue_id == state.issue_id
    }) {
        *existing = state;
        return;
    }
    states.push(state);
    states.sort_by(|left, right| {
        left.document_id.cmp(&right.document_id).then(left.issue_id.cmp(&right.issue_id))
    });
}

/// Implements the read state file operation for Continuity issue state.
fn read_state_file(root: &Path) -> Result<ContinuityIssueStateFile, String> {
    let path = state_path(root);
    if !path.exists() {
        return Ok(ContinuityIssueStateFile::default());
    }
    read_json(path)
}

/// Implements the write state file operation for Continuity issue state.
fn write_state_file(root: &Path, file: &ContinuityIssueStateFile) -> Result<(), String> {
    let path = state_path(root);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    write_json(path, file)
}

/// Implements the state path operation for Continuity issue state.
fn state_path(root: &Path) -> PathBuf {
    root.join("ai").join("continuity-issue-states.json")
}

/// Implements the required text operation for Continuity issue state.
fn required_text(value: &str, message: &str) -> Result<String, String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        Err(message.to_string())
    } else {
        Ok(trimmed.to_string())
    }
}
