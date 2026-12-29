// Implements AI harness behavior for Mod. Model output is parsed, repaired, traced, or staged
// so author content is never silently overwritten.
pub mod assistant_chat;
/// Restrict advice about a selection to a reviewed excerpt of its author-owned draft.
mod ask_selection;
/// Groups assistant rewrite decomposition backend code under the Mod module.
pub mod assistant_rewrite_decomposition;
/// Groups context assembly backend code under the Mod module.
pub mod context_assembly;
/// Keeps resolved credentials private to the Rust transport.
pub mod credentials;
/// Groups context selection transparency backend code under the Mod module.
pub mod context_selection_transparency;
/// Groups document sections backend code under the Mod module.
pub mod document_sections;
/// Enforce single-use author permission across asynchronous workflows.
pub mod disclosure;
/// Freeze scoped bodies and rank versioned passages for all provider workflows.
mod memory_scope;
/// Shared whole-source checks for dated manuscript evidence.
pub(crate) mod scene_scope;
/// Preserve chapter coordinates while ranking isolated permitted scenes.
pub(crate) mod scene_excerpts;
/// Shared admission clock and attempt provider.
pub mod execution;
/// Operation ownership, deadlines and cancellation.
pub mod operations;
/// Incremental decoding and terminal completion evidence.
pub mod stream_decoder;
/// Stable request identities for replay and continuation.
pub mod request_identity;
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
/// Reviewed cursor insertion, including blank manuscripts.
pub mod continue_writing;
/// Groups structured responses backend code under the Mod module.
pub mod structured_responses;
/// Groups template loader backend code under the Mod module.
pub mod template_loader;
/// Groups text edit backend code under the Mod module.
pub mod text_edit;
/// Groups trace writer backend code under the Mod module.
pub mod trace_writer;

/// Shared conservative token accounting for every rendered attempt.
pub mod budget;

/// Project-local, deliberately attached author guidance and manuscript examples.
pub mod writing_guides;
