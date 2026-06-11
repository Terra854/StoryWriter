// Exercises the Save And Save All backend feature through its command contracts and service tests.
/// Includes command-contract tests for Save And Save All.
#[path = "command_contracts/save_and_save_all_contract.rs"]
mod save_and_save_all_contract;

/// Includes service-level tests for Save And Save All.
#[path = "document_store/save_and_save_all_service.rs"]
mod save_and_save_all_service;
