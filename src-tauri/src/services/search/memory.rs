//! Source-scoped offline search and revalidation. Every query projects only the selected owners.
use super::{
    cache::{PassageCache, Projection},
    retrieval::{fold, matches_folded, read_owned_text},
};
use crate::models::{
    search_result::*,
    story_memory::{check_anchor, make_anchor, source_version, SourceKey},
};
use crate::services::{
    ai_harness::operations::checkpoint, project_store::project_lifecycle::read_workspace,
    world_store::fact_policy,
};
use std::{collections::HashSet, path::Path};

/// One field in the current snapshot. Never insert open editor data into the disk index.
struct Field {
    owner: SourceKey,
    field: String,
    title: String,
    story: Option<String>,
    text: String,
    reason: String,
    score: i32,
    overlay: bool,
}

/// Empty filters mean all values. Other filters are conjunctive across groups.
fn selected(filters: &[String], value: &str) -> bool {
    filters.is_empty() || filters.iter().any(|s| s == value)
}

/// Build a source inventory once. Validation requests include metadata digests without making them searchable.
fn collect(
    request: &StoryMemoryRequest,
    validation: bool,
) -> Result<(Vec<Field>, SearchCoverage), String> {
    let root = Path::new(&request.project_path);
    let workspace = read_workspace(root).map_err(|_| "workspace_unavailable")?;
    let filters = &request.filters;
    let mut fields = vec![];
    let mut coverage = SearchCoverage::default();
    let scene = request.temporal.as_ref().is_some_and(|s| s.mode != "research");
    let key = |kind: &str, story: Option<String>, id: &str| SourceKey {
        project_id: workspace.project_id.clone(),
        kind: kind.into(),
        story_id: story,
        document_id: id.into(),
    };
    let permitted = |k: &SourceKey| {
        selected(&filters.content_types, &k.kind)
            && request.allowed_sources.as_ref().is_none_or(|list| list.contains(k))
    };
    let mut open = std::collections::HashMap::new();
    for draft in &request.loaded_documents {
        let world =
            draft.story_id == "world-entry" || draft.target_type.as_deref() == Some("world_entry");
        let owner = if world {
            key("world_entry", None, &draft.document_id)
        } else {
            key("manuscript", Some(draft.story_id.clone()), &draft.document_id)
        };
        if (permitted(&owner) || world && permitted(&key("world_fact", None, &draft.document_id)))
            && open.insert(owner, draft).is_some()
        {
            return Err("ambiguous_open_buffer".into());
        }
    }
    if filters.category_ids.is_empty() {
        for doc in &workspace.documents {
            checkpoint()?;
            let owner = key("manuscript", Some(doc.story_id.clone()), &doc.id);
            if !permitted(&owner)
                || !selected(&filters.story_ids, &doc.story_id)
                || !selected(&filters.statuses, &doc.status)
            {
                continue;
            }
            let draft = open.get(&owner);
            let title = draft.map_or(&doc.title, |d| &d.title);
            let story =
                workspace.stories.iter().find(|s| s.id == doc.story_id).map(|s| s.name.clone());
            let mut add = |field: &str, text: String, score| {
                fields.push(Field {
                    owner: owner.clone(),
                    field: field.into(),
                    text,
                    title: title.clone(),
                    story: story.clone(),
                    reason: format!("Manuscript {field}"),
                    score,
                    overlay: draft.is_some(),
                })
            };
            let content = draft.map_or_else(
                || read_owned_text(root, &doc.content_path, &doc.story_id, &doc.id),
                |d| Ok(d.content.clone()),
            );
            match content {
                Ok(text) => {
                    add("body", text, 100);
                    coverage.searched += 1;
                }
                Err(_) => coverage.failed.push(format!(
                    "{} / {title} (manuscript)",
                    story.as_deref().unwrap_or("Story")
                )),
            }
            add("title", title.clone(), 130);
            add("status", doc.status.clone(), 50);
            add("kind", doc.kind.clone(), 50);
            if let Some(name) = story.as_ref() {
                add("story", name.clone(), 50);
            }
            if validation {
                if let Ok(context) = crate::services::document_store::scenes::structure_context(
                    root, doc, &workspace,
                ) {
                    add("scene_structure", context, 0);
                }
                add("metadata", serde_json::to_string(doc).map_err(|_| "invalid_metadata")?, 0);
            }
        }
    }
    if filters.story_ids.is_empty() {
        for entry in &workspace.world_entries {
            checkpoint()?;
            if !selected(&filters.category_ids, &entry.category_id) {
                continue;
            }
            let owner = key("world_entry", None, &entry.id);
            let facts_key = key("world_fact", None, &entry.id);
            if !permitted(&owner) && !permitted(&facts_key) {
                continue;
            }
            if entry.project_id != workspace.project_id {
                coverage.failed.push("World entry belongs to another project".into());
                continue;
            }
            let draft = open.get(&owner);
            let title = draft.map_or(&entry.name, |d| &d.title);
            if permitted(&owner) && selected(&filters.statuses, &entry.status) {
                let mut add = |field: &str, text: String, score| {
                    fields.push(Field {
                        owner: owner.clone(),
                        field: field.into(),
                        text,
                        title: title.clone(),
                        story: None,
                        reason: format!("World entry {field}"),
                        score,
                        overlay: draft.is_some(),
                    })
                };
                match draft.map_or_else(
                    || read_owned_text(root, &entry.notes_path, "world-entry", &entry.id),
                    |d| Ok(d.content.clone()),
                ) {
                    Ok(text) => {
                        add("body", text, 90);
                        coverage.searched += 1;
                    }
                    Err(_) => coverage.failed.push(format!("{title} (world notes)")),
                }
                add("title", title.clone(), 125);
                add("status", entry.status.clone(), 50);
                if draft.is_none() {
                    add("summary", entry.summary.clone(), 95);
                }
                for (i, label) in entry.aliases.iter().enumerate() {
                    add(&format!("alias:{i}"), label.clone(), 115);
                }
                if let Some(category) =
                    workspace.world_categories.iter().find(|c| c.id == entry.category_id)
                {
                    add("category", category.name.clone(), 50);
                }
                if validation {
                    add(
                        "metadata",
                        serde_json::to_string(entry).map_err(|_| "invalid_metadata")?,
                        0,
                    );
                }
            }
            if !permitted(&facts_key) {
                continue;
            }
            if entry.id.is_empty()
                || entry.id.contains(['/', '\\', ':'])
                || entry.id == "."
                || entry.id == ".."
            {
                coverage.failed.push(format!("{title} (invalid owner)"));
                continue;
            }
            let facts = match fact_policy::read_world_facts(root, &entry.id) {
                Ok(records) => records,
                Err(_) => {
                    coverage.failed.push(format!("{title} (facts)"));
                    continue;
                }
            };
            for (fact, state) in
                facts.iter().zip(fact_policy::classify_facts(&facts, request.temporal.as_ref()))
            {
                if fact.entry_id != entry.id {
                    coverage.failed.push(format!("{title} (unresolved fact)"));
                    continue;
                }
                if !selected(&filters.statuses, &fact.status) || (scene && !state.eligible) {
                    continue;
                }
                coverage.searched += 1;
                let mut add = |field: String, text: String| {
                    fields.push(Field {
                        owner: facts_key.clone(),
                        field,
                        text,
                        title: title.clone(),
                        story: None,
                        reason: format!("World fact · {}. {}", state.classification, state.reason),
                        score: 105,
                        overlay: draft.is_some(),
                    })
                };
                add(fact.id.clone(), fact_policy::fact_text(fact));
                if validation {
                    add(
                        format!("metadata:{}", fact.id),
                        serde_json::to_string(fact).map_err(|_| "invalid_metadata")?,
                    );
                }
            }
        }
        if filters.category_ids.is_empty() {
            // A hidden dependency must not affect a restricted query's counts or classification.
            let chronology: Vec<_> = workspace
                .timeline_events
                .iter()
                .filter(|event| permitted(&key("timeline_event", None, &event.id)))
                .cloned()
                .collect();
            for event in &chronology {
                let owner = key("timeline_event", None, &event.id);
                if !event.project_id.is_empty() && event.project_id != workspace.project_id {
                    coverage.failed.push("Timeline event belongs to another project".into());
                    continue;
                }
                let state = fact_policy::classify_chronology_event(
                    event,
                    &chronology,
                    request.temporal.as_ref(),
                );
                if !selected(&filters.statuses, &state.classification) || (scene && !state.eligible)
                {
                    continue;
                }
                coverage.searched += 1;
                let mut add = |field: &str, text: String| {
                    fields.push(Field {
                        owner: owner.clone(),
                        field: field.into(),
                        text,
                        title: event.title.clone(),
                        story: None,
                        reason: format!(
                            "Timeline {field} · {}. {}",
                            state.classification, state.reason
                        ),
                        score: 100,
                        overlay: false,
                    })
                };
                add("title", event.title.clone());
                add("description", event.description.clone());
                for (i, tag) in event.tags.iter().enumerate() {
                    add(&format!("tag:{i}"), tag.clone());
                }
                if validation {
                    add("metadata", serde_json::to_string(event).map_err(|_| "invalid_metadata")?);
                }
            }
        }
    }
    Ok((fields, coverage))
}

/// Exercise the real pre-retrieval scope filter against an on-disk corpus in offline benchmarks.
#[cfg(test)]
pub(super) fn scoped_manuscripts(
    request: &StoryMemoryRequest,
) -> Result<Vec<super::retrieval::RankedSource>, String> {
    let (fields, coverage) = collect(request, false)?;
    if !coverage.failed.is_empty() {
        return Err("incomplete_fixture".into());
    }
    Ok(fields
        .into_iter()
        .filter(|f| f.owner.kind == "manuscript" && f.field == "body")
        .map(|f| super::retrieval::RankedSource {
            source: f.owner,
            field: f.field,
            text: f.text,
            title: f.title,
            story_name: f.story,
            aliases: vec![],
        })
        .collect())
}

/// Rank fields before enumerating ranges so pagination needs only one page of hydrated anchors.
pub fn search_story_memory(request: StoryMemoryRequest) -> Result<StoryMemoryResponse, String> {
    let query = fold(request.query.trim());
    let page = request.page.max(1);
    let size = if request.page_size == 0 { 50 } else { request.page_size.min(200) };
    let offset = (page - 1).saturating_mul(size);
    let mut results = vec![];
    let mut total = 0usize;
    let (mut fields, mut coverage) = collect(&request, false)?;
    let cache = PassageCache::open(Path::new(&request.project_path));
    for f in &mut fields {
        if request.current_story_id.is_some() && f.owner.story_id == request.current_story_id {
            f.score += 5;
        }
    }
    fields.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| a.owner.cmp(&b.owner))
            .then_with(|| a.field.cmp(&b.field))
    });
    let mut intact = true;
    let mut retained = HashSet::new();
    for field in fields {
        checkpoint()?;
        if field.overlay && retained.insert(field.owner.clone()) {
            intact &= cache.as_ref().and_then(|db| db.retain_saved_owner(&field.owner)).is_some();
        }
        let cached = cache
            .as_ref()
            .filter(|_| !field.overlay)
            .and_then(|db| db.lookup(&field.owner, &field.field, &field.text));
        let projection = match cached {
            Some((text, true)) => {
                coverage.reused += 1;
                text
            }
            Some((text, false)) => {
                coverage.reindexed += 1;
                text
            }
            None => {
                intact &= field.overlay;
                Projection::derive(&field.text)
            }
        };
        let matches = matches_folded(&field.text, &projection.folded, &query);
        for (a, b) in matches
            .iter()
            .skip(offset.saturating_sub(total))
            .take(size.saturating_sub(results.len()))
        {
            let Some(exact) = field.text.get(*a..*b) else {
                return Err("invalid_match".into());
            };
            let start = field.text[..*a].encode_utf16().count();
            let anchor = make_anchor(
                field.owner.clone(),
                &field.field,
                &field.title,
                field.story.clone(),
                &field.text,
                start,
                start + exact.encode_utf16().count(),
            )
            .ok_or("invalid_match")?;
            let snippet = projection
                .excerpt(&field.text, *a, *b)
                .map(str::to_owned)
                .unwrap_or_else(|| format!("{}{}{}", anchor.before, anchor.quote, anchor.after));
            results.push(StoryMemoryHit {
                anchor,
                snippet,
                reason: field.reason.clone(),
                score: field.score,
            });
        }
        total = total.saturating_add(matches.len());
    }
    if let Some(db) = cache {
        db.finish(
            intact
                && coverage.failed.is_empty()
                && request.allowed_sources.is_none()
                && request.filters == SearchFilters::default()
                && request.temporal.as_ref().is_none_or(|p| p.mode == "research"),
        );
    }
    Ok(StoryMemoryResponse {
        returned: results.len(),
        results,
        total,
        page,
        page_size: size,
        coverage,
    })
}

/// Resolve exactly one owner and field. Duplicate legacy IDs cannot silently acquire a new interpretation.
pub fn validate_story_evidence(
    request: ValidateStoryEvidenceRequest,
) -> Result<EvidenceValidation, String> {
    let keys: HashSet<_> = request
        .anchors
        .iter()
        .map(|a| &a.source)
        .chain(request.dependencies.iter().map(|d| &d.source))
        .filter(|key| request.allowed_sources.as_ref().is_none_or(|s| s.contains(key)))
        .cloned()
        .collect();
    let (fields, _) = collect(
        &StoryMemoryRequest {
            project_path: request.project_path,
            loaded_documents: request.loaded_documents,
            allowed_sources: Some(keys.into_iter().collect()),
            ..Default::default()
        },
        true,
    )?;
    let lookup = |key: &SourceKey, field: &str| -> Result<&Field, String> {
        let mut matching = fields.iter().filter(|f| &f.owner == key && f.field == field);
        let found = matching.next().ok_or("missing")?;
        if matching.next().is_some() {
            return Err("ambiguous".into());
        }
        Ok(found)
    };
    let dependencies_current = request.dependencies.iter().all(|dep| {
        lookup(&dep.source, &dep.field).is_ok_and(|f| source_version(&f.text) == dep.version)
    });
    let results = request
        .anchors
        .iter()
        .map(|a| {
            let checked = lookup(&a.source, &a.field).and_then(|f| {
                let mut anchor = check_anchor(a, &f.text)?;
                anchor.title = f.title.clone();
                anchor.story_name = f.story.clone();
                Ok(anchor)
            });
            match checked {
                Ok(anchor) => AnchorValidation {
                    status: if anchor.version == a.version { "current" } else { "relocated" }
                        .into(),
                    anchor: Some(anchor),
                },
                Err(status) => AnchorValidation { status, anchor: None },
            }
        })
        .collect();
    Ok(EvidenceValidation { results, dependencies_current })
}
