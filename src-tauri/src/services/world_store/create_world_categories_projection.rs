// Implements worldbuilding persistence and projections for Create world categories projection.
// World documents remain editable project files while derived views are rebuilt from them.
use crate::models::world_category::WorldCategory;
use crate::models::world_entry::WorldEntry;

/// Carries World Category Projection data across the Create world categories projection
/// backend boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldCategoryProjection {
    pub id: String,
    pub name: String,
    pub plural_name: String,
    pub icon_key: String,
    pub accent_color: String,
    pub entry_count: usize,
    pub default_open: bool,
}

/// Implements the project world categories operation for Create world categories projection.
pub fn project_world_categories(
    categories: &[WorldCategory],
    entries: &[WorldEntry],
) -> Vec<WorldCategoryProjection> {
    let mut ordered = categories.to_vec();
    ordered.sort_by_key(|category| category.display_order);

    ordered
        .into_iter()
        .map(|category| {
            let entry_count =
                entries.iter().filter(|entry| entry.category_id == category.id).count();
            WorldCategoryProjection {
                id: category.id,
                name: category.name,
                plural_name: category.plural_name,
                icon_key: category.icon_key,
                accent_color: category.accent_color,
                entry_count,
                default_open: category.default_open,
            }
        })
        .collect()
}
