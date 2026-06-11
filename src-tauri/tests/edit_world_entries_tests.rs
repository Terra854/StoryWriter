// Exercises the Edit World Entries backend feature through its command contracts and service tests.
/// Includes command-contract tests for Edit World Entries.
#[path = "command_contracts/edit_world_entries_contract.rs"]
mod edit_world_entries_contract;

/// Includes service-level tests for Edit World Entries.
#[path = "world_store/edit_world_entries_service.rs"]
mod edit_world_entries_service;
