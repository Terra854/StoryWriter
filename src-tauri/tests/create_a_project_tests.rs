// Exercises the Create A Project backend feature through its command contracts and service tests.
/// Includes command-contract tests for Create A Project.
#[path = "command_contracts/create_a_project_contract.rs"]
mod create_a_project_contract;

/// Includes service-level tests for Create A Project.
#[path = "project_store/create_a_project_service.rs"]
mod create_a_project_service;
