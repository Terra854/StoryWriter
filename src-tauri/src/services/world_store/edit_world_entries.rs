// Implements worldbuilding persistence and projections for Edit world entries. World documents
// remain editable project files while derived views are rebuilt from them.
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::models::world_entry::WorldEntry;
use crate::models::world_fact::WorldFact;
use crate::models::world_store_edit_world_entries::{
    ApplyWorldEntryEditProposalRequest, ExtractedWorldFactInput, ReadWorldEntryRequest,
    RejectWorldEntryEditProposalRequest, UpdateWorldEntryRequest, WorldEntryDetailsResponse,
    WorldEntryEditProposal, WorldEntryEditProposalRequest, WorldEntryEditProposalResponse,
    WorldFactInput,
};
use crate::services::project_store::atomic_write::{
    check_version, disk_version, read_optional, SaveTransaction,
};
use crate::services::project_store::manifest_repository::read_manifest;
use crate::services::project_store::markdown_store::read_markdown;
use crate::services::project_store::path_safety::join_project_path;
use crate::services::project_store::project_lifecycle;
use crate::services::revisions::revision_history::{stage_revision, world_entry_target};

use super::create_world_categories::read_world_categories;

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
    if id.is_empty() || id.contains(['/', '\\', ':']) {
        return Err("Invalid world entry id.".into());
    }
    let metadata = fs::read_to_string(entry_path(root, id)).map_err(|e| e.to_string())?;
    let entry: WorldEntry = serde_json::from_str(&metadata).map_err(|e| e.to_string())?;
    if entry.id != id
        || join_project_path(root, &entry.notes_path)? != entry_path(root, id).with_extension("md")
    {
        return Err("World entry identity mismatch.".into());
    }
    let notes = read_entry_notes(root, &entry)?;
    let raw_facts = read_optional(&facts_path(root, id))?;
    let facts = parse_world_facts(raw_facts.as_deref().unwrap_or(""))?;
    let version = disk_version(&[Some(&metadata), Some(&notes), raw_facts.as_deref()]);
    Ok(EntrySnapshot { entry, metadata, notes, raw_facts, facts, version })
}

/// Implements the read world entry operation for Edit world entries.
pub fn read_world_entry(
    request: ReadWorldEntryRequest,
) -> Result<WorldEntryDetailsResponse, String> {
    let root = Path::new(&request.project_path);
    let current = snapshot(root, &request.entry_id)?;

    Ok(WorldEntryDetailsResponse {
        entry: current.entry,
        notes: current.notes,
        facts: current.facts,
        disk_version: current.version,
        workspace: project_lifecycle::read_workspace(root)?,
    })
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
    let root = Path::new(&request.project_path);
    read_manifest(root)?;
    let categories = read_world_categories(root)?;
    if !categories.iter().any(|category| category.id == request.category_id) {
        return Err("Choose an existing world category before saving the entry.".to_string());
    }

    let mut tx = SaveTransaction::begin(root)?;
    let current = snapshot(root, &request.entry_id)?;
    check_version(expected, &current.version)?;
    let existing = current.entry;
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
    let facts = normalize_fact_inputs(&updated.id, request.facts)?;

    let metadata = serde_json::to_string_pretty(&updated).map_err(|e| e.to_string())?;
    let raw_facts = serialize_facts(&facts)?;
    let version = disk_version(&[Some(&metadata), Some(&notes), Some(&raw_facts)]);
    tx.stage(
        &join_project_path(root, &updated.notes_path)?,
        Some(current.notes.clone()),
        notes.clone(),
    )?;
    tx.stage(&entry_path(root, &updated.id), Some(current.metadata), metadata)?;
    tx.stage(&facts_path(root, &updated.id), current.raw_facts, raw_facts)?;
    if current.notes != notes
        || existing.name != updated.name
        || current.facts != facts
        || current.version != version
    {
        stage_revision(
            &mut tx,
            root,
            world_entry_target(&updated.id, &existing.name),
            revision_source,
            revision_summary,
            &current.notes,
        )?;
    }
    tx.commit()?;
    Ok(WorldEntryDetailsResponse {
        disk_version: version,
        entry: updated,
        notes,
        facts,
        workspace: project_lifecycle::read_workspace(root)?,
    })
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
    restore_world_entry_notes_checked(
        root.as_ref(),
        entry_id,
        notes,
        None,
        "Restored world entry notes",
    )
    .map(|(details, _)| details)
}

/// Preserve the exact historical Markdown and publish its undo snapshot in the same journal.
pub(crate) fn restore_world_entry_notes_checked(
    root: &Path,
    entry_id: &str,
    notes: &str,
    expected: Option<&str>,
    summary: &str,
) -> Result<(WorldEntryDetailsResponse, Option<crate::models::revision::Revision>), String> {
    let mut tx = SaveTransaction::begin(root)?;
    let current = snapshot(root, entry_id)?;
    check_version(expected, &current.version)?;
    let revision = if current.notes != notes {
        tx.stage(
            &join_project_path(root, &current.entry.notes_path)?,
            Some(current.notes.clone()),
            notes.to_owned(),
        )?;
        let revision = stage_revision(
            &mut tx,
            root,
            world_entry_target(entry_id, &current.entry.name),
            "restored",
            summary,
            &current.notes,
        )?;
        tx.commit()?;
        Some(revision)
    } else {
        None
    };
    let result = read_world_entry(ReadWorldEntryRequest {
        project_path: root.to_string_lossy().to_string(),
        entry_id: entry_id.to_owned(),
    })?;
    Ok((result, revision))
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
    let contents = read_optional(&facts_path(root.as_ref(), entry_id))?;
    parse_world_facts(contents.as_deref().unwrap_or(""))
}

/// Parse the already fingerprinted JSONL without opening a second version of the file.
fn parse_world_facts(content: &str) -> Result<Vec<WorldFact>, String> {
    let mut facts = Vec::new();
    for (index, line) in content.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let fact: WorldFact = serde_json::from_str(trimmed)
            .map_err(|error| format!("Invalid world fact at line {}: {error}", index + 1))?;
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
        let mut tx = SaveTransaction::begin(root)?;
        let current = snapshot(root, &entry_id)?;
        let mut facts = current.facts;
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
                status: "accepted".to_string(),
                valid_from: None,
                valid_to: None,
                confidence: input.confidence.clamp(0.0, 1.0),
            };
            facts.push(fact.clone());
            applied.push((input.proposal_id.clone(), fact));
        }
        tx.stage(&facts_path(root, &entry_id), current.raw_facts, serialize_facts(&facts)?)?;
        stage_revision(
            &mut tx,
            root,
            world_entry_target(&entry_id, &current.entry.name),
            "ai_assisted",
            "Accepted AI extracted facts",
            &current.notes,
        )?;
        tx.commit()?;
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

/// Implements the read entry notes operation for Edit world entries.
fn read_entry_notes(root: &Path, entry: &WorldEntry) -> Result<String, String> {
    read_markdown(join_project_path(root, &entry.notes_path)?)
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
            confidence: fact.confidence.unwrap_or(1.0).clamp(0.0, 1.0),
        });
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
