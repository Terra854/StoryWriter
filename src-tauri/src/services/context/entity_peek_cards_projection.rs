// Implements context-selection behavior for Entity peek cards projection. These services
// decide which project documents are included while keeping selection traceable.
use crate::models::context_entity_peek_cards::EntityPeekCard;

/// Implements the entity peek card projection summary operation for Entity peek cards
/// projection.
pub fn entity_peek_card_projection_summary(card: &EntityPeekCard) -> String {
    let fact_count = card.facts.len();
    format!(
        "{} · {} · {} key fact{}",
        card.name,
        card.category_name,
        fact_count,
        if fact_count == 1 { "" } else { "s" }
    )
}
