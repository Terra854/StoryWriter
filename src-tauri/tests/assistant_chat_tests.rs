// Exercises the Assistant Chat backend feature through its command contracts and service tests.
/// Includes command-contract tests for Assistant Chat.
#[path = "command_contracts/assistant_chat_contract.rs"]
mod assistant_chat_contract;

/// Includes parser recovery tests for Assistant Chat.
#[path = "ai_harness/assistant_chat_parser.rs"]
mod assistant_chat_parser;

/// Includes service-level tests for Assistant Chat.
#[path = "ai_harness/assistant_chat_service.rs"]
mod assistant_chat_service;

/// Includes command-contract tests for Assistant Chat Decomposed Rewrite.
#[path = "command_contracts/assistant_chat_decomposed_rewrite_contract.rs"]
mod assistant_chat_decomposed_rewrite_contract;

/// Includes service-level tests for Assistant Chat Decomposed Rewrite.
#[path = "ai_harness/assistant_chat_decomposed_rewrite_service.rs"]
mod assistant_chat_decomposed_rewrite_service;

/// Includes command-contract tests for Assistant Chat Staged Edits.
#[path = "command_contracts/assistant_chat_staged_edits_contract.rs"]
mod assistant_chat_staged_edits_contract;

/// Includes parser recovery tests for Assistant Chat Staged Edits.
#[path = "ai_harness/assistant_chat_staged_edits_parser.rs"]
mod assistant_chat_staged_edits_parser;

/// Includes service-level tests for Assistant Chat Staged Edits.
#[path = "ai_harness/assistant_chat_staged_edits_service.rs"]
mod assistant_chat_staged_edits_service;

/// Test-only provider with explicit routing independent of future replies.
#[path = "support/chat_provider.rs"]
mod chat_provider;

/// Bounded section targeting and gaps in rewrite coverage.
#[path = "ai_harness/bounded_sections.rs"]
mod bounded_sections;

/// Creative requests cannot promote alternatives into manuscript changes.
#[path = "ai_harness/assistant_creative_service.rs"]
mod assistant_creative_service;
