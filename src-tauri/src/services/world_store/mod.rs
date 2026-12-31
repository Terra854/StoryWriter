// Implements worldbuilding persistence and projections for Mod. World documents remain
// editable project files while derived views are rebuilt from them.
pub mod calendar_configuration;
/// Groups calendar configuration projection backend code under the Mod module.
pub mod calendar_configuration_projection;
/// Groups create world categories backend code under the Mod module.
pub mod create_world_categories;
/// Groups create world categories projection backend code under the Mod module.
pub mod create_world_categories_projection;
/// Groups create world entries backend code under the Mod module.
pub mod create_world_entries;
/// Groups create world entries projection backend code under the Mod module.
pub mod create_world_entries_projection;
/// Groups delete world entries backend code under the Mod module.
pub mod delete_world_entries;
/// Groups edit world entries backend code under the Mod module.
pub mod edit_world_entries;
/// Groups edit world entries projection backend code under the Mod module.
pub mod edit_world_entries_projection;
/// Validate authored knowledge, relationship targets and directed cause chains.
mod fact_context;
/// Shared authority and scene-time filters for all evidence consumers.
pub mod fact_policy;
/// Exact reviewed library snapshots for desktop mutations.
mod library_guard;
#[cfg(test)]
mod library_guard_tests;
#[cfg(test)]
mod memory_tests;
/// Groups time aware world state backend code under the Mod module.
pub mod time_aware_world_state;
/// Groups time aware world state projection backend code under the Mod module.
pub mod time_aware_world_state_projection;
/// Groups timeline events backend code under the Mod module.
pub mod timeline_events;
/// Groups timeline events projection backend code under the Mod module.
pub mod timeline_events_projection;
