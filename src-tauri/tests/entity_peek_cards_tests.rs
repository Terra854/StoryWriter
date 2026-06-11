// Exercises the Entity Peek Cards backend feature through its command contracts and service tests.
/// Includes command-contract tests for Entity Peek Cards.
#[path = "command_contracts/entity-peek-cards_contract.rs"]
mod entity_peek_cards_contract;

/// Includes service-level tests for Entity Peek Cards.
#[path = "context/entity-peek-cards_service.rs"]
mod entity_peek_cards_service;
