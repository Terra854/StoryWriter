//! Validate authored chronology without deriving a year or knowledge from narrative order.
use crate::models::timeline::TimelineEvent;
use std::collections::{HashMap, HashSet};

/// Follow each dependency chain once. An invalid graph is readable for diagnosis, never writable.
pub fn validate_chronology(events: &[TimelineEvent]) -> Result<(), String> {
    let mut links = HashMap::new();
    for event in events {
        let parent =
            event.relative_to_event_id.as_deref().map(str::trim).filter(|id| !id.is_empty());
        match event.date_mode.as_str() {
            "relative" if parent.is_none() => {
                return Err(format!("Event {} has a missing parent.", event.id))
            }
            "exact" if event.year.is_none() => {
                return Err("Exact timeline events require a year.".into())
            }
            "relative" | "exact" | "approximate" | "unknown" => {}
            _ => return Err(format!("Event {} has an unknown date mode.", event.id)),
        }
        if event.time_order.is_some_and(|position| position < 0 || event.date_mode != "exact") {
            return Err("Within-year order needs an exact year and a nonnegative position.".into());
        }
        if event.date_mode != "relative" && parent.is_some() {
            return Err(format!("Event {} has an unexpected parent.", event.id));
        }
        if event.id.trim().is_empty() || links.insert(event.id.as_str(), parent).is_some() {
            return Err("Duplicate or empty timeline event identity.".into());
        }
    }
    let mut visited = HashSet::new();
    for &start in links.keys() {
        let mut path = HashSet::new();
        let mut current = Some(start);
        while let Some(id) = current {
            if visited.contains(id) {
                break;
            }
            if !path.insert(id) {
                return Err(format!("Timeline cycle at {id}."));
            }
            current = *links.get(id).ok_or_else(|| {
                format!("Timeline dependency {id} is missing. Reassign dependent events first.")
            })?;
        }
        visited.extend(path);
    }
    Ok(())
}
