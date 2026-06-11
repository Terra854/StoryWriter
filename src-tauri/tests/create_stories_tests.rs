// Exercises the Create Stories backend feature through its command contracts and service tests.
/// Includes command-contract tests for Create Stories.
#[path = "command_contracts/create_stories_contract.rs"]
mod create_stories_contract;
/// Includes command-contract tests for Delete Stories.
#[path = "command_contracts/delete_stories_contract.rs"]
mod delete_stories_contract;

/// Includes service-level tests for Create Stories.
#[path = "document_store/create_stories_service.rs"]
mod create_stories_service;
/// Includes service-level tests for Delete Stories.
#[path = "document_store/delete_stories_service.rs"]
mod delete_stories_service;
