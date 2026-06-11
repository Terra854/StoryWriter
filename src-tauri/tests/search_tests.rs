// Exercises the Search backend feature through its command contracts and service tests.
/// Includes command-contract tests for Project Search.
#[path = "command_contracts/project_search_contract.rs"]
mod project_search_contract;

/// Includes service-level tests for Project Search.
#[path = "search/project_search_service.rs"]
mod project_search_service;

/// Includes performance guard tests for Search.
#[path = "search/search_perf.rs"]
mod search_perf;
