// Exercises the Create World Entries backend feature through its command contracts and service tests.
/// Includes command-contract tests for Create World Entries.
#[path = "command_contracts/create_world_entries_contract.rs"]
mod create_world_entries_contract;
/// Includes command-contract tests for Delete World Entries.
#[path = "command_contracts/delete_world_entries_contract.rs"]
mod delete_world_entries_contract;

/// Includes service-level tests for Create World Entries.
#[path = "world_store/create_world_entries_service.rs"]
mod create_world_entries_service;
/// Includes service-level tests for Delete World Entries.
#[path = "world_store/delete_world_entries_service.rs"]
mod delete_world_entries_service;
