// Implements stress-harness behavior for Mod. Runs write explicit artifacts and keep generated
// projects separate from normal author workflows.
pub mod batch;
/// Groups context refinement backend code under the Mod module.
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
/// Groups step store backend code under the Mod module.
pub mod step_store;
/// Groups story quality backend code under the Mod module.
pub mod story_quality;
/// Groups tool action parsing backend code under the Mod module.
pub mod tool_action_parsing;
