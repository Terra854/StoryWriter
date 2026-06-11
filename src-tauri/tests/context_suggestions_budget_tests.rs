// Exercises the Context Suggestions Budget backend feature through its command contracts and service tests.
/// Includes command-contract tests for Automatic Context Suggestions.
#[path = "command_contracts/automatic-context-suggestions_contract.rs"]
mod automatic_context_suggestions_contract;

/// Includes service-level tests for Automatic Context Suggestions.
#[path = "context/automatic-context-suggestions_service.rs"]
mod automatic_context_suggestions_service;

/// Includes command-contract tests for Context Budget Awareness.
#[path = "command_contracts/context-budget-awareness_contract.rs"]
mod context_budget_awareness_contract;

/// Includes service-level tests for Context Budget Awareness.
#[path = "context/context-budget-awareness_service.rs"]
mod context_budget_awareness_service;
