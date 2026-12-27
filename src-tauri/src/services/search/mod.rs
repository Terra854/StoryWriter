// Implements project search behavior for Mod. Search data is derived from project files and
// can be rebuilt when content changes.
pub mod index;
pub mod retrieval;
mod cache;
pub mod memory;

#[cfg(test)]
mod memory_tests;
