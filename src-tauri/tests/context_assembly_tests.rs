// Exercises the Context Assembly backend feature through its command contracts and service tests.
/// Includes command-contract tests for Context Assembly From Worldbuilding.
#[path = "command_contracts/context_assembly_from_worldbuilding_contract.rs"]
mod context_assembly_from_worldbuilding_contract;

/// Includes service-level tests for Context Assembly From Worldbuilding.
#[path = "ai_harness/context_assembly_from_worldbuilding_service.rs"]
mod context_assembly_from_worldbuilding_service;

/// Includes parser recovery tests for Context Assembly From Worldbuilding.
#[path = "ai_harness/context_assembly_from_worldbuilding_parser.rs"]
mod context_assembly_from_worldbuilding_parser;

/// Includes command-contract tests for Context Selection Transparency.
#[path = "command_contracts/context_selection_transparency_contract.rs"]
mod context_selection_transparency_contract;

/// Includes service-level tests for Context Selection Transparency.
#[path = "ai_harness/context_selection_transparency_service.rs"]
mod context_selection_transparency_service;

/// Includes parser recovery tests for Context Selection Transparency.
#[path = "ai_harness/context_selection_transparency_parser.rs"]
mod context_selection_transparency_parser;

/// Includes performance guard tests for Context Assembly.
#[path = "context/context_assembly_perf.rs"]
mod context_assembly_perf;

/// Budget class boundaries, pins and rendered conversation costs.
#[path = "ai_harness/budget_boundaries.rs"]
mod budget_boundaries;
