// Exercises the Activity Bar Modes backend feature through its command contracts and service tests.
/// Includes command-contract tests for Activity Bar Modes.
#[path = "command_contracts/activity_bar_modes_contract.rs"]
mod activity_bar_modes_contract;

/// Includes service-level tests for Activity Bar Modes.
#[path = "document_store/activity_bar_modes_service.rs"]
mod activity_bar_modes_service;
