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
        project_path: request.project_path.clone(),
        entry_id: request.entry_id,
    })?;
    let research = details.assessments;
    // Retain the historical author-research list separately from current scene evidence.
    let context_facts = details
        .facts
        .iter()
        .zip(research)
        .filter_map(|(f, s)| s.eligible.then(|| f.clone()))
        .collect();
    let scene = crate::models::story_memory::ScenePolicy {
        mode: "scene".into(),
        cutoff: Some(request.year),
        cutoff_order: None,
        viewpoint_id: None,
    };
    let states = super::fact_policy::classify_project_facts(
        std::path::Path::new(&request.project_path),
        &details.facts,
        Some(&scene),
    );
    let (mut active_facts, mut inactive_facts) = (vec![], vec![]);
    for (fact, state) in details.facts.into_iter().zip(states) {
        if state.eligible {
            active_facts.push(fact)
        } else {
            inactive_facts.push(fact)
        }
    }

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
    let scene = crate::models::story_memory::ScenePolicy {
        mode: "scene".into(),
        cutoff: Some(year),
        cutoff_order: None,
        viewpoint_id: None,
    };
    super::fact_policy::classify_facts(std::slice::from_ref(fact), Some(&scene))[0].eligible
}

/// Research still excludes provisional, rejected and malformed claims.
pub fn fact_is_available_for_context(fact: &WorldFact) -> bool {
    super::fact_policy::classify_facts(std::slice::from_ref(fact), None)[0].eligible
}
