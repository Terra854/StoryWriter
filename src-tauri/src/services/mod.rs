// Implements backend service logic for Mod. Service modules own business rules so command
// handlers remain small and predictable.
pub mod accessibility;
/// Project-local annotations, tasks and revision passes.
pub mod editorial;
/// Review reader comments without importing manuscript text.
pub mod feedback;
/// Named snapshots of a saved manuscript and their comparison.
pub mod milestones;
/// Journal private narrative planning records.
pub mod planning;
/// Project bounded, story-qualified scene cards for planning.
pub mod storyboard;
/// Groups ai backend code under the Mod module.
pub mod ai;
/// Groups ai harness backend code under the Mod module.
pub mod ai_harness;
/// Groups app shell backend code under the Mod module.
pub mod app_shell;
/// Groups context backend code under the Mod module.
pub mod context;
/// Groups continuity backend code under the Mod module.
pub mod continuity;
/// Groups db backend code under the Mod module.
pub mod db;
/// Groups diff backend code under the Mod module.
pub mod diff;
/// Groups document store backend code under the Mod module.
pub mod document_store;
/// Groups file backend code under the Mod module.
pub mod file;
/// Groups import export backend code under the Mod module.
pub mod import_export;
/// Groups markdown projection backend code under the Mod module.
pub mod markdown_projection;
/// Groups project store backend code under the Mod module.
pub mod project_store;
/// Groups revisions backend code under the Mod module.
pub mod revisions;
/// Groups safety backend code under the Mod module.
pub mod safety;
/// Groups search backend code under the Mod module.
pub mod search;
/// Groups settings backend code under the Mod module.
pub mod settings;
/// Groups stress runner backend code under the Mod module.
pub mod stress_runner;
/// Groups summarization backend code under the Mod module.
pub mod summarization;
/// Validates the event dependency graph before applying timeline changes.
pub mod timeline;
/// Groups world store backend code under the Mod module.
pub mod world_store;
