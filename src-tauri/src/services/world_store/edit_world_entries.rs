// Implements worldbuilding persistence and projections for Edit world entries. World documents
// remain editable project files while derived views are rebuilt from them.
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use super::fact_context::FactGraph;
use super::fact_policy::{classify_project_facts, validate_fact};
use crate::models::revision::{Revision, WorldRevisionSnapshot};
use crate::models::world_entry::WorldEntry;
use crate::models::world_fact::WorldFact;
use crate::models::world_store_edit_world_entries::{
    ApplyWorldEntryEditProposalRequest, ExtractedWorldFactInput, ReadWorldEntryRequest,
    RejectWorldEntryEditProposalRequest, ReviewWorldFactRequest, UpdateWorldEntryRequest,
    WorldEntryDetailsResponse, WorldEntryEditProposal, WorldEntryEditProposalRequest,
    WorldEntryEditProposalResponse, WorldFactInput,
};
use crate::services::project_store::atomic_write::{check_version, disk_version, SaveTransaction};
use crate::services::project_store::manifest_repository::read_manifest;
use crate::services::project_store::path_safety::join_project_path;
use crate::services::project_store::project_lifecycle;
use crate::services::revisions::revision_history::{stage_world_revision, world_entry_target};

use super::create_world_categories::read_world_categories;

/// Guarded metadata-only changes, independent of facts and notes edits.
pub mod metadata;

/// Narrow reads and journaled notes or pin updates used by open editor tabs.
pub mod tab;

/// Single-record authority changes retain historical evidence even when its source moved.
mod withdrawal;

#[cfg(test)]
mod withdrawal_tests;

/// Read the exact notes, metadata and optional facts the editor is about to display.
struct EntrySnapshot {
    entry: WorldEntry,
    metadata: String,
    notes: String,
    raw_facts: Option<String>,
    facts: Vec<WorldFact>,
    version: String,
}

/// Parse only the bytes used for the save guard. A separate reread could authorize an unseen edit.
fn snapshot(root: &Path, id: &str) -> Result<EntrySnapshot, String> {
    if id.trim() != id || matches!(id, "" | "." | "..") || id.contains(['/', '\\', ':']) {
        return Err("Invalid world entry id.".into());
    }
    let metadata = crate::services::search::retrieval::read_source_text(
        root,
        &format!("world/entries/{id}.json"),
    )
    .map_err(|e| format!("Could not read the world entry metadata. {e}"))?;
    let entry: WorldEntry = serde_json::from_str(&metadata).map_err(|e| e.to_string())?;
    if entry.id != id
        || join_project_path(root, &entry.notes_path)? != entry_path(root, id).with_extension("md")
    {
        return Err("World entry identity mismatch.".into());
    }
    let notes = crate::services::search::retrieval::read_owned_text(
        root,
        &entry.notes_path,
        "world-entry",
        id,
    )?;
    let raw_facts = read_fact_file(root, id)?;
    let facts = parse_world_facts(raw_facts.as_deref().unwrap_or(""), id)?;
    let version = disk_version(&[Some(&metadata), Some(&notes), raw_facts.as_deref()]);
    Ok(EntrySnapshot { entry, metadata, notes, raw_facts, facts, version })
}

/// Implements the read world entry operation for Edit world entries.
pub fn read_world_entry(
    request: ReadWorldEntryRequest,
) -> Result<WorldEntryDetailsResponse, String> {
    read_world_entry_bound(request, None, None)
}

/// Project the entry and its supporting workspace under the same verified read lock.
pub(crate) fn read_world_entry_bound(
    request: ReadWorldEntryRequest,
    owner: Option<(&str, &Path)>,
    temporal: Option<&crate::models::story_memory::ScenePolicy>,
) -> Result<WorldEntryDetailsResponse, String> {
    use crate::services::project_store::atomic_write::{read_consistent, read_consistent_bound};
    let root = Path::new(&request.project_path);
    let read = || {
        let current = snapshot(root, &request.entry_id)?;
        if current.entry.project_id != read_manifest(root)?.id {
            return Err("World entry belongs to a different project.".into());
        }
        Ok(WorldEntryDetailsResponse {
            metadata_version: disk_version(&[Some(&current.metadata)]),
            facts_version: disk_version(&[current.raw_facts.as_deref()]),
            assessments: classify_project_facts(root, &current.facts, temporal),
            entry: current.entry,
            notes: current.notes,
            facts: current.facts,
            disk_version: current.version,
            workspace: project_lifecycle::read_workspace(root)?,
        })
    };

    match owner {
        Some((id, resolved)) => read_consistent_bound(root, id, resolved, read),
        None => read_consistent(root, read),
    }
}

/// Implements the update world entry operation for Edit world entries.
pub fn update_world_entry(
    request: UpdateWorldEntryRequest,
) -> Result<WorldEntryDetailsResponse, String> {
    update_world_entry_with_revision(request, "manual", "Saved world entry", None)
}

/// Implements the update world entry with revision operation for Edit world entries.
pub fn update_world_entry_with_revision(
    request: UpdateWorldEntryRequest,
    revision_source: &str,
    revision_summary: &str,
    expected: Option<&str>,
) -> Result<WorldEntryDetailsResponse, String> {
    update_world_entry_bound(request, revision_source, revision_summary, expected, None)
}

/// Desktop edits bind both the original project UUID and its resolved directory.
pub fn update_world_entry_bound(
    request: UpdateWorldEntryRequest,
    revision_source: &str,
    revision_summary: &str,
    expected: Option<&str>,
    owner: Option<(&str, &Path)>,
) -> Result<WorldEntryDetailsResponse, String> {
    let root = Path::new(&request.project_path);
    let tx = match owner {
        Some((id, resolved)) => SaveTransaction::begin_bound(root, id, resolved)?,
        None => SaveTransaction::begin(root)?,
    };
    let project = read_manifest(root)?;
    let categories = read_world_categories(root)?;
    if !categories.iter().any(|category| category.id == request.category_id) {
        return Err("Choose an existing world category before saving the entry.".to_string());
    }

    let current = snapshot(root, &request.entry_id)?;
    if current.entry.project_id != project.id {
        return Err("World entry belongs to a different project.".into());
    }
    check_version(expected, &current.version)?;
    let existing = current.entry.clone();
    let name = required_text(&request.name, "World entry name is required.")?;
    let status = fallback_text(&request.status, "draft").to_lowercase();
    let summary = request.summary.trim().to_string();
    let aliases = normalize_aliases(&request.aliases);
    let notes = request.notes;

    let updated = WorldEntry {
        id: existing.id.clone(),
        project_id: existing.project_id,
        category_id: request.category_id,
        name,
        aliases,
        status,
        summary,
        notes_path: existing.notes_path,
        pinned: existing.pinned,
    };
    // A prose save must not normalize away fields or reject a pre-existing irregular record.
    let unchanged = current.facts.len() == request.facts.len()
        && current.facts.iter().zip(&request.facts).all(|(a, b)| {
            b.id.as_deref() == Some(&a.id)
                && a.predicate == b.predicate
                && a.value == b.value
                && b.source.as_deref() == Some(&a.source)
                && b.status.as_deref() == Some(&a.status)
                && a.valid_from == b.valid_from
                && a.valid_to == b.valid_to
                && a.valid_from_order == b.valid_from_order
                && a.valid_to_order == b.valid_to_order
                && b.confidence == Some(a.confidence)
        });
    let raw_facts = if unchanged {
        current.raw_facts.clone().unwrap_or_default()
    } else {
        let mut facts = normalize_fact_inputs(&updated.id, request.facts)?;
        for fact in &mut facts {
            if let Some(old) = current.facts.iter().find(|old| old.id == fact.id) {
                fact.extra = old.extra.clone();
                if old.predicate == fact.predicate
                    && old.value == fact.value
                    && old.source == fact.source
                {
                    fact.provenance = old.provenance.clone();
                }
                if old.status == "proposed" && fact.status != "proposed" {
                    return Err("Review this proposal before changing its authority.".into());
                }
                // Generic forms and AI proposals do not own author-reviewed knowledge.
                // Never silently transplant these links onto a replacement assertion.
                if old.extra.contains_key("story_context") && old != fact {
                    return Err(
                        "Clear the reviewed story context before changing this fact.".into()
                    );
                }
            }
        }
        if current.facts.iter().any(|old| {
            old.extra.contains_key("story_context") && !facts.iter().any(|item| item.id == old.id)
        }) {
            return Err("Clear the reviewed story context before removing this fact.".into());
        }
        serialize_facts(&facts)?
    };
    let mut metadata: serde_json::Value =
        serde_json::from_str(&current.metadata).map_err(|e| e.to_string())?;
    let values = serde_json::to_value(&updated).map_err(|e| e.to_string())?;
    metadata
        .as_object_mut()
        .ok_or("Invalid world entry.")?
        .extend(values.as_object().ok_or("Invalid world entry.")?.clone());
    let metadata = serde_json::to_string_pretty(&metadata).map_err(|e| e.to_string())?;
    publish_entry(
        tx,
        root,
        current,
        metadata,
        notes,
        Some(raw_facts),
        revision_source,
        revision_summary,
    )
    .map(|(saved, _)| saved)
}

/// Reuse one publication path for prose saves, single-fact decisions and restoration.
fn publish_entry(
    mut tx: SaveTransaction<'_>,
    root: &Path,
    current: EntrySnapshot,
    metadata: String,
    notes: String,
    raw_facts: Option<String>,
    source: &str,
    summary: &str,
) -> Result<(WorldEntryDetailsResponse, Option<Revision>), String> {
    let entry: WorldEntry = serde_json::from_str(&metadata).map_err(|e| e.to_string())?;
    if entry.id != current.entry.id
        || entry.project_id != current.entry.project_id
        || entry.notes_path != current.entry.notes_path
    {
        return Err("World revision belongs to a different entry.".into());
    }
    let facts = parse_world_facts(raw_facts.as_deref().unwrap_or_default(), &entry.id)?;
    let version = disk_version(&[Some(&metadata), Some(&notes), raw_facts.as_deref()]);
    let metadata_version = disk_version(&[Some(&metadata)]);
    let facts_version = disk_version(&[raw_facts.as_deref()]);
    // These older full-form APIs promise a workspace. Finish fallible reads before publication
    // so a broken unrelated descriptor can never turn a committed write into an error.
    let mut workspace = project_lifecycle::read_workspace(root)?;
    if workspace.project_id != entry.project_id {
        return Err("World entry belongs to a different project.".into());
    }
    let row = workspace
        .world_entries
        .iter_mut()
        .find(|row| row.id == entry.id)
        .ok_or("Cannot locate the reviewed world entry.")?;
    *row = entry.clone();
    let revision = if version != current.version {
        tx.stage(
            &join_project_path(root, &entry.notes_path)?,
            Some(current.notes.clone()),
            notes.clone(),
        )?;
        tx.stage(&entry_path(root, &entry.id), Some(current.metadata.clone()), metadata)?;
        let path = facts_path(root, &entry.id);
        match (current.raw_facts.clone(), raw_facts) {
            (prior, Some(after)) => tx.stage(&path, prior, after)?,
            (Some(prior), None) => tx.remove_facts(&path, prior)?,
            (None, None) => tx.expect_absent_facts(&path)?,
        }
        let target = world_entry_target(&entry.id, &current.entry.name);
        let revision = if crate::services::revisions::revision_history::milestone_due(
            root, &target, source,
        )? {
            Some(stage_world_revision(
                &mut tx,
                root,
                target,
                source,
                summary,
                &current.notes,
                WorldRevisionSnapshot { metadata: current.metadata, raw_facts: current.raw_facts },
            )?)
        } else {
            None
        };
        tx.commit()?;
        revision
    } else {
        None
    };
    Ok((
        WorldEntryDetailsResponse {
            metadata_version,
            facts_version,
            disk_version: version,
            entry,
            notes,
            assessments: classify_project_facts(root, &facts, None),
            facts,
            workspace,
        },
        revision,
    ))
}

/// Verify the author's selected source on disk before creating or approving a durable assertion.
fn verify_provenance(
    project_path: &str,
    provenance: Option<&crate::models::story_memory::EvidenceAnchor>,
    drafts: &[crate::models::search_result::SearchLoadedDocument],
) -> Result<(), String> {
    let Some(anchor) = provenance else { return Ok(()) };
    // A durable citation needs the saved bytes and any open draft to agree, including blank drafts.
    let mut versions = vec![vec![]];
    if !drafts.is_empty() {
        versions.push(drafts.to_vec())
    }
    for loaded_documents in versions {
        let checked = crate::services::search::memory::validate_story_evidence(
            crate::models::search_result::ValidateStoryEvidenceRequest {
                project_path: project_path.into(),
                anchors: vec![anchor.clone()],
                dependencies: vec![],
                loaded_documents,
                allowed_sources: Some(vec![anchor.source.clone()]),
            },
        )?;
        if checked.results.first().is_none_or(|r| r.status != "current") {
            return Err("Source changed or is not saved. Verify the quotation before proposing or accepting this fact.".into());
        }
    }
    Ok(())
}

/// Update only the selected annotation. The write lock also covers the linked versions
/// shown in the cause picker, including when a current dependency has been replaced.
fn annotate_fact(
    root: &Path,
    request: &ReviewWorldFactRequest,
    facts: &mut [WorldFact],
) -> Result<(), String> {
    let id = request.fact_id.as_deref().ok_or("Select an approved fact.")?;
    let mut matches = facts.iter_mut().filter(|f| f.id == id);
    let fact = matches.next().ok_or("Fact no longer exists.")?;
    if matches.next().is_some()
        || fact.entry_id != request.entry_id
        || !matches!(fact.status.as_str(), "accepted" | "canon")
    {
        return Err("Select a unique author-approved fact.".into());
    }
    let context = request.story_context.as_ref().ok_or("Review the fact context first.")?;
    // A newer, unknown schema cannot be silently overwritten by an older client.
    if let Some(previous) = fact.extra.get("story_context") {
        serde_json::from_value::<crate::models::world_fact::StoryContext>(previous.clone())
            .map_err(|_| "Unrecognized story context. Check the saved record before editing.")?;
    }
    if context == &Default::default() {
        fact.extra.remove("story_context");
        return Ok(());
    }
    fact.extra
        .insert("story_context".into(), serde_json::to_value(context).map_err(|e| e.to_string())?);
    validate_fact(fact)?;
    // Check bounded links and ownership before opening the complete cause snapshots.
    FactGraph::new(root).verify(fact)?;
    let mut visited = HashSet::new();
    for cause in &context.caused_by {
        if cause.entry_id == fact.entry_id || !visited.insert(&cause.entry_id) {
            continue;
        }
        let version = request
            .cause_versions
            .get(&cause.entry_id)
            .ok_or("Review the external cause before saving this context.")?;
        check_version(Some(version), &snapshot(root, &cause.entry_id)?.version)?;
    }
    Ok(())
}

/// Persist a provisional claim or one decision. Decisions never trust a replacement supplied by the UI.
pub fn review_world_fact(
    request: ReviewWorldFactRequest,
) -> Result<WorldEntryDetailsResponse, String> {
    review_world_fact_with_drafts(request, &[])
}

/// The desktop also submits open overlays so a changed source cannot authorize an earlier claim.
pub fn review_world_fact_with_drafts(
    request: ReviewWorldFactRequest,
    drafts: &[crate::models::search_result::SearchLoadedDocument],
) -> Result<WorldEntryDetailsResponse, String> {
    review_world_fact_bound(request, drafts, None)
}

/// Desktop callers supply the original workspace identity, even if a copy has identical files.
pub(crate) fn review_world_fact_bound(
    request: ReviewWorldFactRequest,
    drafts: &[crate::models::search_result::SearchLoadedDocument],
    owner: Option<(&str, &Path)>,
) -> Result<WorldEntryDetailsResponse, String> {
    let root = Path::new(&request.project_path);
    let tx = match owner {
        Some((id, resolved)) => SaveTransaction::begin_review(root, id, resolved)?,
        None => SaveTransaction::begin(root)?,
    };
    let current = snapshot(root, &request.entry_id)?;
    check_version(Some(&request.expected_disk_version), &current.version)?;
    if current.entry.project_id != read_manifest(root)?.id {
        return Err("World entry belongs to a different project.".into());
    }
    let mut facts = current.facts.clone();
    if request.action != "context"
        && (request.story_context.is_some() || !request.cause_versions.is_empty())
    {
        return Err("Review story context separately after accepting the fact.".into());
    }
    let summary = match request.action.as_str() {
        "withdraw" => {
            withdrawal::apply(&request, &mut facts)?;
            "Withdrew an approved world fact"
        }
        "context" => {
            annotate_fact(root, &request, &mut facts)?;
            "Reviewed fact knowledge, relationships and causes"
        }
        "timing" => {
            let id = request.fact_id.as_deref().ok_or("Select an approved fact.")?;
            let mut matches = facts.iter_mut().filter(|f| f.id == id);
            let fact = matches.next().ok_or("Fact no longer exists.")?;
            if matches.next().is_some()
                || fact.entry_id != request.entry_id
                || !matches!(fact.status.as_str(), "accepted" | "canon")
            {
                return Err("Select a unique author-approved fact.".into());
            }
            // This action cannot alter a claim, citation, authority or knowledge annotation.
            fact.valid_from = request.valid_from;
            fact.valid_to = request.valid_to;
            fact.valid_from_order = request.valid_from_order;
            fact.valid_to_order = request.valid_to_order;
            validate_fact(fact)?;
            FactGraph::new(root).verify(fact)?;
            "Reviewed fact timing"
        }
        "propose" => {
            verify_provenance(&request.project_path, request.provenance.as_ref(), drafts)?;
            let proposal = WorldFact {
                id: format!("fact_{}", uuid::Uuid::new_v4().simple()),
                entry_id: request.entry_id,
                predicate: required_text(
                    request.predicate.as_deref().unwrap_or(""),
                    "A fact predicate is required.",
                )?,
                value: required_text(
                    request.value.as_deref().unwrap_or(""),
                    "A fact value is required.",
                )?,
                source: required_text(
                    request.source.as_deref().unwrap_or(""),
                    "Name the source of this claim.",
                )?,
                provenance: request.provenance,
                status: "proposed".into(),
                valid_from: request.valid_from,
                valid_to: request.valid_to,
                valid_from_order: request.valid_from_order,
                valid_to_order: request.valid_to_order,
                confidence: 1.0,
                extra: Default::default(),
            };
            validate_fact(&proposal)?;
            facts.push(proposal);
            "Proposed world fact"
        }
        "accept" | "reject" => {
            let id = request.fact_id.as_deref().ok_or("Select a proposal to review.")?;
            let mut matches = facts.iter_mut().filter(|f| f.id == id);
            let fact = matches.next().ok_or("Fact no longer exists.")?;
            if matches.next().is_some()
                || fact.status != "proposed"
                || fact.entry_id != request.entry_id
            {
                return Err("A unique, current proposal is required.".into());
            }
            validate_fact(fact)?;
            if request.action == "accept" {
                if fact.extra.contains_key("story_context") {
                    return Err("Recreate this proposal without preassigned story context.".into());
                }
                required_text(&fact.source, "Name the source of this claim before accepting it.")?;
                verify_provenance(&request.project_path, fact.provenance.as_ref(), drafts)?;
                fact.status = "accepted".into();
                "Accepted world fact"
            } else {
                fact.status = "rejected".into();
                "Rejected world fact"
            }
        }
        _ => return Err("Unknown fact review action.".into()),
    };
    let metadata = current.metadata.clone();
    let notes = current.notes.clone();
    let reviewed = reviewed_lines(&current, &facts)?;
    publish_entry(tx, root, current, metadata, notes, Some(reviewed), "manual", summary)
        .map(|(saved, _)| saved)
}

/// Implements the propose world entry edit operation for Edit world entries.
pub fn propose_world_entry_edit(
    request: WorldEntryEditProposalRequest,
) -> Result<WorldEntryEditProposalResponse, String> {
    let root = Path::new(&request.project_path);
    let current = snapshot(root, &request.entry_id)?;
    let entry = current.entry;
    let instruction = required_text(
        &request.instruction,
        "Describe the change before asking AI to propose entry edits.",
    )?;
    let current_notes =
        request.draft.as_ref().map(|draft| draft.notes.clone()).unwrap_or(current.notes);
    let current_summary = request
        .draft
        .as_ref()
        .map(|draft| draft.summary.clone())
        .unwrap_or_else(|| entry.summary.clone());
    let proposed_notes = append_proposed_notes(&current_notes, &instruction);
    let proposed_summary =
        if current_summary.trim().is_empty() { Some(compact_summary(&instruction)) } else { None };

    Ok(WorldEntryEditProposalResponse {
        proposal: WorldEntryEditProposal {
            id: format!("proposal_{}_{}", entry.id, proposal_seed(&instruction)),
            expected_disk_version: Some(current.version),
            entry_id: entry.id,
            instruction,
            summary: proposed_summary,
            notes: Some(proposed_notes),
            facts: Vec::new(),
            status: "proposed".to_string(),
        },
    })
}

/// Implements the accept world entry edit proposal operation for Edit world entries.
pub fn accept_world_entry_edit_proposal(
    request: ApplyWorldEntryEditProposalRequest,
) -> Result<WorldEntryDetailsResponse, String> {
    let root = Path::new(&request.project_path);
    if request.proposal.status != "proposed" || request.proposal.id.is_empty() {
        return Err("Review a current world proposal before accepting it.".into());
    }
    let expected = request
        .proposal
        .expected_disk_version
        .as_deref()
        .ok_or("save_conflict: Recreate and review this legacy proposal.")?;
    let source = snapshot(root, &request.proposal.entry_id)?;
    check_version(Some(expected), &source.version)?;
    let current = source.entry;
    let current_notes = source.notes;
    let current_facts = source.facts;
    let proposal_facts = if request.proposal.facts.is_empty() {
        current_facts
            .into_iter()
            .map(|fact| WorldFactInput {
                id: Some(fact.id),
                predicate: fact.predicate,
                value: fact.value,
                source: Some(fact.source),
                status: Some(fact.status),
                valid_from: fact.valid_from,
                valid_to: fact.valid_to,
                valid_from_order: fact.valid_from_order,
                valid_to_order: fact.valid_to_order,
                confidence: Some(fact.confidence),
            })
            .collect()
    } else {
        request.proposal.facts.clone()
    };

    update_world_entry_with_revision(
        UpdateWorldEntryRequest {
            project_path: request.project_path,
            entry_id: current.id,
            category_id: current.category_id,
            name: current.name,
            aliases: current.aliases,
            status: current.status,
            summary: request.proposal.summary.unwrap_or(current.summary),
            notes: request.proposal.notes.unwrap_or(current_notes),
            facts: proposal_facts,
        },
        "ai_assisted",
        "Accepted world entry edit proposal",
        Some(expected),
    )
}

/// Implements the restore world entry notes operation for Edit world entries.
pub fn restore_world_entry_notes(
    root: impl AsRef<Path>,
    entry_id: &str,
    notes: &str,
) -> Result<WorldEntryDetailsResponse, String> {
    restore_world_entry_checked(
        root.as_ref(),
        entry_id,
        notes,
        None,
        None,
        "Restored world entry notes",
    )
    .map(|(details, _)| details)
}

/// Preserve the exact historical Markdown and publish its undo snapshot in the same journal.
pub(crate) fn restore_world_entry_checked(
    root: &Path,
    entry_id: &str,
    notes: &str,
    companion: Option<WorldRevisionSnapshot>,
    expected: Option<&str>,
    summary: &str,
) -> Result<(WorldEntryDetailsResponse, Option<Revision>), String> {
    let tx = SaveTransaction::begin(root)?;
    restore_world_locked(tx, root, entry_id, notes, companion, expected, None, summary)
}

/// The desktop caller has already verified the historical snapshot under this same lock.
pub(crate) fn restore_world_locked(
    tx: SaveTransaction<'_>,
    root: &Path,
    entry_id: &str,
    notes: &str,
    companion: Option<WorldRevisionSnapshot>,
    expected: Option<&str>,
    expected_notes: Option<&str>,
    summary: &str,
) -> Result<(WorldEntryDetailsResponse, Option<Revision>), String> {
    let current = snapshot(root, entry_id)?;
    check_version(expected, &current.version)?;
    if expected_notes.is_some_and(|text| text != current.notes) {
        return Err("Current notes changed. Review the entry again.".into());
    }
    // Only historical notes-only revisions inherit today's metadata and facts.
    let data = companion.unwrap_or_else(|| WorldRevisionSnapshot {
        metadata: current.metadata.clone(),
        raw_facts: current.raw_facts.clone(),
    });
    publish_entry(
        tx,
        root,
        current,
        data.metadata,
        notes.to_owned(),
        data.raw_facts,
        "restored",
        summary,
    )
}

/// Implements the reject world entry edit proposal operation for Edit world entries.
pub fn reject_world_entry_edit_proposal(
    request: RejectWorldEntryEditProposalRequest,
) -> Result<WorldEntryEditProposalResponse, String> {
    let mut proposal = request.proposal;
    proposal.status = "rejected".to_string();
    Ok(WorldEntryEditProposalResponse { proposal })
}

/// Implements the read world facts operation for Edit world entries.
pub fn read_world_facts(root: impl AsRef<Path>, entry_id: &str) -> Result<Vec<WorldFact>, String> {
    if entry_id.trim().is_empty() || entry_id.contains(['/', '\\', ':']) {
        return Err("Invalid world entry id.".into());
    }
    let contents = read_fact_file(root.as_ref(), entry_id)?;
    parse_world_facts(contents.as_deref().unwrap_or(""), entry_id)
}

/// A missing optional file is allowed. Existing facts must stay at their canonical project location.
fn read_fact_file(root: &Path, id: &str) -> Result<Option<String>, String> {
    let path = facts_path(root, id);
    if path.is_symlink() {
        return Err("Invalid linked facts file.".into());
    }
    if !path.try_exists().map_err(|_| "Cannot read facts file.")? {
        return Ok(None);
    }
    crate::services::search::retrieval::read_source_text(
        root,
        &format!("world/entries/{id}.facts.jsonl"),
    )
    .map(Some)
}

/// Parse the already fingerprinted JSONL without opening a second version of the file.
fn parse_world_facts(content: &str, owner: &str) -> Result<Vec<WorldFact>, String> {
    let mut facts = Vec::new();
    for (index, line) in content.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut fact: WorldFact = serde_json::from_str(trimmed)
            .map_err(|error| format!("Invalid world fact at line {}: {error}", index + 1))?;
        if fact.entry_id != owner {
            fact.status = "invalid".into()
        }
        facts.push(fact);
    }
    Ok(facts)
}

/// Implements the append extracted world facts operation for Edit world entries.
pub fn append_extracted_world_facts(
    root: impl AsRef<Path>,
    inputs: &[ExtractedWorldFactInput],
) -> Result<Vec<(String, WorldFact)>, String> {
    let root = root.as_ref();
    read_manifest(root)?;
    let mut inputs_by_entry: HashMap<String, Vec<&ExtractedWorldFactInput>> = HashMap::new();
    for input in inputs {
        inputs_by_entry.entry(input.entry_id.clone()).or_default().push(input);
    }

    let mut applied = Vec::new();
    for (entry_id, entry_inputs) in inputs_by_entry {
        let tx = SaveTransaction::begin(root)?;
        let current = snapshot(root, &entry_id)?;
        let mut facts = current.facts.clone();
        let mut next_index = facts.len() + 1;
        for input in entry_inputs {
            let id = unique_fact_id(&entry_id, &facts, next_index);
            next_index += 1;
            let fact = WorldFact {
                id,
                entry_id: entry_id.clone(),
                predicate: required_text(&input.predicate, "Fact predicate is required.")?,
                value: required_text(&input.value, "Fact value is required.")?,
                source: fallback_text(&input.source, "AI worldbuilding inference"),
                provenance: None,
                extra: Default::default(),
                status: "proposed".to_string(),
                valid_from: None,
                valid_to: None,
                valid_from_order: None,
                valid_to_order: None,
                confidence: input.confidence.clamp(0.0, 1.0),
            };
            facts.push(fact.clone());
            applied.push((input.proposal_id.clone(), fact));
        }
        let metadata = current.metadata.clone();
        let notes = current.notes.clone();
        let reviewed = reviewed_lines(&current, &facts)?;
        publish_entry(
            tx,
            root,
            current,
            metadata,
            notes,
            Some(reviewed),
            "ai_assisted",
            "Proposed extracted facts",
        )?;
    }

    Ok(applied)
}

/// Implements the unique fact id operation for Edit world entries.
fn unique_fact_id(entry_id: &str, existing: &[WorldFact], mut index: usize) -> String {
    loop {
        let candidate = format!("fact_{}_extracted_{}", entry_id, index);
        if !existing.iter().any(|fact| fact.id == candidate) {
            return candidate;
        }
        index += 1;
    }
}

/// Fact review and extraction only change existing rows in place or append proposals.
/// Copy unrelated lines verbatim. In particular, a foreign row is classified as invalid
/// in memory and must never have that synthetic classification written over its authority.
fn reviewed_lines(current: &EntrySnapshot, facts: &[WorldFact]) -> Result<String, String> {
    let mut result = String::new();
    let mut index = 0;
    let invalid = "Fact order changed during review.";
    for line in current.raw_facts.as_deref().unwrap_or("").split_inclusive('\n') {
        if line.trim().is_empty() {
            result.push_str(line);
            continue;
        }
        let old = current.facts.get(index).ok_or(invalid)?;
        let next = facts.get(index).ok_or(invalid)?;
        if next == old {
            result.push_str(line);
        } else {
            if old.id != next.id
                || old.entry_id != current.entry.id
                || next.entry_id != old.entry_id
            {
                return Err(invalid.into());
            }
            result.push_str(&serde_json::to_string(next).map_err(|error| error.to_string())?);
            if line.ends_with("\r\n") {
                result.push_str("\r\n");
            } else if line.ends_with('\n') {
                result.push('\n');
            }
        }
        index += 1;
    }
    if index != current.facts.len() {
        return Err(invalid.into());
    }
    if facts.len() > index {
        if !result.is_empty() && !result.ends_with('\n') {
            result.push('\n');
        }
        result.push_str(&serialize_facts(&facts[index..])?);
    }
    Ok(result)
}

/// Preserve line boundaries when staging facts alongside the document body.
fn serialize_facts(facts: &[WorldFact]) -> Result<String, String> {
    let mut content = String::new();
    for fact in facts {
        let line = serde_json::to_string(fact).map_err(|error| error.to_string())?;
        content.push_str(&line);
        content.push('\n');
    }
    Ok(content)
}

/// Implements the entry path operation for Edit world entries.
fn entry_path(root: &Path, entry_id: &str) -> PathBuf {
    root.join("world").join("entries").join(format!("{entry_id}.json"))
}

/// Implements the facts path operation for Edit world entries.
fn facts_path(root: &Path, entry_id: &str) -> PathBuf {
    root.join("world").join("entries").join(format!("{entry_id}.facts.jsonl"))
}

/// Implements the normalize fact inputs operation for Edit world entries.
fn normalize_fact_inputs(
    entry_id: &str,
    facts: Vec<WorldFactInput>,
) -> Result<Vec<WorldFact>, String> {
    let mut normalized = Vec::new();
    for (index, fact) in facts.into_iter().enumerate() {
        let predicate = required_text(&fact.predicate, "Fact predicate is required.")?;
        let value = required_text(&fact.value, "Fact value is required.")?;
        if let (Some(valid_from), Some(valid_to)) = (fact.valid_from, fact.valid_to) {
            if valid_from > valid_to {
                return Err(
                    "Fact valid-from year must be before or equal to valid-to year.".to_string()
                );
            }
        }
        normalized.push(WorldFact {
            provenance: None,
            extra: Default::default(),
            id: fact
                .id
                .filter(|id| !id.trim().is_empty())
                .unwrap_or_else(|| format!("fact_{}_{}", entry_id, index + 1)),
            entry_id: entry_id.to_string(),
            predicate,
            value,
            source: fallback_option_text(fact.source, "inferred"),
            status: fallback_option_text(fact.status, "accepted").to_lowercase(),
            valid_from: fact.valid_from,
            valid_to: fact.valid_to,
            valid_from_order: fact.valid_from_order,
            valid_to_order: fact.valid_to_order,
            confidence: fact.confidence.unwrap_or(1.0).clamp(0.0, 1.0),
        });
    }
    let mut identities = HashSet::new();
    for fact in &normalized {
        validate_fact(fact)?;
        if !identities.insert(&fact.id) {
            return Err("Duplicate fact identity.".into());
        }
    }
    Ok(normalized)
}

/// Implements the normalize aliases operation for Edit world entries.
fn normalize_aliases(aliases: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    aliases
        .iter()
        .filter_map(|alias| {
            let trimmed = alias.trim();
            if trimmed.is_empty() || !seen.insert(trimmed.to_lowercase()) {
                None
            } else {
                Some(trimmed.to_string())
            }
        })
        .collect()
}

/// Implements the append proposed notes operation for Edit world entries.
fn append_proposed_notes(current_notes: &str, instruction: &str) -> String {
    let trimmed_notes = current_notes.trim_end();
    let mut next = String::new();
    if !trimmed_notes.is_empty() {
        next.push_str(trimmed_notes);
        next.push_str("\n\n");
    }
    next.push_str("## Proposed edit\n");
    next.push_str(instruction.trim());
    next
}

/// Implements the compact summary operation for Edit world entries.
fn compact_summary(value: &str) -> String {
    let compact = value.split_whitespace().collect::<Vec<_>>().join(" ");
    if compact.chars().count() <= 140 {
        compact
    } else {
        compact.chars().take(137).collect::<String>() + "..."
    }
}

/// Implements the proposal seed operation for Edit world entries.
fn proposal_seed(value: &str) -> String {
    value
        .bytes()
        .fold(0u32, |hash, byte| hash.wrapping_mul(31).wrapping_add(byte as u32))
        .to_string()
}

/// Implements the fallback text operation for Edit world entries.
fn fallback_text(value: &str, fallback: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        fallback.to_string()
    } else {
        trimmed.to_string()
    }
}

/// Implements the fallback option text operation for Edit world entries.
fn fallback_option_text(value: Option<String>, fallback: &str) -> String {
    value.map(|value| fallback_text(&value, fallback)).unwrap_or_else(|| fallback.to_string())
}

/// Implements the required text operation for Edit world entries.
fn required_text(value: &str, message: &str) -> Result<String, String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        Err(message.to_string())
    } else {
        Ok(trimmed.to_string())
    }
}
