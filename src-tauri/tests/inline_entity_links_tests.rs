// Exercises the Inline Entity Links backend feature through its command contracts and service tests.
/// Includes command-contract tests for Inline Entity Links.
#[path = "command_contracts/inline_entity_links_contract.rs"]
mod inline_entity_links_contract;

/// Includes service-level tests for Inline Entity Links.
#[path = "context/inline_entity_links_service.rs"]
mod inline_entity_links_service;
