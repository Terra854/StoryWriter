// Exercises the External Agent Entry Points backend feature through its command contracts and service tests.
/// Includes command-contract tests for External Agent Test Entry Points.
#[path = "command_contracts/external-agent-test-entry-points_contract.rs"]
mod external_agent_test_entry_points_contract;

/// Includes service-level tests for External Agent Test Entry Points.
#[path = "stress_runner/external-agent-test-entry-points_service.rs"]
mod external_agent_test_entry_points_service;

/// Includes CLI entrypoint tests for External Agent Test Entry Points.
#[path = "stress_runner/external-agent-test-entry-points_cli.rs"]
mod external_agent_test_entry_points_cli;
