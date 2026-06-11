// Exercises the Toasts And Feedback backend feature through its command contracts and service tests.
/// Includes command-contract tests for Toasts And Feedback.
#[path = "command_contracts/toasts-and-feedback_contract.rs"]
mod toasts_and_feedback_contract;

/// Includes service-level tests for Toasts And Feedback.
#[path = "app_shell/toasts-and-feedback_service.rs"]
mod toasts_and_feedback_service;
