// Defines Rust backend wiring for Mod.
pub mod context_refinement;
/// Groups external agent backend code under the Mod module.
pub mod external_agent;
/// Groups harness observability backend code under the Mod module.
pub mod harness_observability;
/// Groups long form generation backend code under the Mod module.
pub mod long_form_generation;
/// Groups model neutral output contracts backend code under the Mod module.
pub mod model_neutral_output_contracts;
/// Groups prompt library backend code under the Mod module.
pub mod prompt_library;
/// Groups story quality backend code under the Mod module.
pub mod story_quality;
/// Groups stress batch backend code under the Mod module.
pub mod stress_batch;
/// Groups tool action parsing backend code under the Mod module.
pub mod tool_action_parsing;
