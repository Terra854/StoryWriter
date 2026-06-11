// Exercises the Model Neutral Output Contracts backend feature through its command contracts and service tests.
/// Includes command-contract tests for Model Neutral Output Contracts.
#[path = "command_contracts/model-neutral-output-contracts_contract.rs"]
mod model_neutral_output_contracts_contract;

/// Includes command-contract tests for Model Neutral Output Contracts.
#[path = "stress_runner/model-neutral-output-contracts_service.rs"]
mod model_neutral_output_contracts_service;

/// Includes command-contract tests for Model Neutral Output Contracts.
#[path = "stress_runner/model-neutral-output-contracts_cli.rs"]
mod model_neutral_output_contracts_cli;
