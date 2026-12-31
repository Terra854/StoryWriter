//! Prior continuity decisions are separate read-only sources. Their original
//! records contain no passages, so imports never fabricate citation anchors.
use super::*;
use crate::models::{continuity_issue_state::ContinuityIssueState, story_memory::source_version};

const UNAVAILABLE:&str="Existing continuity plans could not be read. Check the continuity state file before importing.";
const STALE: &str =
    "The planned revision changed or its chapter is ambiguous. Refresh and review the source.";

/// Plan identity includes the exact prior decision and its source versions.
#[derive(Debug, Serialize)]
pub(super) struct Plan {
    plan_key: String,
    #[serde(flatten)]
    state: ContinuityIssueState,
}

/// Only the existing states are read, never written or migrated.
#[derive(Deserialize)]
struct States {
    issues: Vec<ContinuityIssueState>,
}

/// Do not silently truncate a damaged or unexpectedly large state collection.
pub(super) fn read(root: &Path) -> Result<Vec<Plan>, String> {
    let Some(raw) = read_sidecar(root, "ai", "continuity-issue-states.json", 8 * 1024 * 1024)
        .map_err(|_| UNAVAILABLE)?
    else {
        return Ok(vec![]);
    };
    let rows: States = serde_json::from_str(&raw).map_err(|_| UNAVAILABLE)?;
    if rows.issues.len() > 10_000 {
        return Err(UNAVAILABLE.into());
    }
    rows.issues
        .into_iter()
        .filter(|s| s.status == "planned_revision")
        .map(|state| {
            let plan_key = source_version(&serde_json::to_string(&state).map_err(|_| UNAVAILABLE)?);
            Ok(Plan { plan_key, state })
        })
        .collect()
}

/// Resolve the exact original owner for older, unqualified rows. A guess between
/// two stories using the same chapter slug is never valid permission to import.
fn legacy_owner(root: &Path, project: &str, story: &str, document: &str) -> Result<(), String> {
    let mut matching = 0;
    for entry in fs::read_dir(root.join("stories")).map_err(|_| STALE)? {
        let entry = entry.map_err(|_| STALE)?;
        let kind = entry.file_type().map_err(|_| STALE)?;
        if kind.is_symlink() {
            return Err(STALE.into());
        }
        if !kind.is_dir() {
            continue;
        }
        let other = entry.file_name().into_string().map_err(|_| STALE)?;
        let path = crate::services::project_store::project_lifecycle::manuscript_metadata_path(
            root, &other, document,
        )?;
        if path.try_exists().map_err(|_| STALE)? {
            verify_story(root, project, &other)?;
            if other != story {
                return Err(STALE.into());
            }
            matching += 1;
        }
    }
    if matching != 1 {
        return Err(STALE.into());
    }
    Ok(())
}

/// Re-read the original under the same editorial write lock. A later audit can
/// invalidate the preview without ever touching the notebook's own version.
pub(super) fn import(
    root: &Path,
    project: &str,
    key: &str,
    story: String,
    title: String,
    body: String,
    pass_id: Option<String>,
) -> Result<Item, String> {
    let mut matches = read(root)?.into_iter().filter(|row| row.plan_key == key);
    let state = matches.next().ok_or(STALE)?.state;
    if matches.next().is_some() {
        return Err(STALE.into());
    }
    verify_story(root, project, &story)?;
    Chapter::load(root, &story, &state.document_id)?;
    if let Some(source) = state.source {
        if source.kind != "manuscript"
            || source.project_id != project
            || source.story_id.as_ref() != Some(&story)
            || source.document_id != state.document_id
        {
            return Err(STALE.into());
        }
    } else {
        if state.decision_key.is_some() {
            return Err(STALE.into());
        }
        legacy_owner(root, project, &story, &state.document_id)?;
    }
    let now = now_rfc3339();
    Ok(Item {
        id: Uuid::new_v4().to_string(),
        kind: "task".into(),
        story_id: story,
        document_id: Some(state.document_id),
        title,
        body,
        status: "open".into(),
        priority: "normal".into(),
        category: "Continuity".into(),
        pass_id,
        origin: "continuity".into(),
        origin_key: Some(state.issue_id),
        dependencies: state.dependencies,
        provenance: "Planned revision · needs fresh audit".into(),
        source_date: Some(state.updated_at),
        created_at: now.clone(),
        updated_at: now,
        ..Item::default()
    })
}
