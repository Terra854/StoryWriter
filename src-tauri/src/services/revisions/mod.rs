// Implements revision tracking for Mod. Revision records preserve preview, restore, and
// attribution data around user-approved changes.
pub mod change_attribution;
/// Groups revision history backend code under the Mod module.
pub mod revision_history;
#[cfg(test)]
mod integrity_tests;
/// Groups snapshot store backend code under the Mod module.
pub mod snapshot_store;
