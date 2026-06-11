// Exercises the Edit Story Metadata backend feature through its command contracts and service tests.
/// Includes command-contract tests for Edit Story Metadata.
#[path = "command_contracts/edit-story-metadata_contract.rs"]
mod edit_story_metadata_contract;

/// Includes service-level tests for Edit Story Metadata.
#[path = "document_store/edit-story-metadata_service.rs"]
mod edit_story_metadata_service;
