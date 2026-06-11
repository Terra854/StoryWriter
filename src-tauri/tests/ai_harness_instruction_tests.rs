// Exercises the AI Harness Instruction backend feature through its command contracts and service tests.
/// Includes command-contract tests for Instruction Packs.
#[path = "command_contracts/instruction_packs_contract.rs"]
mod instruction_packs_contract;

/// Includes command-contract tests for Response Recovery.
#[path = "command_contracts/response_recovery_contract.rs"]
mod response_recovery_contract;

/// Includes command-contract tests for Structured Responses.
#[path = "command_contracts/structured_responses_contract.rs"]
mod structured_responses_contract;

/// Includes service-level tests for Instruction Packs.
#[path = "ai_harness/instruction_packs_service.rs"]
mod instruction_packs_service;

/// Includes parser recovery tests for Response Recovery.
#[path = "ai_harness/response_recovery_parser.rs"]
mod response_recovery_parser;

/// Includes service-level tests for Response Recovery.
#[path = "ai_harness/response_recovery_service.rs"]
mod response_recovery_service;

/// Includes parser recovery tests for Structured Responses.
#[path = "ai_harness/structured_responses_parser.rs"]
mod structured_responses_parser;

/// Includes service-level tests for Structured Responses.
#[path = "ai_harness/structured_responses_service.rs"]
mod structured_responses_service;
