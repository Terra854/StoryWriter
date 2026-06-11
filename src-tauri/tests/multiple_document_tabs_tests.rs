// Exercises the Multiple Document Tabs backend feature through its command contracts and service tests.
/// Includes command-contract tests for Multiple Document Tabs.
#[path = "command_contracts/multiple_document_tabs_contract.rs"]
mod multiple_document_tabs_contract;

/// Includes service-level tests for Multiple Document Tabs.
#[path = "document_store/multiple_document_tabs_service.rs"]
mod multiple_document_tabs_service;
