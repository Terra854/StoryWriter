// Implements project search behavior for Mod. Search data is derived from project files and
// can be rebuilt when content changes.
pub mod index;
pub mod retrieval;
/// Optional local passage encoder. Only explicit meaning-based searches load weights.
pub(crate) mod semantic;
mod cache;
pub mod memory;

#[cfg(test)]
mod memory_tests;

#[cfg(test)]
mod ordered_scene_tests;
