// Implements backend service logic for Mod. Service modules own business rules so command
// handlers remain small and predictable.
pub mod confirm_destructive_actions;
/// Groups empty states backend code under the Mod module.
pub mod empty_states;
/// Groups error recovery backend code under the Mod module.
pub mod error_recovery;
