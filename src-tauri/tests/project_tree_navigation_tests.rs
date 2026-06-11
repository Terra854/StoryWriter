// Exercises the Project Tree Navigation backend feature through its command contracts and service tests.
/// Includes command-contract tests for Project Tree Navigation.
#[path = "command_contracts/project_tree_navigation_contract.rs"]
mod project_tree_navigation_contract;

/// Includes service-level tests for Project Tree Navigation.
#[path = "document_store/project_tree_navigation_service.rs"]
mod project_tree_navigation_service;
