// Exercises the Model Capability Detection backend feature through its command contracts and service tests.
/// Includes command-contract tests for Model Capability Detection.
#[path = "command_contracts/model_capability_detection_contract.rs"]
mod model_capability_detection_contract;

/// Includes parser recovery tests for Model Capability Detection.
#[path = "ai_harness/model_capability_detection_parser.rs"]
mod model_capability_detection_parser;

/// Includes service-level tests for Model Capability Detection.
#[path = "ai_harness/model_capability_detection_service.rs"]
mod model_capability_detection_service;
