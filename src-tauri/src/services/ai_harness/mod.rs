// Implements AI harness behavior for Mod. Model output is parsed, repaired, traced, or staged
// so author content is never silently overwritten.
pub mod assistant_chat;
/// Groups assistant rewrite decomposition backend code under the Mod module.
pub mod assistant_rewrite_decomposition;
/// Groups context assembly backend code under the Mod module.
pub mod context_assembly;
/// Groups context selection transparency backend code under the Mod module.
pub mod context_selection_transparency;
/// Groups document sections backend code under the Mod module.
pub mod document_sections;
/// Groups instruction packs backend code under the Mod module.
pub mod instruction_packs;
/// Groups large task routing backend code under the Mod module.
pub mod large_task_routing;
/// Groups model capability detection backend code under the Mod module.
pub mod model_capability_detection;
/// Groups model client backend code under the Mod module.
pub mod model_client;
/// Groups model connection profiles backend code under the Mod module.
pub mod model_connection_profiles;
/// Groups proposed actions backend code under the Mod module.
pub mod proposed_actions;
/// Groups response parser backend code under the Mod module.
pub mod response_parser;
/// Groups response recovery backend code under the Mod module.
pub mod response_recovery;
/// Groups selection edit backend code under the Mod module.
pub mod selection_edit;
/// Groups structured responses backend code under the Mod module.
pub mod structured_responses;
/// Groups template loader backend code under the Mod module.
pub mod template_loader;
/// Groups text edit backend code under the Mod module.
pub mod text_edit;
/// Groups trace writer backend code under the Mod module.
pub mod trace_writer;
