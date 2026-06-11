// Implements worldbuilding persistence and projections for Edit world entries projection.
// World documents remain editable project files while derived views are rebuilt from them.
use crate::models::world_entry::WorldEntry;
use crate::models::world_fact::WorldFact;
use crate::models::world_store_edit_world_entries::WorldEntryEditProposal;

/// Carries Edited World Entry Projection data across the Edit world entries projection backend
/// boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditedWorldEntryProjection {
    pub entry_id: String,
    pub sidebar_label: String,
    pub context_summary: String,
    pub fact_count: usize,
    pub has_pending_proposal: bool,
}

/// Implements the project edited world entry operation for Edit world entries projection.
pub fn project_edited_world_entry(
    entry: &WorldEntry,
    facts: &[WorldFact],
    proposal: Option<&WorldEntryEditProposal>,
) -> EditedWorldEntryProjection {
    EditedWorldEntryProjection {
        entry_id: entry.id.clone(),
        sidebar_label: entry.name.clone(),
        context_summary: entry.summary.clone(),
        fact_count: facts.len(),
        has_pending_proposal: proposal
            .map(|proposal| proposal.status == "proposed")
            .unwrap_or(false),
    }
}
