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
    let facts =
        peek_facts(std::path::Path::new(&request.project_path), details.facts, request.view_year);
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
fn peek_facts(
    root: &std::path::Path,
    facts: Vec<WorldFact>,
    view_year: Option<i32>,
) -> Vec<EntityPeekFact> {
    let scene = view_year.map(|year| crate::models::story_memory::ScenePolicy {
        mode: "scene".into(),
        cutoff: Some(year),
        cutoff_order: None,
        viewpoint_id: None,
    });
    let states = crate::services::world_store::fact_policy::classify_project_facts(
        root,
        &facts,
        scene.as_ref(),
    );
    let mut shown: Vec<_> = facts
        .into_iter()
        .zip(states)
        .filter(|(fact, s)| {
            // A dated peek has no viewpoint. Hide restricted records even when a
            // dispute or a date rule has already marked the fact inactive.
            !matches!(
                s.classification.as_str(),
                "invalid" | "deprecated" | "rejected" | "not_known"
            ) && (view_year.is_none()
                || crate::services::world_store::fact_policy::story_context(fact)
                    .is_ok_and(|context| context.known_by.is_empty()))
        })
        .map(|(fact, s)| EntityPeekFact {
            active: s.eligible,
            id: fact.id,
            predicate: fact.predicate,
            value: fact.value,
            source: fact.source,
            status: s.classification,
            valid_from: fact.valid_from,
            valid_to: fact.valid_to,
        })
        .collect();
    shown.sort_by(|a, b| {
        b.active
            .cmp(&a.active)
            .then_with(|| a.predicate.cmp(&b.predicate))
            .then_with(|| a.value.cmp(&b.value))
    });
    shown.truncate(6);
    shown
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
