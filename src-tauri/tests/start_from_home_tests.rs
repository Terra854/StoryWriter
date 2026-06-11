// Exercises the Start From Home backend feature through its command contracts and service tests.
/// Includes command-contract tests for Start From Home.
#[path = "command_contracts/start_from_home_contract.rs"]
mod start_from_home_contract;

/// Includes service-level tests for Start From Home.
#[path = "project_store/start_from_home_service.rs"]
mod start_from_home_service;
