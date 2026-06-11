// Exercises the Unsaved Change Indicators backend feature through its command contracts and service tests.
/// Includes command-contract tests for Unsaved Change Indicators.
#[path = "command_contracts/unsaved_change_indicators_contract.rs"]
mod unsaved_change_indicators_contract;

/// Includes service-level tests for Unsaved Change Indicators.
#[path = "document_store/unsaved_change_indicators_service.rs"]
mod unsaved_change_indicators_service;
