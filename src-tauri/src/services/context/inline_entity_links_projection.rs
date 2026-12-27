// Implements context-selection behavior for Inline entity links projection. These services
// decide which project documents are included while keeping selection traceable.
use crate::models::entity_link::EntityLink;

/// Carries Inline Entity Link Projection data across the Inline entity links projection
/// backend boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlineEntityLinkProjection {
    pub link_id: String,
    pub entry_id: String,
    pub text: String,
    pub range_start: usize,
    pub range_end: usize,
}

/// Implements the project inline entity links operation for Inline entity links projection.
pub fn project_inline_entity_links(links: &[EntityLink]) -> Vec<InlineEntityLinkProjection> {
    links
        .iter()
        .filter(|link| link.status == "verified")
        .map(|link| InlineEntityLinkProjection {
            link_id: link.id.clone(),
            entry_id: link.entry_id.clone(),
            text: link.text.clone(),
            range_start: link.range_start,
            range_end: link.range_end,
        })
        .collect()
}
