// Exercises the Continuity Audit backend feature through its command contracts and service tests.
/// Includes command-contract tests for Continuity Audit.
#[path = "command_contracts/continuity_audit_contract.rs"]
mod continuity_audit_contract;

/// Includes command-contract tests for Large Task Decomposition.
#[path = "command_contracts/large_task_decomposition_contract.rs"]
mod large_task_decomposition_contract;

/// Includes service-level tests for Continuity Audit.
#[path = "continuity/continuity_audit_service.rs"]
mod continuity_audit_service;

/// Includes parser recovery tests for Continuity Audit.
#[path = "ai_harness/continuity_audit_parser.rs"]
mod continuity_audit_parser;

/// Includes service-level tests for Large Task Decomposition Routing.
#[path = "ai_harness/large_task_decomposition_routing_service.rs"]
mod large_task_decomposition_routing_service;
