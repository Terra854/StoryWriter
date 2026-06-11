// Exercises the Model Connection Profiles backend feature through its command contracts and service tests.
/// Includes command-contract tests for Model Connection Profiles.
#[path = "command_contracts/model_connection_profiles_contract.rs"]
mod model_connection_profiles_contract;

/// Includes parser recovery tests for Model Connection Profiles.
#[path = "ai_harness/model_connection_profiles_parser.rs"]
mod model_connection_profiles_parser;

/// Includes service-level tests for Model Connection Profiles.
#[path = "ai_harness/model_connection_profiles_service.rs"]
mod model_connection_profiles_service;
