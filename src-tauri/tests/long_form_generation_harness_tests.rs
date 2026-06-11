// Exercises the Long Form Generation Harness backend feature through its command contracts and service tests.
/// Includes command-contract tests for Long Form Generation Harness.
#[path = "command_contracts/long-form-generation-harness_contract.rs"]
mod long_form_generation_harness_contract;

/// Includes service-level tests for Long Form Generation Harness.
#[path = "stress_runner/long-form-generation-harness_service.rs"]
mod long_form_generation_harness_service;

/// Includes CLI entrypoint tests for Long Form Generation Harness.
#[path = "stress_runner/long-form-generation-harness_cli.rs"]
mod long_form_generation_harness_cli;

/// Includes performance guard tests for Stress.
#[path = "stress_runner/stress_perf.rs"]
mod stress_perf;
