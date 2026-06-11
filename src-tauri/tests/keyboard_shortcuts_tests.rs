// Exercises the Keyboard Shortcuts backend feature through its command contracts and service tests.
/// Includes command-contract tests for Keyboard Shortcuts.
#[path = "command_contracts/keyboard-shortcuts_contract.rs"]
mod keyboard_shortcuts_contract;

/// Includes service-level tests for Keyboard Shortcuts.
#[path = "app_shell/keyboard-shortcuts_service.rs"]
mod keyboard_shortcuts_service;
