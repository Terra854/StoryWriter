// Exercises the Word And Scene Counts backend feature through its command contracts and service tests.
/// Includes command-contract tests for Word And Scene Counts.
#[path = "command_contracts/word_and_scene_counts_contract.rs"]
mod word_and_scene_counts_contract;

/// Includes service-level tests for Word And Scene Counts.
#[path = "document_store/word_and_scene_counts_service.rs"]
mod word_and_scene_counts_service;
