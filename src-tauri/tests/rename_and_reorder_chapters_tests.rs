// Exercises the Rename And Reorder Chapters backend feature through its command contracts and service tests.
/// Includes command-contract tests for Rename And Reorder Chapters.
#[path = "command_contracts/rename-and-reorder-chapters_contract.rs"]
mod rename_and_reorder_chapters_contract;

/// Includes service-level tests for Rename And Reorder Chapters.
#[path = "document_store/rename-and-reorder-chapters_service.rs"]
mod rename_and_reorder_chapters_service;
