// Exercises the Profile Routed Decomposition backend feature through its command contracts and service tests.
/// Includes service-level tests for Profile Routed Decomposition.
#[path = "stress_runner/profile_routed_decomposition_service.rs"]
mod profile_routed_decomposition_service;

/// Includes command-contract tests for Profile Routed Harness Decomposition.
#[path = "command_contracts/profile_routed_harness_decomposition_contract.rs"]
mod profile_routed_harness_decomposition_contract;

/// Includes parser recovery tests for Profile Routed Harness Decomposition.
#[path = "ai_harness/profile_routed_harness_decomposition_parser.rs"]
mod profile_routed_harness_decomposition_parser;

/// Replay full workflow decisions against a simulated service without an endpoint.
#[path = "ai_harness/workflow_provider_parity.rs"]
mod workflow_provider_parity;
