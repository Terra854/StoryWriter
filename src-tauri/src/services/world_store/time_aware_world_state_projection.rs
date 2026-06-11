// Implements worldbuilding persistence and projections for Time aware world state projection.
// World documents remain editable project files while derived views are rebuilt from them.
use crate::models::world_store_time_aware_world_state::TimeAwareWorldStateResponse;

/// Carries Time Aware World State Projection data across the Time aware world state projection
/// backend boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeAwareWorldStateProjection {
    pub entry_id: String,
    pub year: i32,
    pub active_fact_count: usize,
    pub inactive_fact_count: usize,
    pub context_fact_count: usize,
}

/// Implements the project time aware state operation for Time aware world state projection.
pub fn project_time_aware_state(
    state: &TimeAwareWorldStateResponse,
) -> TimeAwareWorldStateProjection {
    TimeAwareWorldStateProjection {
        entry_id: state.entry.id.clone(),
        year: state.year,
        active_fact_count: state.active_facts.len(),
        inactive_fact_count: state.inactive_facts.len(),
        context_fact_count: state.context_facts.len(),
    }
}
