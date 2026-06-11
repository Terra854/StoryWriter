// Implements worldbuilding persistence and projections for Create world entries projection.
// World documents remain editable project files while derived views are rebuilt from them.
use crate::models::world_category::WorldCategory;
use crate::models::world_entry::WorldEntry;

/// Carries World Entry Projection data across the Create world entries projection backend
/// boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldEntryProjection {
    pub id: String,
    pub category_id: String,
    pub category_name: String,
    pub name: String,
    pub status: String,
    pub summary: String,
    pub pinned: bool,
}

/// Implements the project world entries operation for Create world entries projection.
pub fn project_world_entries(
    categories: &[WorldCategory],
    entries: &[WorldEntry],
) -> Vec<WorldEntryProjection> {
    let mut projected = entries
        .iter()
        .map(|entry| {
            let category_name = categories
                .iter()
                .find(|category| category.id == entry.category_id)
                .map(|category| category.name.clone())
                .unwrap_or_else(|| "Uncategorized".to_string());
            WorldEntryProjection {
                id: entry.id.clone(),
                category_id: entry.category_id.clone(),
                category_name,
                name: entry.name.clone(),
                status: entry.status.clone(),
                summary: entry.summary.clone(),
                pinned: entry.pinned,
            }
        })
        .collect::<Vec<_>>();

    projected.sort_by(|left, right| {
        (left.category_name.as_str(), left.name.as_str())
            .cmp(&(right.category_name.as_str(), right.name.as_str()))
    });
    projected
}
