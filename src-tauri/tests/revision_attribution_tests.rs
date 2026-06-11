// Exercises the Revision Attribution backend feature through its command contracts and service tests.
/// Includes command-contract tests for AI Change Attribution.
#[path = "command_contracts/ai_change_attribution_contract.rs"]
mod ai_change_attribution_contract;

/// Includes service-level tests for AI Change Attribution.
#[path = "revisions/ai_change_attribution_service.rs"]
mod ai_change_attribution_service;

/// Includes parser recovery tests for AI Change Attribution.
#[path = "ai_harness/ai_change_attribution_parser.rs"]
mod ai_change_attribution_parser;
