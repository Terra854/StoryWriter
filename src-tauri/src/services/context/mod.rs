// Implements context-selection behavior for Mod. These services decide which project documents
// are included while keeping selection traceable.
pub mod automatic_suggestions;
/// Groups automatic suggestions projection backend code under the Mod module.
pub mod automatic_suggestions_projection;
/// Groups budget awareness backend code under the Mod module.
pub mod budget_awareness;
/// Groups budget awareness projection backend code under the Mod module.
pub mod budget_awareness_projection;
/// Groups entity peek cards backend code under the Mod module.
pub mod entity_peek_cards;
/// Groups entity peek cards projection backend code under the Mod module.
pub mod entity_peek_cards_projection;
/// Groups inline entity links backend code under the Mod module.
pub mod inline_entity_links;
/// Groups inline entity links projection backend code under the Mod module.
pub mod inline_entity_links_projection;
/// Groups pin context entries backend code under the Mod module.
pub mod pin_context_entries;
/// Groups pin context entries projection backend code under the Mod module.
pub mod pin_context_entries_projection;
/// Groups priority backend code under the Mod module.
pub mod priority;
