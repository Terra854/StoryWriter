//! Schema and relationship constraints shared by disk reads and all mutation paths.
use super::*;
use std::collections::{HashMap, HashSet};

/// A calendar date is local to the author. Neither time zones nor today's date
/// can change whether a recorded deadline is valid.
fn date(value: &Option<String>) -> bool {
    let Some(value) = value else { return true };
    let parts = value.as_bytes();
    if parts.len() != 10
        || parts[4] != b'-'
        || parts[7] != b'-'
        || parts.iter().enumerate().any(|(i, b)| !matches!(i, 4 | 7) && !b.is_ascii_digit())
    {
        return false;
    }
    let (Ok(year), Ok(month), Ok(day)) =
        (value[..4].parse::<i32>(), value[5..7].parse::<u8>(), value[8..].parse::<u8>())
    else {
        return false;
    };
    year > 0
        && time::Month::try_from(month)
            .is_ok_and(|m| time::Date::from_calendar_date(year, m, day).is_ok())
}

/// Names are single-line. Long-form text can retain paragraphs and tabs verbatim.
fn text(value: &str, max: usize, multiline: bool) -> bool {
    value.chars().count() <= max
        && !value
            .chars()
            .any(|c| c.is_control() && (!multiline || !matches!(c, '\r' | '\n' | '\t')))
}

/// The reader checks shape and ownership, without using old evidence to claim
/// a location is still current. Exact source checks happen during navigation.
fn source_ok(anchor: &EvidenceAnchor, project: &str) -> bool {
    anchor.source.project_id == project
        && !anchor.source.document_id.is_empty()
        && !anchor.field.is_empty()
        && !anchor.version.is_empty()
        && !anchor.quote.trim().is_empty()
        && anchor.end.checked_sub(anchor.start) == Some(anchor.quote.encode_utf16().count())
        && anchor.end - anchor.start <= 4000
}

impl Library {
    /// Always validate the complete prospective library. This catches a broken
    /// pass link or duplicate from another item in the same atomic import.
    pub(super) fn validate(&self) -> Result<(), String> {
        if self.items.len() > 5000 || self.passes.len() > 100 {
            return Err("Keep at most 5,000 editorial items and 100 passes per project.".into());
        }
        let mut passes = HashMap::new();
        let mut ids = HashSet::new();
        for pass in &self.passes {
            if Uuid::parse_str(&pass.id).is_err()
                || !ids.insert(&pass.id)
                || pass.story_id.is_empty()
                || pass.created_at.is_empty()
                || pass.updated_at.is_empty()
                || !matches!(
                    pass.status.as_str(),
                    "planned" | "active" | "paused" | "complete" | "archived"
                )
                || pass.name.trim().is_empty()
                || !text(&pass.name, 200, false)
                || pass.kind.trim().is_empty()
                || !text(&pass.kind, 100, false)
                || !text(&pass.description, 16_000, true)
                || !date(&pass.due_date)
            {
                return Err("Check the pass name, type, status and due date.".into());
            }
            passes.insert(&pass.id, &pass.story_id);
        }
        let mut origins = HashSet::new();
        for i in &self.items {
            if Uuid::parse_str(&i.id).is_err()
                || !ids.insert(&i.id)
                || i.story_id.is_empty()
                || i.document_id.as_ref().is_some_and(|id| id.trim().is_empty())
                || i.created_at.is_empty()
                || i.updated_at.is_empty()
                || !matches!(
                    i.status.as_str(),
                    "open"
                        | "in_progress"
                        | "resolved"
                        | "dismissed"
                        | "done"
                        | "deferred"
                        | "reopened"
                )
                || !matches!(i.priority.as_str(), "low" | "normal" | "high")
                || !matches!(i.kind.as_str(), "task" | "annotation" | "feedback")
                || i.kind == "annotation"
                    && (i.anchor.is_none()
                        || !matches!(
                            i.annotation_type.as_deref(),
                            Some("highlight" | "bookmark" | "note" | "comment")
                        ))
                || i.kind != "annotation" && i.annotation_type.is_some()
                || (i.kind == "feedback") != (i.origin == "feedback")
                || i.origin.trim().is_empty()
                || !text(&i.origin, 100, false)
                || !text(&i.title, 200, false)
                || i.title.trim().is_empty()
                || !text(&i.body, 16_000, true)
                || !text(&i.category, 100, false)
                || !text(&i.reviewer, 200, false)
                || !text(&i.provenance, 1000, true)
                || i.source_date.as_ref().is_some_and(|date| !text(date, 100, false))
                || i.source_quote.encode_utf16().count() > 4000
                || !date(&i.due_date)
            {
                return Err("Check the editorial item's type, text, status and due date.".into());
            }
            if let Some(id) = &i.pass_id {
                if passes.get(id).copied() != Some(&i.story_id) {
                    return Err("Choose a pass belonging to this story.".into());
                }
            }
            if let Some(key) = &i.origin_key {
                if key.trim().is_empty() || !text(key, 512, false) {
                    return Err(INVALID.into());
                }
                if !origins.insert((&i.story_id, &i.document_id, &i.origin, key)) {
                    return Err("Duplicate source. This item is already in the notebook.".into());
                }
            } else if i.origin != "author" {
                return Err("The original source key is required.".into());
            }
            if let Some(anchor) = &i.anchor {
                if !source_ok(anchor, &self.project_id)
                    || anchor.source.kind != "manuscript"
                    || anchor.field != "body"
                    || anchor.source.story_id.as_ref() != Some(&i.story_id)
                    || i.document_id.as_ref() != Some(&anchor.source.document_id)
                {
                    return Err(INVALID.into());
                }
            }
            if i.evidence.len() > 32
                || i.dependencies.len() > 128
                || i.evidence.iter().any(|a| !source_ok(a, &self.project_id))
                || i.dependencies.iter().any(|d| {
                    d.source.project_id != self.project_id
                        || d.version.is_empty()
                        || d.field.is_empty()
                })
            {
                return Err("Check the original evidence and its project.".into());
            }
        }
        Ok(())
    }
}
