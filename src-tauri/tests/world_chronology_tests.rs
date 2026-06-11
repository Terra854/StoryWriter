// Exercises the World Chronology backend feature through its command contracts and service tests.
/// Includes command-contract tests for Calendar Configuration.
#[path = "command_contracts/calendar-configuration_contract.rs"]
mod calendar_configuration_contract;

/// Includes service-level tests for Calendar Configuration.
#[path = "world_store/calendar-configuration_service.rs"]
mod calendar_configuration_service;

/// Includes command-contract tests for Timeline Events.
#[path = "command_contracts/timeline-events_contract.rs"]
mod timeline_events_contract;

/// Includes service-level tests for Timeline Events.
#[path = "world_store/timeline-events_service.rs"]
mod timeline_events_service;
