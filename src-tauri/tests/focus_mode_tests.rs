// Exercises the Focus Mode backend feature through its command contracts and service tests.
/// Includes command-contract tests for Focus Mode.
#[path = "command_contracts/focus-mode_contract.rs"]
mod focus_mode_contract;

/// Includes service-level tests for Focus Mode.
#[path = "document_store/focus-mode_service.rs"]
mod focus_mode_service;
