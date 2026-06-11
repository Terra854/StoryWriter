// Exercises the Create Chapters backend feature through its command contracts and service tests.
/// Includes command-contract tests for Create Chapters.
#[path = "command_contracts/create_chapters_contract.rs"]
mod create_chapters_contract;

/// Includes command-contract tests for Delete Documents.
#[path = "command_contracts/delete_documents_contract.rs"]
mod delete_documents_contract;

/// Includes service-level tests for Create Chapters.
#[path = "document_store/create_chapters_service.rs"]
mod create_chapters_service;

/// Includes service-level tests for Delete Documents.
#[path = "document_store/delete_documents_service.rs"]
mod delete_documents_service;
