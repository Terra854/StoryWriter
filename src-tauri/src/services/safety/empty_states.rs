// Implements backend service logic for Empty states. Service modules own business rules so
// command handlers remain small and predictable.
use crate::models::safety::{EmptyStateDescriptor, EmptyStateRequest, EmptyStateResponse};

/// Implements the empty state status operation for Empty states.
pub fn empty_state_status(request: EmptyStateRequest) -> EmptyStateResponse {
    let mut states = Vec::new();

    if request.story_count == 0 {
        states.push(state(
            "stories",
            "No stories yet",
            "Create a story to start building this project.",
            Some("New story"),
        ));
    }
    if request.story_count > 0 && request.document_count == 0 {
        states.push(state(
            "storyDocuments",
            "No chapters yet",
            "Add a chapter to this story when you are ready to write.",
            Some("New chapter"),
        ));
    }
    if request.world_category_count == 0 {
        states.push(state(
            "worldCategories",
            "No world categories yet",
            "Add a category before creating characters, locations, factions, or other world entries.",
            Some("Add category"),
        ));
    }
    if request.world_category_count > 0 && request.world_entry_count == 0 {
        states.push(state(
            "worldEntries",
            "No world entries yet",
            "Create entries after adding categories so context and AI workflows have project lore to use.",
            Some("New entry"),
        ));
    }
    if request.document_count == 0 && request.world_entry_count == 0 {
        states.push(state(
            "search",
            "Nothing to search yet",
            "Saved manuscripts and world entries will appear here once this project has content.",
            None,
        ));
    }
    if request.revision_count == 0 {
        states.push(state(
            "revisions",
            "No revisions yet",
            "Save a document to create its first revision snapshot.",
            None,
        ));
    }
    if !request.active_document && request.world_entry_count == 0 {
        states.push(state(
            "context",
            "No context yet",
            "Open a document or create world entries to build useful context.",
            None,
        ));
    }
    if !request.active_document || request.model_profile_count == 0 {
        states.push(state(
            "assistant",
            "No assistant context yet",
            "Open a document and configure a model profile before asking the assistant.",
            None,
        ));
    }

    EmptyStateResponse { states }
}

/// Implements the state operation for Empty states.
fn state(
    surface: &str,
    title: &str,
    message: &str,
    action_label: Option<&str>,
) -> EmptyStateDescriptor {
    EmptyStateDescriptor {
        surface: surface.to_string(),
        title: title.to_string(),
        message: message.to_string(),
        action_label: action_label.map(str::to_string),
    }
}
