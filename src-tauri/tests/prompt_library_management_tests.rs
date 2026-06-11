// Exercises the Prompt Library Management backend feature through its command contracts and service tests.
/// Includes command-contract tests for Prompt Library Management.
#[path = "command_contracts/prompt-library-management_contract.rs"]
mod prompt_library_management_contract;

/// Includes service-level tests for Prompt Library Management.
#[path = "stress_runner/prompt-library-management_service.rs"]
mod prompt_library_management_service;

/// Includes CLI entrypoint tests for Prompt Library Management.
#[path = "stress_runner/prompt-library-management_cli.rs"]
mod prompt_library_management_cli;
