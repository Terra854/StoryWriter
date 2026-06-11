// Exercises the Harness Observability backend feature through its command contracts and service tests.
/// Includes command-contract tests for Harness Observability.
#[path = "command_contracts/harness-observability_contract.rs"]
mod harness_observability_contract;

/// Includes service-level tests for Harness Observability.
#[path = "stress_runner/harness-observability_service.rs"]
mod harness_observability_service;

/// Includes CLI entrypoint tests for Harness Observability.
#[path = "stress_runner/harness-observability_cli.rs"]
mod harness_observability_cli;
