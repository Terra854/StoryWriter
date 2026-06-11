// Implements context-selection behavior for Automatic suggestions. These services decide which
// project documents are included while keeping selection traceable.
use std::collections::HashSet;
use std::path::Path;

use crate::models::context_automatic_suggestions::{
    AutomaticContextSuggestionsRequest, AutomaticContextSuggestionsResponse,
};
use crate::services::project_store::manifest_repository::read_manifest;
use crate::services::project_store::project_lifecycle;
use crate::services::world_store::create_world_entries::read_world_entries;

use super::automatic_suggestions_projection::{
    project_automatic_context_entries, suggestion_candidates,
};

/// Implements the suggest automatic context entries operation for Automatic suggestions.
pub fn suggest_automatic_context_entries(
    request: AutomaticContextSuggestionsRequest,
) -> Result<AutomaticContextSuggestionsResponse, String> {
    let root = Path::new(&request.project_path);
    read_manifest(root)?;

    let entries = read_world_entries(root)?;
    let pinned_ids: HashSet<String> =
        entries.iter().filter(|entry| entry.pinned).map(|entry| entry.id.clone()).collect();
    let ignored_ids: HashSet<String> = request.ignored_entry_ids.into_iter().collect();
    let suggestions = project_automatic_context_entries(
        &entries,
        &request.active_text,
        &request.selection_text,
        &request.question,
        &pinned_ids,
        &ignored_ids,
    );
    let context_candidates = suggestion_candidates(&suggestions);

    Ok(AutomaticContextSuggestionsResponse {
        suggestions,
        context_candidates,
        workspace: project_lifecycle::read_workspace(root)?,
    })
}
