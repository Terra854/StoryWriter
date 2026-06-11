// Exercises the Rewrite Selection backend feature through its command contracts and service tests.
/// Includes command-contract tests for Rewrite Selection.
#[path = "command_contracts/rewrite_selection_contract.rs"]
mod rewrite_selection_contract;

/// Includes command-contract tests for Expand Condense.
#[path = "command_contracts/expand_condense_contract.rs"]
mod expand_condense_contract;

/// Includes parser recovery tests for Rewrite Selection.
#[path = "ai_harness/rewrite_selection_parser.rs"]
mod rewrite_selection_parser;

/// Includes parser recovery tests for Expand Condense.
#[path = "ai_harness/expand_condense_parser.rs"]
mod expand_condense_parser;

/// Includes service-level tests for Rewrite Selection.
#[path = "ai_harness/rewrite_selection_service.rs"]
mod rewrite_selection_service;

/// Includes service-level tests for Expand Condense Selection.
#[path = "ai_harness/expand_condense_selection_service.rs"]
mod expand_condense_selection_service;
