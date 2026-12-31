// Implements local project-file behavior for Mod. This layer preserves project Markdown, JSON,
// and JSONL files as the source of truth.
pub mod atomic_write;
/// Resolve durable native settings, private drafts and explicit isolated overrides.
pub(crate) mod app_data;
/// Verified independent copies and isolated rescue for interrupted project saves.
pub mod backup;
/// Groups cache backend code under the Mod module.
pub mod cache;
/// Groups continue recent work backend code under the Mod module.
pub mod continue_recent_work;
/// Groups create a project backend code under the Mod module.
pub mod create_a_project;
/// Groups json store backend code under the Mod module.
pub mod json_store;
/// Groups jsonl store backend code under the Mod module.
pub mod jsonl_store;
/// Groups layout validator backend code under the Mod module.
pub mod layout_validator;
/// Groups manage recent projects backend code under the Mod module.
pub mod manage_recent_projects;
/// Groups manifest repository backend code under the Mod module.
pub mod manifest_repository;
/// Groups markdown store backend code under the Mod module.
pub mod markdown_store;
/// Groups open existing project backend code under the Mod module.
pub mod open_existing_project;
/// Groups path safety backend code under the Mod module.
pub mod path_safety;
/// Groups project lifecycle backend code under the Mod module.
pub mod project_lifecycle;
/// Groups recent projects backend code under the Mod module.
pub mod recent_projects;
/// Groups workspace state backend code under the Mod module.
pub mod workspace_state;
