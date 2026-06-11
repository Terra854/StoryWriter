// Exercises the Pin Context Entries backend feature through its command contracts and service tests.
/// Includes command-contract tests for Pin Context Entries.
#[path = "command_contracts/pin_context_entries_contract.rs"]
mod pin_context_entries_contract;

/// Includes service-level tests for Pin Context Entries.
#[path = "context/pin_context_entries_service.rs"]
mod pin_context_entries_service;
