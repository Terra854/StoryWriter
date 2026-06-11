// Exercises the Close Project Safely backend feature through its command contracts and service tests.
/// Includes command-contract tests for Close Project Safely.
#[path = "command_contracts/close_project_safely_contract.rs"]
mod close_project_safely_contract;

/// Includes service-level tests for Close Project Safely.
#[path = "document_store/close_project_safely_service.rs"]
mod close_project_safely_service;
