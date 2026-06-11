// Exercises the Manage Recent Projects backend feature through its command contracts and service tests.
/// Includes command-contract tests for Manage Recent Projects.
#[path = "command_contracts/manage-recent-projects_contract.rs"]
mod manage_recent_projects_contract;

/// Includes service-level tests for Manage Recent Projects.
#[path = "project_store/manage-recent-projects_service.rs"]
mod manage_recent_projects_service;
