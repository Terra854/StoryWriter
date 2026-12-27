// Implements manuscript and document-store behavior for Mod. Service functions own validation
// and workspace updates behind thin Tauri commands.
pub mod activity_bar_modes;
/// Groups chapter organization backend code under the Mod module.
pub mod chapter_organization;
/// Groups close project safely backend code under the Mod module.
pub mod close_project_safely;
/// Groups create chapters backend code under the Mod module.
pub mod create_chapters;
/// Groups create stories backend code under the Mod module.
pub mod create_stories;
/// Groups delete documents backend code under the Mod module.
pub mod delete_documents;
/// Groups delete stories backend code under the Mod module.
pub mod delete_stories;
/// Keep failed-save drafts outside project exports and model diagnostics.
pub mod draft_recovery;
/// Groups edit manuscript text backend code under the Mod module.
pub mod edit_manuscript_text;
/// Groups focus mode backend code under the Mod module.
pub mod focus_mode;
/// Groups multiple document tabs backend code under the Mod module.
pub mod multiple_document_tabs;
/// Groups outline navigation backend code under the Mod module.
pub mod outline_navigation;
/// Shared author scene boundaries and landmark offsets.
pub mod scene_boundaries;
/// Groups project tree navigation backend code under the Mod module.
pub mod project_tree_navigation;
/// Groups responsive workspace panels backend code under the Mod module.
pub mod responsive_workspace_panels;
/// Check reserved manuscript, story and world identities during allocation.
pub mod retired;
/// Recover interrupted removal and restore verified deleted sources.
pub mod trash;
/// Groups save and save all backend code under the Mod module.
pub mod save_and_save_all;
/// Groups story metadata backend code under the Mod module.
pub mod story_metadata;
/// Structural operations share lossless metadata updates and exclusive path checks.
pub(crate) mod structural;
/// Groups unsaved change indicators backend code under the Mod module.
pub mod unsaved_change_indicators;
/// Groups word and scene counts backend code under the Mod module.
pub mod word_and_scene_counts;

/// Offline story outline and reviewed structural edits.
pub mod scenes;
/// Local planning records and their quotation evidence.
pub(crate) mod scene_records;
/// Checked groups for scene changes and their inverses.
pub mod scene_history;
/// Source-preserving scene transformations.
pub(crate) mod scene_edits;
