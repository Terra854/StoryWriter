// Exercises the Remove Recent Project backend feature through its command contracts and service tests.
/// Includes command-contract tests for Remove Recent Project.
#[path = "command_contracts/remove-recent-project_contract.rs"]
mod remove_recent_project_contract;

/// Includes service-level tests for Remove Recent Project.
#[path = "project_store/remove-recent-project_service.rs"]
mod remove_recent_project_service;
