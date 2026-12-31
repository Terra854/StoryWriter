//! Read or change a single reviewed entry without projecting the rest of the workspace.
use super::{
    check_version, disk_version, entry_path, facts_path, join_project_path, read_manifest,
    snapshot, stage_world_revision, world_entry_target, EntrySnapshot, SaveTransaction,
    WorldRevisionSnapshot,
};
use crate::models::{
    document_store_edit_manuscript_text::SaveGuard,
    search_result::SearchLoadedDocument,
    world_store_edit_world_entries::{
        ReadWorldEntryRequest, SaveWorldNotesRequest, WorldTabSnapshot,
    },
};
use crate::services::project_store::atomic_write::{read_consistent, verify_project};
use std::path::Path;

#[cfg(test)]
#[path = "tab_tests.rs"]
mod tests;

/// Both identities come from the opened project. Never substitute the identity found on disk.
pub fn owner(guard: &SaveGuard) -> Result<(&str, &Path), String> {
    let id = guard
        .expected_project_id
        .as_deref()
        .filter(|id| !id.is_empty())
        .ok_or("Reopen the project before editing this entry.")?;
    let path = guard
        .expected_root
        .as_deref()
        .filter(|root| !root.is_empty())
        .ok_or("Reopen the project to verify its location.")?;
    Ok((id, Path::new(path)))
}

/// Return only information the tab needs, including separate fingerprints for comparison.
fn response(current: EntrySnapshot) -> WorldTabSnapshot {
    WorldTabSnapshot {
        entry: current.entry,
        notes: current.notes,
        disk_version: current.version,
        metadata_version: disk_version(&[Some(&current.metadata)]),
        facts_version: disk_version(&[current.raw_facts.as_deref()]),
        fact_count: current.facts.len(),
        citation_count: current.facts.iter().filter(|fact| fact.provenance.is_some()).count(),
    }
}

/// Check all quoted evidence in one pass against saved sources and again against open text.
/// A merged draft must not make an accepted quotation appear current when it has moved.
fn verify_citations(
    root: &str,
    current: &EntrySnapshot,
    drafts: &[SearchLoadedDocument],
) -> Result<(), String> {
    use crate::models::search_result::ValidateStoryEvidenceRequest;
    use crate::services::search::memory::validate_story_evidence;
    let anchors: Vec<_> = current
        .facts
        .iter()
        .filter(|fact| !matches!(fact.status.as_str(), "rejected" | "superseded" | "deprecated"))
        .filter_map(|fact| fact.provenance.clone())
        .collect();
    if anchors.is_empty() {
        return Ok(());
    }
    for overlays in [None, Some(drafts)] {
        if overlays.is_some() && drafts.is_empty() {
            continue;
        }
        let checked = validate_story_evidence(ValidateStoryEvidenceRequest {
            project_path: root.into(),
            anchors: anchors.clone(),
            dependencies: vec![],
            allowed_sources: Some(anchors.iter().map(|a| a.source.clone()).collect()),
            loaded_documents: overlays.unwrap_or_default().to_vec(),
        })?;
        if checked.results.len() != anchors.len()
            || checked.results.iter().any(|r| r.status != "current")
        {
            return Err("A fact quotation changed. Check its source before combining notes.".into());
        }
    }
    Ok(())
}

/// Save All review already holds the project lock and must never replay another transaction.
pub(crate) fn review_locked(
    root: &Path,
    project_id: &str,
    entry_id: &str,
) -> Result<WorldTabSnapshot, String> {
    let current = snapshot(root, entry_id)?;
    if current.entry.project_id != project_id {
        return Err("This world entry belongs to another project.".into());
    }
    Ok(response(current))
}

/// A normal tab read touches just the owner. Only explicit merge review resolves citations.
pub fn read_world_tab(
    request: ReadWorldEntryRequest,
    guard: &SaveGuard,
    review: Option<&[SearchLoadedDocument]>,
) -> Result<WorldTabSnapshot, String> {
    let root = Path::new(&request.project_path);
    let (id, resolved) = owner(guard)?;
    verify_project(root, id, resolved)?;
    read_consistent(root, || {
        verify_project(root, id, resolved)?;
        let current = snapshot(root, &request.entry_id)?;
        if current.entry.project_id != id {
            return Err("This world entry belongs to another project.".into());
        }
        check_version(guard.expected_disk_version.as_deref(), &current.version)?;
        if let Some(overlays) = review {
            verify_citations(&request.project_path, &current, overlays)?;
            // Other editors need not respect the application lock. A slow source check
            // must not authorize changes to the fact records it was asked to verify.
            verify_project(root, id, resolved)?;
            let latest = snapshot(root, &request.entry_id)?;
            check_version(Some(&current.version), &latest.version)?;
        }
        Ok(response(current))
    })
}

/// The editor owns the title and prose. A pin owns exactly one boolean in the metadata.
enum Edit<'a> {
    Notes { name: &'a str, notes: &'a str },
    Pin(bool),
}

/// Preserve unrecognized properties and untouched sidecar bytes. Do not synthesize an absent
/// fact file. Stage unchanged files as guards against external edits before journal publication.
fn edit(
    root: &Path,
    entry_id: &str,
    guard: &SaveGuard,
    edit: Edit<'_>,
) -> Result<WorldTabSnapshot, String> {
    let (id, resolved) = owner(guard)?;
    let expected = guard
        .expected_disk_version
        .as_deref()
        .filter(|v| !v.trim().is_empty())
        .ok_or("Reload the entry before saving.")?;
    let mut tx = SaveTransaction::begin_bound(root, id, resolved)?;
    let mut current = snapshot(root, entry_id)?;
    if current.entry.project_id != id || read_manifest(root)?.id != id {
        return Err("This world entry belongs to another project.".into());
    }
    let metadata_path = entry_path(root, entry_id);
    let notes_path = join_project_path(root, &current.entry.notes_path)?;
    let facts = facts_path(root, entry_id);
    let mut entry = current.entry.clone();
    let (notes, patch, source, summary) = match edit {
        Edit::Notes { name, notes } => {
            if name.trim().is_empty() {
                return Err("World entry name is required.".into());
            }
            let patch = if name == entry.name {
                None
            } else {
                entry.name = name.trim().into();
                Some(("name", serde_json::Value::String(entry.name.clone())))
            };
            (
                notes,
                patch,
                guard.revision_source.as_deref().unwrap_or("manual"),
                guard.revision_summary.as_deref().unwrap_or("Saved world entry"),
            )
        }
        Edit::Pin(pinned) => {
            let patch =
                (entry.pinned != pinned).then_some(("pinned", serde_json::Value::Bool(pinned)));
            entry.pinned = pinned;
            (current.notes.as_str(), patch, "manual", "Changed context pin")
        }
    };
    if current.version != expected {
        let replayed = patch.is_none()
            && notes == current.notes
            && tx.replayed_version(
                &[&metadata_path, &notes_path, &facts],
                expected,
                &current.version,
            );
        if !replayed {
            check_version(Some(expected), &current.version)?;
        }
    }
    if patch.is_none() && notes == current.notes {
        return Ok(response(current));
    }
    let metadata = if let Some((key, value)) = patch {
        let mut json: serde_json::Value =
            serde_json::from_str(&current.metadata).map_err(|e| e.to_string())?;
        json.as_object_mut().ok_or("Invalid entry metadata.")?.insert(key.into(), value);
        serde_json::to_string_pretty(&json).map_err(|e| e.to_string())?
    } else {
        current.metadata.clone()
    };
    let notes = notes.to_owned();
    let next_version = disk_version(&[Some(&metadata), Some(&notes), current.raw_facts.as_deref()]);
    tx.stage(&metadata_path, Some(current.metadata.clone()), metadata.clone())?;
    tx.stage(&notes_path, Some(current.notes.clone()), notes.clone())?;
    if let Some(raw) = &current.raw_facts {
        tx.stage(&facts, Some(raw.clone()), raw.clone())?;
    }
    let target = world_entry_target(entry_id, &current.entry.name);
    if crate::services::revisions::revision_history::milestone_due(root, &target, source)? {
        stage_world_revision(
            &mut tx,
            root,
            target,
            source,
            summary,
            &current.notes,
            WorldRevisionSnapshot {
                metadata: current.metadata,
                raw_facts: current.raw_facts.clone(),
            },
        )?;
    }
    if current.raw_facts.is_none() && facts.try_exists().map_err(|e| e.to_string())? {
        return Err("save_conflict: Facts changed during the save. Compare again.".into());
    }
    verify_project(root, id, resolved)?;
    tx.commit()?;
    // No fallible refresh follows commit. The UI can patch just this acknowledged entry.
    current.entry = entry;
    current.metadata = metadata;
    current.notes = notes;
    current.version = next_version;
    Ok(response(current))
}

/// Write a reviewed title and prose without taking ownership of the author's metadata.
pub fn save_world_notes(
    request: SaveWorldNotesRequest,
    guard: &SaveGuard,
) -> Result<WorldTabSnapshot, String> {
    edit(
        Path::new(&request.project_path),
        &request.entry_id,
        guard,
        Edit::Notes { name: &request.name, notes: &request.notes },
    )
}

/// Change the pin under the same owner, version and transaction rules as a prose save.
pub fn pin(
    root: &Path,
    entry_id: &str,
    pinned: bool,
    guard: &SaveGuard,
) -> Result<WorldTabSnapshot, String> {
    edit(root, entry_id, guard, Edit::Pin(pinned))
}
