// Exercises the Open Existing Project backend feature through its command contracts and service tests.
/// Includes command-contract tests for Open Existing Project.
#[path = "command_contracts/open_existing_project_contract.rs"]
mod open_existing_project_contract;

/// Includes service-level tests for Open Existing Project.
#[path = "project_store/open_existing_project_service.rs"]
mod open_existing_project_service;
