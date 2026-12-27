//! Deleted identities remain reserved even after a verified restoration.
//! Callers hold the structural writer lock throughout lookup and allocation.
use std::path::Path;

/// A document slug is meaningful only under its original story owner.
pub fn is_retired(
    root: &Path,
    kind: &str,
    story_id: Option<&str>,
    id: &str,
) -> Result<bool, String> {
    if kind == "world_entry" {
        let old = crate::services::project_store::atomic_write::read_optional(
            &root.join("world/retired-entry-ids.json"),
        )?;
        if let Some(text) = old {
            let items: std::collections::BTreeSet<String> = serde_json::from_str(&text)
                .map_err(|_| "Unreadable retired world identity ledger.")?;
            if items.contains(id) {
                return Ok(true);
            }
        }
    }
    Ok(super::trash::index(root)?.iter().any(|entry| {
        entry.kind == kind
            && entry.target_id == id
            && (kind != "manuscript" || entry.story_id.as_deref() == story_id)
    }))
}
