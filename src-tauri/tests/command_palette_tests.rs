// Exercises the Command Palette backend feature through its command contracts and service tests.
/// Includes command-contract tests for Command Palette.
#[path = "command_contracts/command_palette_contract.rs"]
mod command_palette_contract;

/// Includes service-level tests for Command Palette.
#[path = "app_shell/command_palette_service.rs"]
mod command_palette_service;
