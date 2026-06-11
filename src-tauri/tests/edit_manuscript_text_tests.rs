// Exercises the Edit Manuscript Text backend feature through its command contracts and service tests.
/// Includes command-contract tests for Edit Manuscript Text.
#[path = "command_contracts/edit_manuscript_text_contract.rs"]
mod edit_manuscript_text_contract;

/// Includes service-level tests for Edit Manuscript Text.
#[path = "document_store/edit_manuscript_text_service.rs"]
mod edit_manuscript_text_service;
