// Exercises the Continue Recent Work backend feature through its command contracts and service tests.
/// Includes command-contract tests for Continue Recent Work.
#[path = "command_contracts/continue_recent_work_contract.rs"]
mod continue_recent_work_contract;

/// Includes service-level tests for Continue Recent Work.
#[path = "project_store/continue_recent_work_service.rs"]
mod continue_recent_work_service;
