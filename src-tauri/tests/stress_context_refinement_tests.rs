// Exercises the Stress Context Refinement backend feature through its command contracts and service tests.
/// Includes CLI entrypoint tests for Context Combination Testing.
#[path = "stress_runner/context-combination-testing_cli.rs"]
mod context_combination_testing_cli;
/// Includes command-contract tests for Context Combination Testing.
#[path = "command_contracts/context-combination-testing_contract.rs"]
mod context_combination_testing_contract;
/// Includes service-level tests for Context Combination Testing.
#[path = "stress_runner/context-combination-testing_service.rs"]
mod context_combination_testing_service;
/// Includes CLI entrypoint tests for Multi Pass Refinement Runs.
#[path = "stress_runner/multi-pass-refinement-runs_cli.rs"]
mod multi_pass_refinement_runs_cli;
/// Includes command-contract tests for Multi Pass Refinement Runs.
#[path = "command_contracts/multi-pass-refinement-runs_contract.rs"]
mod multi_pass_refinement_runs_contract;
/// Includes service-level tests for Multi Pass Refinement Runs.
#[path = "stress_runner/multi-pass-refinement-runs_service.rs"]
mod multi_pass_refinement_runs_service;
