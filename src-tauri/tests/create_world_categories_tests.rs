// Exercises the Create World Categories backend feature through its command contracts and service tests.
/// Includes command-contract tests for Create World Categories.
#[path = "command_contracts/create_world_categories_contract.rs"]
mod create_world_categories_contract;

/// Includes service-level tests for Create World Categories.
#[path = "world_store/create_world_categories_service.rs"]
mod create_world_categories_service;
