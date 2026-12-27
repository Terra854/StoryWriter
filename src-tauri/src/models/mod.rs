// Defines serialized Rust models for Mod. These serde types are part of the JSON boundary
// between TypeScript, project files, and backend services.
pub mod accessibility;
/// Project-qualified sources, scene filters and versioned passage references.
pub mod story_memory;
/// Versioned diagnostic identities and accounting records.
pub mod harness_execution;
/// Groups ai conversation backend code under the Mod module.
pub mod ai_conversation;
/// Groups ai harness assistant chat backend code under the Mod module.
pub mod ai_harness_assistant_chat;
/// Groups ai harness context assembly backend code under the Mod module.
pub mod ai_harness_context_assembly;
/// Groups ai harness context selection transparency backend code under the Mod module.
pub mod ai_harness_context_selection_transparency;
/// Groups ai harness instruction packs backend code under the Mod module.
pub mod ai_harness_instruction_packs;
/// Groups ai harness model capability detection backend code under the Mod module.
pub mod ai_harness_model_capability_detection;
/// Groups ai harness model connection profiles backend code under the Mod module.
pub mod ai_harness_model_connection_profiles;
/// Groups ai harness selection edit backend code under the Mod module.
pub mod ai_harness_selection_edit;
/// Groups ai harness structured responses backend code under the Mod module.
pub mod ai_harness_structured_responses;
/// Groups app shell command palette backend code under the Mod module.
pub mod app_shell_command_palette;
/// Groups app shell feedback backend code under the Mod module.
pub mod app_shell_feedback;
/// Groups app shell keyboard shortcuts backend code under the Mod module.
pub mod app_shell_keyboard_shortcuts;
/// Groups app shell platform neutral title bar backend code under the Mod module.
pub mod app_shell_platform_neutral_title_bar;
/// Groups app shell project title and breadcrumbs backend code under the Mod module.
pub mod app_shell_project_title_and_breadcrumbs;
/// Groups app shell working menu bar backend code under the Mod module.
pub mod app_shell_working_menu_bar;
/// Groups command backend code under the Mod module.
pub mod command;
/// Groups context backend code under the Mod module.
pub mod context;
/// Groups context automatic suggestions backend code under the Mod module.
pub mod context_automatic_suggestions;
/// Groups context budget awareness backend code under the Mod module.
pub mod context_budget_awareness;
/// Groups context entity peek cards backend code under the Mod module.
pub mod context_entity_peek_cards;
/// Groups context inline entity links backend code under the Mod module.
pub mod context_inline_entity_links;
/// Groups context pin context entries backend code under the Mod module.
pub mod context_pin_context_entries;
/// Groups continuity audit backend code under the Mod module.
pub mod continuity_audit;
/// Groups continuity inline warnings backend code under the Mod module.
pub mod continuity_inline_warnings;
/// Groups continuity issue backend code under the Mod module.
pub mod continuity_issue;
/// Groups continuity issue state backend code under the Mod module.
pub mod continuity_issue_state;
/// Groups document store activity bar modes backend code under the Mod module.
pub mod document_store_activity_bar_modes;
/// Groups document store chapter organization backend code under the Mod module.
pub mod document_store_chapter_organization;
/// Groups document store close project safely backend code under the Mod module.
pub mod document_store_close_project_safely;
/// Groups document store create chapters backend code under the Mod module.
pub mod document_store_create_chapters;
/// Groups document store create stories backend code under the Mod module.
pub mod document_store_create_stories;
/// Groups document store delete documents backend code under the Mod module.
pub mod document_store_delete_documents;
/// Groups document store delete stories backend code under the Mod module.
pub mod document_store_delete_stories;
/// Groups document store edit manuscript text backend code under the Mod module.
pub mod document_store_edit_manuscript_text;
/// Groups document store focus mode backend code under the Mod module.
pub mod document_store_focus_mode;
/// Groups document store multiple document tabs backend code under the Mod module.
pub mod document_store_multiple_document_tabs;
/// Groups document store outline navigation backend code under the Mod module.
pub mod document_store_outline_navigation;
/// Groups document store project tree navigation backend code under the Mod module.
pub mod document_store_project_tree_navigation;
/// Groups document store responsive workspace panels backend code under the Mod module.
pub mod document_store_responsive_workspace_panels;
/// Groups document store save and save all backend code under the Mod module.
pub mod document_store_save_and_save_all;
/// Groups document store story metadata backend code under the Mod module.
pub mod document_store_story_metadata;
/// Groups document store unsaved change indicators backend code under the Mod module.
pub mod document_store_unsaved_change_indicators;
/// Groups document store word and scene counts backend code under the Mod module.
pub mod document_store_word_and_scene_counts;
/// Groups document tab backend code under the Mod module.
pub mod document_tab;
/// Groups entity link backend code under the Mod module.
pub mod entity_link;
/// Groups entry backend code under the Mod module.
pub mod entry;
/// Groups error backend code under the Mod module.
pub mod error;
/// Groups fact backend code under the Mod module.
pub mod fact;
/// Groups harness backend code under the Mod module.
pub mod harness;
/// Groups import export backend code under the Mod module.
pub mod import_export;
/// Groups instruction template backend code under the Mod module.
pub mod instruction_template;
/// Groups manuscript document backend code under the Mod module.
pub mod manuscript_document;
/// Groups model profile backend code under the Mod module.
pub mod model_profile;
/// Groups progress backend code under the Mod module.
pub mod progress;
/// Groups project backend code under the Mod module.
pub mod project;
/// Groups project manifest backend code under the Mod module.
pub mod project_manifest;
/// Groups project store continue recent work backend code under the Mod module.
pub mod project_store_continue_recent_work;
/// Groups project store create a project backend code under the Mod module.
pub mod project_store_create_a_project;
/// Groups project store manage recent projects backend code under the Mod module.
pub mod project_store_manage_recent_projects;
/// Groups project store open existing project backend code under the Mod module.
pub mod project_store_open_existing_project;
/// Groups project store start from home backend code under the Mod module.
pub mod project_store_start_from_home;
/// Groups project workspace backend code under the Mod module.
pub mod project_workspace;
/// Groups proposed action backend code under the Mod module.
pub mod proposed_action;
/// Groups quality backend code under the Mod module.
pub mod quality;
/// Groups revision backend code under the Mod module.
pub mod revision;
/// Groups revision attribution backend code under the Mod module.
pub mod revision_attribution;
/// Groups safety backend code under the Mod module.
pub mod safety;
/// Groups search result backend code under the Mod module.
pub mod search_result;
/// Groups settings backend code under the Mod module.
pub mod settings;
/// Groups story backend code under the Mod module.
pub mod story;
/// Groups stress runner batch backend code under the Mod module.
pub mod stress_runner_batch;
/// Groups stress runner context refinement backend code under the Mod module.
pub mod stress_runner_context_refinement;
/// Groups stress runner decomposition backend code under the Mod module.
pub mod stress_runner_decomposition;
/// Groups stress runner external agent backend code under the Mod module.
pub mod stress_runner_external_agent;
/// Groups stress runner harness observability backend code under the Mod module.
pub mod stress_runner_harness_observability;
/// Groups stress runner long form generation backend code under the Mod module.
pub mod stress_runner_long_form_generation;
/// Groups stress runner model neutral output contracts backend code under the Mod module.
pub mod stress_runner_model_neutral_output_contracts;
/// Groups stress runner prompt library backend code under the Mod module.
pub mod stress_runner_prompt_library;
/// Groups stress runner story quality backend code under the Mod module.
pub mod stress_runner_story_quality;
/// Groups stress runner tool action parsing backend code under the Mod module.
pub mod stress_runner_tool_action_parsing;
/// Groups structured response backend code under the Mod module.
pub mod structured_response;
/// Groups timeline backend code under the Mod module.
pub mod timeline;
/// Groups user preference backend code under the Mod module.
pub mod user_preference;
/// Groups world category backend code under the Mod module.
pub mod world_category;
/// Groups world entry backend code under the Mod module.
pub mod world_entry;
/// Groups world fact backend code under the Mod module.
pub mod world_fact;
/// Groups world store calendar configuration backend code under the Mod module.
pub mod world_store_calendar_configuration;
/// Groups world store create world categories backend code under the Mod module.
pub mod world_store_create_world_categories;
/// Groups world store create world entries backend code under the Mod module.
pub mod world_store_create_world_entries;
/// Groups world store delete world entries backend code under the Mod module.
pub mod world_store_delete_world_entries;
/// Groups world store edit world entries backend code under the Mod module.
pub mod world_store_edit_world_entries;
/// Groups world store time aware world state backend code under the Mod module.
pub mod world_store_time_aware_world_state;
/// Groups world store timeline events backend code under the Mod module.
pub mod world_store_timeline_events;
