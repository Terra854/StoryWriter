// Implements worldbuilding persistence and projections for Time aware world state. World
// documents remain editable project files while derived views are rebuilt from them.
use crate::models::world_fact::WorldFact;
use crate::models::world_store_edit_world_entries::ReadWorldEntryRequest;
use crate::models::world_store_time_aware_world_state::{
    TimeAwareWorldStateRequest, TimeAwareWorldStateResponse,
};

use super::edit_world_entries::read_world_entry;

/// Implements the time aware world state operation for Time aware world state.
pub fn time_aware_world_state(
    request: TimeAwareWorldStateRequest,
) -> Result<TimeAwareWorldStateResponse, String> {
    let details = read_world_entry(ReadWorldEntryRequest {
        project_path: request.project_path,
        entry_id: request.entry_id,
    })?;
    let context_facts =
        details.facts.iter().filter(|fact| fact_is_available_for_context(fact)).cloned().collect();
    let (active_facts, inactive_facts): (Vec<_>, Vec<_>) =
        details.facts.into_iter().partition(|fact| fact_is_active_in_year(fact, request.year));

    Ok(TimeAwareWorldStateResponse {
        entry: details.entry,
        year: request.year,
        active_facts,
        inactive_facts,
        context_facts,
        workspace: details.workspace,
    })
}

/// Implements the fact is active in year operation for Time aware world state.
pub fn fact_is_active_in_year(fact: &WorldFact, year: i32) -> bool {
    if !fact_is_available_for_context(fact) {
        return false;
    }

    let starts_before_or_at = fact.valid_from.map(|from| year >= from).unwrap_or(true);
    let ends_after_or_at = fact.valid_to.map(|to| year <= to).unwrap_or(true);
    starts_before_or_at && ends_after_or_at
}

/// Implements the fact is available for context operation for Time aware world state.
pub fn fact_is_available_for_context(fact: &WorldFact) -> bool {
    let status = fact.status.trim().to_lowercase();
    status != "rejected" && status != "deprecated"
}
