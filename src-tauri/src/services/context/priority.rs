// Implements context-selection behavior for Priority. These services decide which project
// documents are included while keeping selection traceable.
use crate::models::context::ContextItem;

/// Implements the sort by priority operation for Priority.
pub fn sort_by_priority(items: &mut [ContextItem]) {
    items.sort_by(|a, b| b.priority.cmp(&a.priority).then(a.title.cmp(&b.title)));
}
