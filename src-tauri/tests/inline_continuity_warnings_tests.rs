// Exercises the Inline Continuity Warnings backend feature through its command contracts and service tests.
/// Includes command-contract tests for Inline Continuity Warnings.
#[path = "command_contracts/inline-continuity-warnings_contract.rs"]
mod inline_continuity_warnings_contract;

/// Includes service-level tests for Inline Continuity Warnings.
#[path = "continuity/inline-continuity-warnings_service.rs"]
mod inline_continuity_warnings_service;

/// Includes parser recovery tests for Inline Continuity Warnings.
#[path = "ai_harness/inline-continuity-warnings_parser.rs"]
mod inline_continuity_warnings_parser;
