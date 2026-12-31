// Implements worldbuilding persistence and projections for Create world categories. World
// documents remain editable project files while derived views are rebuilt from them.
use std::collections::HashSet;
use std::path::Path;

use crate::models::document_store_edit_manuscript_text::SaveGuard;
use crate::models::world_category::WorldCategory;
use crate::models::world_store_create_world_categories::{
    CreateWorldCategoryRequest, SaveWorldCategoriesRequest, WorldCategoriesResponse,
    WorldCategoryInput, WorldCategoryResponse,
};
use crate::services::document_store::structural::{ensure_folder, pretty};
use crate::services::project_store::atomic_write::{disk_version, SaveTransaction};
use crate::services::project_store::manifest_repository::read_manifest;
use crate::services::project_store::project_lifecycle;

use super::{create_world_entries::verified_entries, library_guard};

/// Implements the create world category operation for Create world categories.
pub fn create_world_category(
    request: CreateWorldCategoryRequest,
) -> Result<WorldCategoryResponse, String> {
    create_world_category_guarded(request, None)
}

/// Compare the reviewed catalog under the same lock used to publish it.
pub(crate) fn create_world_category_guarded(
    request: CreateWorldCategoryRequest,
    guard: Option<&SaveGuard>,
) -> Result<WorldCategoryResponse, String> {
    let root = Path::new(&request.project_path);
    let tx = library_guard::begin(root, guard)?;
    let manifest = read_manifest(root)?;
    let (mut categories, raw) = category_snapshot(root)?;
    library_guard::check(guard, raw.as_deref())?;
    validate_catalog(&categories, &manifest.id)?;
    let display_order = categories.len() as i32 + 1;
    let category = WorldCategory {
        id: unique_category_id(&categories, &request.name),
        project_id: manifest.id,
        name: required_name(&request.name, "World category name is required.")?,
        plural_name: request
            .plural_name
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| format!("{}s", request.name.trim())),
        icon_key: fallback_value(&request.icon_key, "scroll"),
        accent_color: fallback_value(&request.accent_color, "#d8a76f"),
        display_order,
        default_open: true,
    };
    categories.push(category.clone());
    let mut workspace = project_lifecycle::read_workspace(root)?;
    workspace.world_categories_version = publish_categories(root, tx, raw, &categories)?;
    workspace.world_categories = categories;
    Ok(WorldCategoryResponse { category, workspace })
}

/// Implements the save world categories operation for Create world categories.
pub fn save_world_categories(
    request: SaveWorldCategoriesRequest,
) -> Result<WorldCategoriesResponse, String> {
    save_world_categories_guarded(request, None)
}

/// Compare the reviewed catalog under the same lock used to publish it.
pub(crate) fn save_world_categories_guarded(
    request: SaveWorldCategoriesRequest,
    guard: Option<&SaveGuard>,
) -> Result<WorldCategoriesResponse, String> {
    let root = Path::new(&request.project_path);
    let tx = library_guard::begin(root, guard)?;
    let manifest = read_manifest(root)?;
    let (previous, raw) = category_snapshot(root)?;
    library_guard::check(guard, raw.as_deref())?;
    validate_catalog(&previous, &manifest.id)?;
    let mut categories = Vec::new();

    for (index, input) in request.categories.iter().enumerate() {
        categories.push(category_from_input(input, &previous, &manifest.id, index as i32 + 1)?);
    }

    validate_catalog(&categories, &manifest.id)?;
    let category_ids =
        categories.iter().map(|category| category.id.as_str()).collect::<HashSet<_>>();
    for entry in verified_entries(root, &manifest.id)? {
        if !category_ids.contains(entry.category_id.as_str()) {
            return Err(format!(
                "Cannot remove category {} while world entry {} still uses it.",
                entry.category_id, entry.name
            ));
        }
    }

    let mut workspace = project_lifecycle::read_workspace(root)?;
    workspace.world_categories_version = publish_categories(root, tx, raw, &categories)?;
    workspace.world_categories = categories.clone();
    Ok(WorldCategoriesResponse { categories, workspace })
}

/// Implements the read world categories operation for Create world categories.
pub fn read_world_categories(root: impl AsRef<Path>) -> Result<Vec<WorldCategory>, String> {
    Ok(category_snapshot(root.as_ref())?.0)
}

/// Preserve the exact snapshot alongside the display order for checked read-modify-write.
pub(crate) fn category_snapshot(
    root: &Path,
) -> Result<(Vec<WorldCategory>, Option<String>), String> {
    let raw = library_guard::read(root, "world/categories.json")?;
    let mut categories: Vec<WorldCategory> =
        serde_json::from_str(raw.as_deref().unwrap_or("[]")).map_err(|e| e.to_string())?;
    categories.sort_by_key(|category| category.display_order);
    Ok((categories, raw))
}

/// A direct replacement uses the same lock and journal as category creation during import.
pub fn write_world_categories(
    root: impl AsRef<Path>,
    categories: &[WorldCategory],
) -> Result<(), String> {
    let root = root.as_ref();
    let tx = SaveTransaction::begin(root)?;
    let (_, raw) = category_snapshot(root)?;
    validate_catalog(categories, &read_manifest(root)?.id)?;
    publish_categories(root, tx, raw, categories).map(|_| ())
}

/// Extension merging and reference checks require an unambiguous local owner per row.
pub(super) fn validate_catalog(rows: &[WorldCategory], project: &str) -> Result<(), String> {
    let mut ids = HashSet::new();
    for row in rows {
        let id = row.id.as_str();
        if id.trim().is_empty()
            || id.trim() != id
            || matches!(id, "." | "..")
            || id.contains(['/', '\\', ':'])
            || id.chars().any(char::is_control)
            || row.project_id != project
            || !ids.insert(id)
        {
            return Err(
                "Duplicate, invalid or foreign world category. Check the category list.".into()
            );
        }
    }
    Ok(())
}

/// Preserve extension fields on surviving rows. New rows must not inherit another owner's data.
fn publish_categories(
    root: &Path,
    mut tx: SaveTransaction<'_>,
    raw: Option<String>,
    categories: &[WorldCategory],
) -> Result<String, String> {
    ensure_folder(root, Path::new("world"))?;
    let prior: Vec<serde_json::Value> =
        serde_json::from_str(raw.as_deref().unwrap_or("[]")).map_err(|e| e.to_string())?;
    let mut updated = Vec::with_capacity(categories.len());
    for row in categories {
        let mut value = prior
            .iter()
            .find(|v| v["id"] == row.id && v["project_id"] == row.project_id)
            .cloned()
            .unwrap_or_else(|| serde_json::json!({}));
        let fields = serde_json::to_value(row).map_err(|e| e.to_string())?;
        value
            .as_object_mut()
            .ok_or("Invalid category metadata.")?
            .extend(fields.as_object().ok_or("Invalid category fields.")?.clone());
        updated.push(value);
    }
    let bytes = pretty(&updated)?;
    let version = disk_version(&[Some(&bytes)]);
    tx.stage(&categories_path(root), raw, bytes)?;
    tx.commit()?;
    Ok(version)
}

/// Implements the category from input operation for Create world categories.
fn category_from_input(
    input: &WorldCategoryInput,
    previous: &[WorldCategory],
    project_id: &str,
    display_order: i32,
) -> Result<WorldCategory, String> {
    let name = required_name(&input.name, "World category name is required.")?;
    let id = input
        .id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| unique_category_id(previous, &name));

    Ok(WorldCategory {
        id,
        project_id: project_id.to_string(),
        name,
        plural_name: required_name(&input.plural_name, "World category plural label is required.")?,
        icon_key: fallback_value(&input.icon_key, "scroll"),
        accent_color: fallback_value(&input.accent_color, "#d8a76f"),
        display_order,
        default_open: input.default_open.unwrap_or(true),
    })
}

/// Implements the categories path operation for Create world categories.
fn categories_path(root: impl AsRef<Path>) -> std::path::PathBuf {
    root.as_ref().join("world").join("categories.json")
}

/// Implements the unique category id operation for Create world categories.
fn unique_category_id(existing: &[WorldCategory], name: &str) -> String {
    unique_id("cat", name, |candidate| existing.iter().any(|category| category.id == candidate))
}

/// Implements the unique id operation for Create world categories.
pub fn unique_id(prefix: &str, name: &str, exists: impl Fn(&str) -> bool) -> String {
    let slug = slugify(name);
    let base = if slug.is_empty() { prefix.to_string() } else { format!("{prefix}_{slug}") };
    if !exists(&base) {
        return base;
    }

    for suffix in 2.. {
        let candidate = format!("{base}_{suffix}");
        if !exists(&candidate) {
            return candidate;
        }
    }

    unreachable!()
}

/// Implements the slugify operation for Create world categories.
pub fn slugify(value: &str) -> String {
    let mut slug = String::new();
    let mut previous_separator = false;

    for character in value.trim().chars() {
        if character.is_ascii_alphanumeric() {
            slug.push(character.to_ascii_lowercase());
            previous_separator = false;
        } else if !previous_separator {
            slug.push('_');
            previous_separator = true;
        }
    }

    slug.trim_matches('_').to_string()
}

/// Implements the fallback value operation for Create world categories.
fn fallback_value(value: &str, fallback: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        fallback.to_string()
    } else {
        trimmed.to_string()
    }
}

/// Implements the required name operation for Create world categories.
fn required_name(value: &str, message: &str) -> Result<String, String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        Err(message.to_string())
    } else {
        Ok(trimmed.to_string())
    }
}
