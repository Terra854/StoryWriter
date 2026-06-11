// Exercises the Accessibility backend feature through its command contracts and service tests.
/// Includes command-contract tests for Accessibility Basics.
#[path = "command_contracts/accessibility-basics_contract.rs"]
mod accessibility_contract;
/// Includes service-level tests for Accessibility Basics.
#[path = "accessibility/accessibility-basics_service.rs"]
mod accessibility_service;
