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
use crate::models::project_workspace::ProjectWorkspace;
use crate::models::search_result::ValidateStoryEvidenceRequest;
use crate::models::story_memory::{source_version, SourceKey};
use crate::services::project_store::json_store::{read_json, write_json};
use crate::services::project_store::project_lifecycle::{now_rfc3339, read_workspace};
use crate::services::search::memory::validate_story_evidence;

/// Carries Continuity Issue State File data across the Continuity issue state backend
/// boundary.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
struct ContinuityIssueStateFile {
    #[serde(default)]
    issues: Vec<ContinuityIssueState>,
}

/// Use the qualified manuscript and ordered evidence, never provider-generated IDs,
/// descriptions, section labels or narrative wording, to reconnect a verified decision.
pub(super) fn decision_key(issue: &ContinuityIssue) -> Option<String> {
    if issue.verification != "verified" || !super::finding_evidence::has_proof(issue) {
        return None;
    }
    let mut anchors = issue
        .evidence
        .iter()
        .map(|a| (&a.source, &a.field, a.start, a.end, &a.quote))
        .collect::<Vec<_>>();
    anchors.sort_unstable();
    anchors.dedup();
    let mut entries = issue.related_entry_ids.clone();
    entries.sort();
    let mut facts = issue.related_fact_ids.clone();
    facts.sort();
    // Keep the existing identity for decisions with complete proof. A change
    // between record and internal evidence already changes the source identities.
    let payload = serde_json::to_string(&(
        &issue.story_id,
        &issue.document_id,
        &issue.current_fact,
        &issue.interpretation,
        anchors,
        entries,
        facts,
    ))
    .ok()?;
    Some(source_version(&payload))
}

/// Require an exact current story and a verified citation in that same manuscript.
fn checked_owner(
    workspace: &ProjectWorkspace,
    issue: &ContinuityIssue,
    requested_story: Option<&str>,
) -> Result<SourceKey, String> {
    let story = issue.story_id.as_deref().ok_or("Missing continuity source owner.")?;
    if requested_story != Some(story)
        || !workspace.documents.iter().any(|d| d.story_id == story && d.id == issue.document_id)
    {
        return Err("Continuity owner is stale or ambiguous.".into());
    }
    let source = SourceKey {
        project_id: workspace.project_id.clone(),
        kind: "manuscript".into(),
        story_id: Some(story.into()),
        document_id: issue.document_id.clone(),
    };
    if !issue.evidence.iter().any(|a| a.source == source && a.field == "body")
        || issue.evidence.iter().any(|a| {
            !issue
                .dependencies
                .iter()
                .any(|d| d.source == a.source && d.field == a.field && d.version == a.version)
        })
    {
        return Err("Review requires verified evidence for the selected manuscript.".into());
    }
    Ok(source)
}

/// Only store author decisions after checking the current files and unsaved overlays.
pub fn update_continuity_issue_state(
    request: UpdateContinuityIssueStateRequest,
) -> Result<ContinuityIssueStateResponse, String> {
    let root = Path::new(&request.project_path);
    let status = normalize_issue_status(&request.status)?;
    let workspace = read_workspace(root)?;
    let issue = request
        .issue
        .as_ref()
        .ok_or("Review requires the original finding. Run the audit again.")?;
    let key = decision_key(issue).ok_or("Unverified or disputed findings are review-only.")?;
    let owner = checked_owner(&workspace, issue, request.story_id.as_deref())?;
    if issue.id != request.issue_id
        || issue.document_id != request.document_id
        || issue.id != format!("finding_{key}")
    {
        return Err("Continuity finding does not match its selected owner.".into());
    }
    // The atomic rename protects a single write. Hold the existing project lock across
    // validation and read-modify-write so simultaneous decisions do not drop one another.
    let _guard = crate::services::project_store::atomic_write::SaveTransaction::begin(root)?;
    let checked = validate_story_evidence(ValidateStoryEvidenceRequest {
        project_path: request.project_path.clone(),
        anchors: issue.evidence.clone(),
        dependencies: issue.dependencies.clone(),
        loaded_documents: request.loaded_documents,
        allowed_sources: None,
    })?;
    if !checked.dependencies_current
        || checked.results.len() != issue.evidence.len()
        || checked.results.iter().any(|r| r.status != "current")
    {
        return Err("Continuity evidence is stale. Run the audit again before deciding.".into());
    }
    let mut file = read_state_file(root)?;
    let state = ContinuityIssueState {
        source: Some(owner),
        decision_key: Some(key),
        dependencies: issue.dependencies.clone(),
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
    Ok(ContinuityIssueStateResponse { state, states: file.issues, workspace })
}

/// Implements the create planned revision from continuity issue operation for Continuity issue
/// state.
pub fn create_planned_revision_from_continuity_issue(
    request: PlannedRevisionFromContinuityIssueRequest,
) -> Result<ContinuityIssueStateResponse, String> {
    // Planning a review does not endorse the model's suggested correction.
    let note = request.note.or_else(|| {
        Some(format!("Model interpretation for review — {}", request.issue.message))
    });
    update_continuity_issue_state(UpdateContinuityIssueStateRequest {
        project_path: request.project_path,
        document_id: request.document_id,
        story_id: request.story_id,
        loaded_documents: request.loaded_documents,
        issue_id: request.issue.id.clone(),
        issue: Some(request.issue),
        status: "planned_revision".to_string(),
        note,
    })
}

/// Match only verified, unambiguous findings from the same source versions. Never
/// rewrite legacy history on read or guess among duplicate chapter owners.
pub(super) fn apply_persisted_issue_states(
    root: &Path,
    workspace: &ProjectWorkspace,
    story_id: &str,
    document_id: &str,
    issues: &mut [ContinuityIssue],
) -> Result<Vec<ContinuityIssueState>, String> {
    let states = read_continuity_issue_states(root)?;
    let owner = SourceKey {
        project_id: workspace.project_id.clone(),
        kind: "manuscript".into(),
        story_id: Some(story_id.into()),
        document_id: document_id.into(),
    };
    let unique_owner = workspace.documents.iter().filter(|d| d.id == document_id).count() == 1;
    let mut unresolved = Vec::new();
    for state in states.iter().filter(|s| s.document_id == document_id) {
        let legacy = state.source.is_none() && state.decision_key.is_none();
        if legacy && !unique_owner {
            unresolved.push(state.clone());
            continue;
        }
        if !legacy && state.source.as_ref() != Some(&owner) {
            continue;
        }
        let mut matching = issues.iter_mut().filter(|issue| {
            if issue.story_id.as_deref() != Some(story_id) || decision_key(issue).is_none() {
                return false;
            }
            if legacy {
                return issue.id == state.issue_id
                    || decision_key(issue)
                        .is_some_and(|key| format!("finding_{key}") == state.issue_id);
            }
            state.decision_key.is_some()
                && decision_key(issue) == state.decision_key
                && issue.dependencies == state.dependencies
        });
        let Some(issue) = matching.next() else {
            if legacy && issues.iter().any(|item| item.id == state.issue_id) {
                unresolved.push(state.clone());
            }
            continue;
        };
        if matching.next().is_some() {
            unresolved.push(state.clone());
            continue;
        }
        issue.status = state.status.clone();
    }
    Ok(unresolved)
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
        existing.source == state.source
            && existing.decision_key == state.decision_key
            && existing.dependencies == state.dependencies
    }) {
        *existing = state;
        return;
    }
    states.push(state);
    states.sort_by(|left, right| {
        left.source
            .cmp(&right.source)
            .then(left.document_id.cmp(&right.document_id))
            .then(left.issue_id.cmp(&right.issue_id))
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
