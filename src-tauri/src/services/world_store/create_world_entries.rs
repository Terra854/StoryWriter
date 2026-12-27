// Implements worldbuilding persistence and projections for Create world entries. World
// documents remain editable project files while derived views are rebuilt from them.
use std::fs;
use std::path::Path;

use crate::models::world_entry::WorldEntry;
use crate::models::world_store_create_world_entries::{
    CreateWorldEntryRequest, WorldEntryResponse,
};
use crate::services::project_store::json_store::{read_json, write_json};
use crate::services::project_store::manifest_repository::read_manifest;
use crate::services::project_store::markdown_store::write_markdown;
use crate::services::project_store::project_lifecycle;

use super::create_world_categories::{read_world_categories, slugify, unique_id};

/// Implements the create world entry operation for Create world entries.
pub fn create_world_entry(request: CreateWorldEntryRequest) -> Result<WorldEntryResponse, String> {
    let root = Path::new(&request.project_path);
    let manifest = read_manifest(root)?;
    let categories = read_world_categories(root)?;
    if !categories.iter().any(|category| category.id == request.category_id) {
        return Err("Choose an existing world category before creating an entry.".to_string());
    }

    // Retirements and creation share the editor lock so an identity is never recycled mid-delete.
    let _lock = crate::services::project_store::atomic_write::SaveTransaction::begin(root)?;
    let existing = read_world_entries(root)?;
    let retired = retired_ids(root)?;
    let name = required_name(&request.name, "World entry name is required.")?;
    let id = unique_id("entry", &name, |candidate| {
        retired.contains(candidate) || existing.iter().any(|entry| entry.id == candidate)
    });
    let notes_path = format!("world/entries/{id}.md");
    let entry = WorldEntry {
        id: id.clone(),
        project_id: manifest.id,
        category_id: request.category_id,
        name: name.clone(),
        aliases: Vec::new(),
        status: fallback_value(&request.status, "draft").to_lowercase(),
        summary: request.summary.trim().to_string(),
        notes_path: notes_path.clone(),
        pinned: false,
    };

    let entries_root = root.join("world").join("entries");
    fs::create_dir_all(&entries_root).map_err(|error| error.to_string())?;
    write_json(entries_root.join(format!("{id}.json")), &entry)?;
    write_markdown(root.join(notes_path), "")?;

    Ok(WorldEntryResponse { entry, workspace: project_lifecycle::read_workspace(root)? })
}

/// An unreadable ledger blocks creation rather than risking inheritance of an old reference.
pub(super) fn retired_ids(root: &Path) -> Result<std::collections::BTreeSet<String>, String> {
    let Some(raw) = crate::services::project_store::atomic_write::read_optional(
        &root.join("world/retired-entry-ids.json"),
    )?
    else {
        return Ok(Default::default());
    };
    serde_json::from_str(&raw).map_err(|_| "Unreadable retired world identity ledger.".into())
}

/// Implements the read world entries operation for Create world entries.
pub fn read_world_entries(root: impl AsRef<Path>) -> Result<Vec<WorldEntry>, String> {
    let entries_root = root.as_ref().join("world").join("entries");
    if !entries_root.exists() {
        return Ok(Vec::new());
    }

    let mut entries = Vec::new();
    for entry in fs::read_dir(entries_root).map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        if entry.path().extension().and_then(|value| value.to_str()) != Some("json") {
            continue;
        }
        if let Ok(world_entry) = read_json::<WorldEntry>(entry.path()) {
            entries.push(world_entry);
        }
    }

    entries.sort_by(|left, right| {
        let left_key = (slugify(&left.category_id), slugify(&left.name));
        let right_key = (slugify(&right.category_id), slugify(&right.name));
        left_key.cmp(&right_key)
    });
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
