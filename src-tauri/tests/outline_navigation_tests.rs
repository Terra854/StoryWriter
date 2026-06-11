// Exercises the Outline Navigation backend feature through its command contracts and service tests.
/// Includes command-contract tests for Outline Navigation.
#[path = "command_contracts/outline-navigation_contract.rs"]
mod outline_navigation_contract;

/// Includes service-level tests for Outline Navigation.
#[path = "document_store/outline-navigation_service.rs"]
mod outline_navigation_service;
