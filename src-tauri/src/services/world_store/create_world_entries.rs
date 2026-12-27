// Implements worldbuilding persistence and projections for Create world entries. World
// documents remain editable project files while derived views are rebuilt from them.
use std::fs;
use std::path::Path;

use crate::models::world_entry::WorldEntry;
use crate::models::world_store_create_world_entries::{
    CreateWorldEntryRequest, WorldEntryResponse,
};
use crate::services::document_store::{
    retired::is_retired,
    structural::{ensure_folder, occupied, pretty},
};
use crate::services::project_store::json_store::read_json;
use crate::services::project_store::manifest_repository::read_manifest;
use crate::services::project_store::project_lifecycle;

use super::create_world_categories::{read_world_categories, slugify, unique_id};

/// Implements the create world entry operation for Create world entries.
pub fn create_world_entry(request: CreateWorldEntryRequest) -> Result<WorldEntryResponse, String> {
    create_world_entry_with_content(request, "")
}

/// Publish imported notes with their metadata under the same claimed identity.
pub(crate) fn create_world_entry_with_content(
    request: CreateWorldEntryRequest,
    notes: &str,
) -> Result<WorldEntryResponse, String> {
    let mut request = request;
    let root = Path::new(&request.project_path);
    let mut tx = crate::services::project_store::atomic_write::SaveTransaction::begin(root)?;
    let manifest = read_manifest(root)?;
    let categories = read_world_categories(root)?;
    if !categories.iter().any(|category| category.id == request.category_id) {
        return Err("Choose an existing world category before creating an entry.".to_string());
    }

    let reserved = read_world_entries(root)?.into_iter().map(|entry| entry.id).collect();
    request.summary = request.summary.trim().to_owned();
    let entry = stage_entry(&mut tx, root, &manifest.id, &request, notes, &reserved)?;
    tx.commit()?;

    Ok(WorldEntryResponse { entry, workspace: project_lifecycle::read_workspace(root)? })
}

/// Share all identity, sidecar and retirement checks with the journaled intake path.
pub(crate) fn stage_entry(
    tx: &mut crate::services::project_store::atomic_write::SaveTransaction<'_>,
    root: &Path,
    project_id: &str,
    request: &CreateWorldEntryRequest,
    notes: &str,
    reserved: &std::collections::HashSet<String>,
) -> Result<WorldEntry, String> {
    // Retirements and creation share the editor lock so an identity is never recycled mid-delete.
    ensure_folder(root, Path::new("world/entries"))?;
    let name = required_name(&request.name, "World entry name is required.")?;
    let entries_root = root.join("world/entries");
    let mut base = unique_id("entry", &name, |_| false);
    // Long titles stay in metadata, while portable filenames have room for sidecars.
    base.truncate(96);
    let mut id = base.clone();
    let mut suffix = 2;
    while reserved.contains(&id)
        || is_retired(root, "world_entry", None, &id)?
        || occupied(&entries_root.join(format!("{id}.md")))?
        || occupied(&entries_root.join(format!("{id}.json")))?
        || occupied(&entries_root.join(format!("{id}.facts.jsonl")))?
    {
        id = format!("{base}_{suffix}");
        suffix += 1;
    }
    let notes_path = format!("world/entries/{id}.md");
    let entry = WorldEntry {
        id: id.clone(),
        project_id: project_id.to_owned(),
        category_id: request.category_id.clone(),
        name: name.clone(),
        aliases: Vec::new(),
        status: fallback_value(&request.status, "draft").to_lowercase(),
        summary: request.summary.clone(),
        notes_path: notes_path.clone(),
        pinned: false,
    };

    tx.stage(&root.join(notes_path), None, notes.to_owned())?;
    // Reserve the optional sidecar too, so a conflicting file cannot become inherited facts.
    tx.stage(&entries_root.join(format!("{id}.facts.jsonl")), None, String::new())?;
    tx.stage(&entries_root.join(format!("{id}.json")), None, pretty(&entry)?)?;
    Ok(entry)
}

/// Implements the read world entries operation for Create world entries.
pub fn read_world_entries(root: impl AsRef<Path>) -> Result<Vec<WorldEntry>, String> {
    read_entries_with_check(root.as_ref(), &|| Ok(()))
}

/// Interrupt large directory scans between files when the consumer has been superseded.
pub(crate) fn read_entries_with_check(
    root: &Path,
    check: &dyn Fn() -> Result<(), String>,
) -> Result<Vec<WorldEntry>, String> {
    let entries_root = root.join("world").join("entries");
    if !entries_root.exists() {
        return Ok(Vec::new());
    }

    let mut entries = Vec::new();
    for entry in fs::read_dir(entries_root).map_err(|error| error.to_string())? {
        check()?;
        let entry = entry.map_err(|error| error.to_string())?;
        if entry.path().extension().and_then(|value| value.to_str()) != Some("json") {
            continue;
        }
        if let Ok(world_entry) = read_json::<WorldEntry>(entry.path()) {
            entries.push(world_entry);
        }
    }

    entries.sort_by_cached_key(|entry| (slugify(&entry.category_id), slugify(&entry.name)));
    Ok(entries)
}

/// Implements the fallback value operation for Create world entries.
fn fallback_value(value: &str, fallback: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        fallback.to_string()
    } else {
        trimmed.to_string()
    }
}

/// Implements the required name operation for Create world entries.
fn required_name(value: &str, message: &str) -> Result<String, String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        Err(message.to_string())
    } else {
        Ok(trimmed.to_string())
    }
}
