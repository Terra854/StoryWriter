// Implements backend service logic for Mod. Service modules own business rules so command
// handlers remain small and predictable.
pub mod command_palette;
/// Groups feedback backend code under the Mod module.
pub mod feedback;
/// Groups keyboard shortcuts backend code under the Mod module.
pub mod keyboard_shortcuts;
/// Groups project title backend code under the Mod module.
pub mod project_title;
/// Groups title bar backend code under the Mod module.
pub mod title_bar;
/// Groups working menu bar backend code under the Mod module.
pub mod working_menu_bar;
