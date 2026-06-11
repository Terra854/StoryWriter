// Exercises the Time Aware World State backend feature through its command contracts and service tests.
/// Includes command-contract tests for Time Aware World State.
#[path = "command_contracts/time_aware_world_state_contract.rs"]
mod time_aware_world_state_contract;

/// Includes service-level tests for Time Aware World State.
#[path = "world_store/time_aware_world_state_service.rs"]
mod time_aware_world_state_service;
