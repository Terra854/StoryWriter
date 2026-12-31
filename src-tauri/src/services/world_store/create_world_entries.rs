// Implements worldbuilding persistence and projections for Create world entries. World
// documents remain editable project files while derived views are rebuilt from them.
use std::path::Path;

use crate::models::world_entry::WorldEntry;
use crate::models::world_store_create_world_entries::{
    CreateWorldEntryRequest, WorldEntryResponse,
};
use crate::services::document_store::{
    retired::is_retired,
    structural::{ensure_folder, occupied, pretty},
};
use crate::services::project_store::json_store::{read_json, read_metadata_folder};
use crate::services::project_store::manifest_repository::read_manifest;
use crate::services::project_store::project_lifecycle;

use super::create_world_categories::{category_snapshot, slugify, unique_id, validate_catalog};
use super::library_guard;
use crate::models::document_store_edit_manuscript_text::SaveGuard;

/// Implements the create world entry operation for Create world entries.
pub fn create_world_entry(request: CreateWorldEntryRequest) -> Result<WorldEntryResponse, String> {
    create_world_entry_with_content(request, "")
}

/// Publish imported notes with their metadata under the same claimed identity.
pub(crate) fn create_world_entry_with_content(
    request: CreateWorldEntryRequest,
    notes: &str,
) -> Result<WorldEntryResponse, String> {
    create_world_entry_guarded(request, notes, None)
}

/// The selected category must still belong to the exact catalog shown at creation.
pub(crate) fn create_world_entry_guarded(
    request: CreateWorldEntryRequest,
    notes: &str,
    guard: Option<&SaveGuard>,
) -> Result<WorldEntryResponse, String> {
    let mut request = request;
    let root = Path::new(&request.project_path);
    let mut tx = library_guard::begin(root, guard)?;
    let manifest = read_manifest(root)?;
    let (categories, raw) = category_snapshot(root)?;
    library_guard::check(guard, raw.as_deref())?;
    validate_catalog(&categories, &manifest.id)?;
    if !categories.iter().any(|category| category.id == request.category_id) {
        return Err("Choose an existing world category before creating an entry.".to_string());
    }

    let reserved =
        verified_entries(root, &manifest.id)?.into_iter().map(|entry| entry.id).collect();
    let mut workspace = project_lifecycle::read_workspace(root)?;
    request.summary = request.summary.trim().to_owned();
    let entry = stage_entry(&mut tx, root, &manifest.id, &request, notes, &reserved)?;
    // A category can also change through an external editor while projecting the workspace.
    if category_snapshot(root)?.1 != raw {
        return Err("World categories changed. Reopen the project and review them again.".into());
    }
    tx.commit()?;
    workspace.world_entries.push(entry.clone());
    workspace
        .world_entries
        .sort_by_cached_key(|entry| (slugify(&entry.category_id), slugify(&entry.name)));
    Ok(WorldEntryResponse { entry, workspace })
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

/// A damaged or redirected descriptor is not evidence that its category is unreferenced.
/// Keep the ordinary, tolerant display projection separate from this structural preflight.
pub(super) fn verified_entries(root: &Path, project: &str) -> Result<Vec<WorldEntry>, String> {
    let folder = root.join("world/entries");
    let invalid = "Cannot verify every world entry. Repair invalid entry metadata before editing the library.";
    if root.join("world").is_symlink() || folder.is_symlink() {
        return Err(invalid.into());
    }
    if !folder.try_exists().map_err(|_| invalid)? {
        return Ok(Vec::new());
    }
    if folder.canonicalize().map_err(|_| invalid)?
        != root.canonicalize().map_err(|_| invalid)?.join("world/entries")
    {
        return Err(invalid.into());
    }
    read_metadata_folder(&folder, &|| Ok(()), |path| {
        if path.is_symlink() || !path.is_file() {
            return Err(invalid.into());
        }
        let entry: WorldEntry = read_json(path).map_err(|_| invalid)?;
        let id = &entry.id;
        if id.trim().is_empty()
            || id.contains(['/', '\\', ':'])
            || entry.project_id != project
            || path.file_stem().and_then(|s| s.to_str()) != Some(id.as_str())
            || Path::new(&entry.notes_path) != Path::new(&format!("world/entries/{id}.md"))
        {
            return Err(invalid.into());
        }
        Ok(Some(entry))
    })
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

    // Preserve the existing projection rule: one unreadable record does not hide its peers.
    let mut entries =
        read_metadata_folder(&entries_root, check, |path| Ok(read_json::<WorldEntry>(path).ok()))?;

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
