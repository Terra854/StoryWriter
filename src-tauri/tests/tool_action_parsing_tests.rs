// Exercises the Tool Action Parsing backend feature through its command contracts and service tests.
/// Includes command-contract tests for Tool Action Parsing.
#[path = "command_contracts/tool-action-parsing_contract.rs"]
mod tool_action_parsing_contract;

/// Includes service-level tests for Tool Action Parsing.
#[path = "stress_runner/tool-action-parsing_service.rs"]
mod tool_action_parsing_service;

/// Includes CLI entrypoint tests for Tool Action Parsing.
#[path = "stress_runner/tool-action-parsing_cli.rs"]
mod tool_action_parsing_cli;
