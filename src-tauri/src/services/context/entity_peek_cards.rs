// Implements context-selection behavior for Entity peek cards. These services decide which
// project documents are included while keeping selection traceable.
use crate::models::context_entity_peek_cards::{
    EntityPeekCard, EntityPeekCardResponse, EntityPeekFact, ReadEntityPeekCardRequest,
};
use crate::models::world_fact::WorldFact;
use crate::models::world_store_edit_world_entries::ReadWorldEntryRequest;
use crate::services::world_store::create_world_categories::read_world_categories;
use crate::services::world_store::edit_world_entries::read_world_entry;

/// Implements the read entity peek card operation for Entity peek cards.
pub fn read_entity_peek_card(
    request: ReadEntityPeekCardRequest,
) -> Result<EntityPeekCardResponse, String> {
    let details = read_world_entry(ReadWorldEntryRequest {
        project_path: request.project_path.clone(),
        entry_id: request.entry_id,
    })?;
    let categories = read_world_categories(&request.project_path)?;
    let category = categories.iter().find(|candidate| candidate.id == details.entry.category_id);
    let facts = peek_facts(details.facts, request.view_year);
    let active_fact_count = facts.iter().filter(|fact| fact.active).count();
    let current_state = if let Some(year) = request.view_year {
        if active_fact_count > 0 {
            format!("{active_fact_count} active fact{} for year {year}", plural(active_fact_count))
        } else {
            format!("No inferred state for year {year}")
        }
    } else {
        details.entry.status.clone()
    };
    let entry = details.entry;
    let category_id = entry.category_id.clone();

    Ok(EntityPeekCardResponse {
        card: EntityPeekCard {
            entry_id: entry.id,
            name: entry.name,
            category_id,
            category_name: category
                .map(|category| category.name.clone())
                .unwrap_or_else(|| "World entry".to_string()),
            category_icon: category
                .map(|category| category.icon_key.clone())
                .unwrap_or_else(|| "doc".to_string()),
            category_accent: category
                .map(|category| category.accent_color.clone())
                .unwrap_or_else(|| "#d8a76f".to_string()),
            status: entry.status,
            summary: entry.summary,
            pinned: entry.pinned,
            current_state,
            facts,
            notes_excerpt: notes_excerpt(&details.notes),
        },
        workspace: details.workspace,
    })
}

/// Implements the peek facts operation for Entity peek cards.
fn peek_facts(mut facts: Vec<WorldFact>, view_year: Option<i32>) -> Vec<EntityPeekFact> {
    facts.retain(|fact| {
        let status = fact.status.trim().to_lowercase();
        status == "accepted" || status == "canon" || status == "proposed"
    });
    facts.sort_by(|left, right| {
        let left_active = fact_active(left, view_year);
        let right_active = fact_active(right, view_year);
        right_active
            .cmp(&left_active)
            .then_with(|| left.predicate.cmp(&right.predicate))
            .then_with(|| left.value.cmp(&right.value))
    });
    facts
        .into_iter()
        .take(6)
        .map(|fact| EntityPeekFact {
            active: fact_active(&fact, view_year),
            id: fact.id,
            predicate: fact.predicate,
            value: fact.value,
            source: fact.source,
            status: fact.status,
            valid_from: fact.valid_from,
            valid_to: fact.valid_to,
        })
        .collect()
}

/// Implements the fact active operation for Entity peek cards.
fn fact_active(fact: &WorldFact, view_year: Option<i32>) -> bool {
    let Some(year) = view_year else {
        return true;
    };
    let starts_before = fact.valid_from.map(|from| year >= from).unwrap_or(true);
    let ends_after = fact.valid_to.map(|to| year <= to).unwrap_or(true);
    starts_before && ends_after
}

/// Implements the notes excerpt operation for Entity peek cards.
fn notes_excerpt(notes: &str) -> String {
    let excerpt = notes
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.starts_with('#'))
        .unwrap_or("")
        .chars()
        .take(220)
        .collect::<String>();
    excerpt.trim().to_string()
}

/// Implements the plural operation for Entity peek cards.
fn plural(count: usize) -> &'static str {
    if count == 1 {
        ""
    } else {
        "s"
    }
}
