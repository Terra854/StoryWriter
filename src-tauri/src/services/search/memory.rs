//! Source-scoped offline search and revalidation. Every query projects only the selected owners.
use super::{
    cache::{PassageCache, Projection},
    retrieval::{fold, matches_folded, read_owned_text, semantic_page, RankedSource},
};
use crate::models::{
    search_result::*,
    story_memory::{check_anchor, make_anchor, source_version, SourceKey},
    world_fact::WorldFact,
};
use crate::services::{
    ai_harness::{
        operations::checkpoint,
        scene_excerpts::{windows, SceneOrigin},
        scene_scope::eligible_scenes,
    },
    project_store::project_lifecycle::read_workspace_with_check,
    world_store::fact_policy,
};
use std::{
    collections::{HashMap, HashSet},
    path::Path,
};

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
    origin: Option<SceneOrigin>,
}

/// Empty filters mean all values. Other filters are conjunctive across groups.
fn selected(filters: &[String], value: &str) -> bool {
    filters.is_empty() || filters.iter().any(|s| s == value)
}

/// Recheck every approved policy against one inventory without reopening the workspace per hit.
#[derive(Default)]
struct ReviewSnapshot {
    facts: HashMap<SourceKey, Vec<WorldFact>>,
    workspace: Option<crate::models::project_workspace::ProjectWorkspace>,
}

/// Build a source inventory once. Validation requests include metadata digests without making them searchable.
fn collect(
    request: &StoryMemoryRequest,
    mut reviewed: Option<&mut ReviewSnapshot>,
    check: &dyn Fn() -> Result<(), String>,
) -> Result<(Vec<Field>, SearchCoverage), String> {
    let root = Path::new(&request.project_path);
    let validation = reviewed.is_some();
    let workspace = match read_workspace_with_check(root, check) {
        Ok(value) => value,
        Err(_) => {
            check()?;
            return Err("workspace_unavailable".into());
        }
    };
    let filters = &request.filters;
    let mut fields = vec![];
    let mut coverage = SearchCoverage::default();
    let scene = request.temporal.as_ref().is_some_and(|s| s.mode != "research");
    // A strict scene request authorizes only verified prose and eligible structured records.
    // Filter before indexing or scoring so even a title, failure label or embedding cannot
    // reveal an excluded source. Research and legacy requests keep their broader scope.
    let strict = request.temporal.as_ref().filter(|p| request.strict_scene && p.mode == "scene");
    let key = |kind: &str, story: Option<String>, id: &str| SourceKey {
        project_id: workspace.project_id.clone(),
        kind: kind.into(),
        story_id: story,
        document_id: id.into(),
    };
    let allowed = request.allowed_sources.as_ref().map(|keys| keys.iter().collect::<HashSet<_>>());
    let permitted = |k: &SourceKey| {
        selected(&filters.content_types, &k.kind)
            && allowed.as_ref().is_none_or(|list| list.contains(k))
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
    // Only prefetch authorized saved bodies. Keep errors attached to the individual
    // source and consume results in inventory order so ranking and coverage stay stable.
    let mut jobs = Vec::new();
    if filters.category_ids.is_empty() {
        for (i, doc) in workspace.documents.iter().enumerate() {
            check()?;
            let owner = key("manuscript", Some(doc.story_id.clone()), &doc.id);
            if permitted(&owner)
                && selected(&filters.story_ids, &doc.story_id)
                && selected(&filters.statuses, &doc.status)
                && !open.contains_key(&owner)
            {
                jobs.push((
                    (false, i),
                    doc.content_path.as_str(),
                    doc.story_id.as_str(),
                    doc.id.as_str(),
                ));
            }
        }
    }
    if strict.is_none() && filters.story_ids.is_empty() {
        for (i, entry) in workspace.world_entries.iter().enumerate() {
            check()?;
            let owner = key("world_entry", None, &entry.id);
            if entry.project_id == workspace.project_id
                && selected(&filters.category_ids, &entry.category_id)
                && permitted(&owner)
                && selected(&filters.statuses, &entry.status)
                && !open.contains_key(&owner)
            {
                jobs.push(((true, i), entry.notes_path.as_str(), "world-entry", entry.id.as_str()));
            }
        }
    }
    let mut bodies: HashMap<_, _> = crate::services::project_store::json_store::ordered_files(
        &jobs,
        check,
        |&(slot, path, story, id)| Ok(Some((slot, read_owned_text(root, path, story, id)))),
    )?
    .into_iter()
    .collect();
    if filters.category_ids.is_empty() {
        for (index, doc) in workspace.documents.iter().enumerate() {
            check()?;
            let owner = key("manuscript", Some(doc.story_id.clone()), &doc.id);
            if !permitted(&owner)
                || !selected(&filters.story_ids, &doc.story_id)
                || !selected(&filters.statuses, &doc.status)
            {
                continue;
            }
            let draft = open.get(&owner);
            let title = draft.map_or(&doc.title, |d| &d.title);
            // An open tab wins even on read failure. Only use a saved vector namespace
            // when the complete disk text and title are identical, never on a dirty flag,
            // timestamps or matching lengths. Literal search still overlays every open tab.
            let saved = draft
                .filter(|d| {
                    request.semantic
                        && request.verify_open_chapters
                        && !d.content.is_empty()
                        && d.title == doc.title
                })
                .and_then(|d| {
                    read_owned_text(root, &doc.content_path, &doc.story_id, &doc.id)
                        .ok()
                        .filter(|bytes| bytes == &d.content)
                });
            let overlay = draft.is_some() && saved.is_none();
            let story =
                workspace.stories.iter().find(|s| s.id == doc.story_id).map(|s| s.name.clone());
            let mut add = |field: &str, text: String, score| {
                fields.push(Field {
                    origin: None,
                    owner: owner.clone(),
                    field: field.into(),
                    text,
                    title: title.clone(),
                    story: story.clone(),
                    reason: format!("Manuscript {field}"),
                    score,
                    overlay,
                })
            };
            let content = match (draft, saved) {
                (_, Some(text)) => Ok(text),
                (Some(d), None) => Ok(d.content.clone()),
                (None, None) => bodies.remove(&(false, index)).ok_or("missing_authorized_body")?,
            };
            if let Some(policy) = strict {
                // A fine cutoff authorizes individual scenes. Never index a concatenation:
                // it can create false phrase matches and leak neighboring text in snippets.
                if policy.cutoff_order.is_some() {
                    let Ok(text) = &content else { continue };
                    if title != &doc.title {
                        continue;
                    }
                    let Ok((_, spans)) = eligible_scenes(root, &workspace, doc, text, policy)
                    else {
                        continue;
                    };
                    if spans.is_empty() {
                        continue;
                    }
                    for (excerpt, origin) in windows(text, spans) {
                        check()?;
                        fields.push(Field {
                            owner: owner.clone(),
                            field: "body".into(),
                            text: excerpt.to_owned(),
                            title: "Manuscript scene".into(),
                            story: None,
                            reason: "Manuscript · eligible scene".into(),
                            score: 100,
                            overlay,
                            origin: Some(origin),
                        });
                    }
                    coverage.searched += 1;
                    continue;
                }
                if title != &doc.title
                    || !content.as_ref().is_ok_and(|text| {
                        crate::services::ai_harness::scene_scope::verified_chapter(
                            root, &workspace, doc, text, policy,
                        )
                        .is_ok()
                    })
                {
                    continue;
                }
            }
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
        for (index, entry) in workspace.world_entries.iter().enumerate() {
            check()?;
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
            let title = if strict.is_some() {
                String::from("World fact")
            } else {
                draft.map_or(&entry.name, |d| &d.title).clone()
            };
            if strict.is_none() && permitted(&owner) && selected(&filters.statuses, &entry.status) {
                let mut add = |field: &str, text: String, score| {
                    fields.push(Field {
                        origin: None,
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
                    || {
                        bodies
                            .remove(&(true, index))
                            .unwrap_or_else(|| Err("missing_authorized_note".into()))
                    },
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
                // A note overlay replaces only the title and prose. The saved metadata,
                // including its summary, remains authoritative while a note is open.
                add("summary", entry.summary.clone(), 95);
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
            for (fact, state) in facts.iter().zip(fact_policy::classify_project_facts(
                root,
                &facts,
                request.temporal.as_ref(),
            )) {
                check()?;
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
                        origin: None,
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
            if let Some(records) = reviewed.as_deref_mut() {
                // Keep complete sibling sets only for this validation call. A second disk read
                // could pair a fresh classification with metadata from a different save.
                records.facts.insert(facts_key, facts);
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
                check()?;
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
                        origin: None,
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
    if let Some(snapshot) = reviewed {
        snapshot.workspace = Some(workspace);
    }
    Ok((fields, coverage))
}

/// Exercise the real pre-retrieval scope filter against an on-disk corpus in offline benchmarks.
#[cfg(test)]
pub(super) fn scoped_manuscripts(
    request: &StoryMemoryRequest,
) -> Result<Vec<super::retrieval::RankedSource>, String> {
    let (fields, coverage) = collect(request, None, &checkpoint)?;
    if !coverage.failed.is_empty() {
        return Err("incomplete_fixture".into());
    }
    Ok(fields
        .into_iter()
        .filter(|f| f.owner.kind == "manuscript" && f.field == "body")
        .map(|f| super::retrieval::RankedSource {
            saved_root: None,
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
    search_with_check(request, &checkpoint)
}

/// Cooperative cancellation drops the uncommitted cache transaction on every early return.
pub(crate) fn search_with_check(
    request: StoryMemoryRequest,
    check: &dyn Fn() -> Result<(), String>,
) -> Result<StoryMemoryResponse, String> {
    if request.semantic && !request.query.trim().is_empty() {
        check()?;
        let model = super::semantic::load()?;
        return semantic_search(&request, check, &|s| model.encode(s));
    }
    let query = fold(request.query.trim());
    let page = request.page.max(1);
    let size = if request.page_size == 0 { 50 } else { request.page_size.min(200) };
    let offset = (page - 1).saturating_mul(size);
    let mut results = vec![];
    let mut total = 0usize;
    let (mut fields, mut coverage) = collect(&request, None, check)?;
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
        check()?;
        if field.overlay && retained.insert(field.owner.clone()) {
            intact &= cache.as_ref().and_then(|db| db.retain_saved_owner(&field.owner)).is_some();
        }
        let cached = cache
            .as_ref()
            .filter(|_| !field.overlay && field.origin.is_none())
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
                intact &= field.overlay || field.origin.is_some();
                Projection::derive(&field.text)
            }
        };
        let matches = matches_folded(&field.text, &projection.folded, &query);
        for (a, b) in matches
            .iter()
            .skip(offset.saturating_sub(total))
            .take(size.saturating_sub(results.len()))
        {
            check()?;
            let Some(exact) = field.text.get(*a..*b) else {
                return Err("invalid_match".into());
            };
            let start = field.text[..*a].encode_utf16().count();
            let mut anchor = make_anchor(
                field.owner.clone(),
                &field.field,
                &field.title,
                field.story.clone(),
                &field.text,
                start,
                start + exact.encode_utf16().count(),
            )
            .ok_or("invalid_match")?;
            if let Some(origin) = &field.origin {
                origin.restore(&mut anchor);
            }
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
    check()?;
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

/// Recollect authorized fields and draft overlays before asking for a ranked page. Restore
/// original coordinates and reasons from this request, even when numeric ranks are reusable.
pub(super) fn semantic_search(
    request: &StoryMemoryRequest,
    check: &dyn Fn() -> Result<(), String>,
    encode: &dyn Fn(&str) -> Vec<f32>,
) -> Result<StoryMemoryResponse, String> {
    check()?;
    let (fields, mut coverage) = collect(request, None, check)?;
    let saved_root = Path::new(&request.project_path).canonicalize().ok().map(std::sync::Arc::new);
    let page = request.page.max(1);
    let size = if request.page_size == 0 { 50 } else { request.page_size.min(200) };
    let offset = (page - 1).saturating_mul(size);
    let mut sources = Vec::with_capacity(fields.len());
    let mut reasons = Vec::with_capacity(fields.len());
    let mut origins = Vec::with_capacity(fields.len());
    for field in fields {
        check()?;
        // Filters still apply, but internal status strings and repeated category names
        // are not prose. A fact's field is an arbitrary stable ID, never a metadata key.
        if field.owner.kind != "world_fact"
            && matches!(field.field.as_str(), "kind" | "status" | "story" | "category")
        {
            continue;
        }
        reasons.push(field.reason);
        origins.push(field.origin);
        sources.push(RankedSource {
            saved_root: if field.overlay { None } else { saved_root.clone() },
            source: field.owner,
            field: field.field,
            title: field.title,
            story_name: field.story,
            text: field.text,
            aliases: Vec::new(),
        });
    }
    let (candidates, total) = semantic_page(
        &sources,
        request,
        encode,
        check,
        &mut coverage,
        offset.saturating_add(size),
    )?;
    let mut versions = std::collections::HashMap::new();
    let mut results = Vec::with_capacity(size.min(total));
    for candidate in candidates.iter().skip(offset).take(size) {
        check()?;
        let mut passage = candidate.passage(&sources, &mut versions)?;
        if let Some(origin) = &origins[candidate.index] {
            origin.restore(&mut passage.anchor);
        }
        results.push(StoryMemoryHit {
            reason: format!("{} · {}", reasons[candidate.index], passage.reason),
            snippet: passage.anchor.quote.chars().take(300).collect(),
            anchor: passage.anchor,
            score: passage.score,
        });
    }
    check()?;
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
    let ValidateStoryEvidenceRequest {
        project_path,
        loaded_documents,
        anchors,
        dependencies,
        allowed_sources,
    } = request;
    let group = ValidateStoryEvidenceRequest {
        anchors,
        dependencies,
        allowed_sources,
        ..Default::default()
    };
    validate_groups(project_path, loaded_documents, &[group])?.pop().ok_or_else(|| "missing".into())
}

/// Share current reads across findings. Keep permissions and decisions local to each group.
pub fn validate_groups(
    project_path: String,
    loaded_documents: Vec<SearchLoadedDocument>,
    groups: &[ValidateStoryEvidenceRequest],
) -> Result<Vec<EvidenceValidation>, String> {
    let mut keys = HashSet::new();
    for group in groups {
        for key in group
            .anchors
            .iter()
            .map(|a| &a.source)
            .chain(group.dependencies.iter().map(|d| &d.source))
        {
            if group.allowed_sources.as_ref().is_none_or(|s| s.contains(key)) {
                keys.insert(key.clone());
            }
        }
    }
    let request = StoryMemoryRequest {
        project_path,
        loaded_documents,
        allowed_sources: Some(keys.into_iter().collect()),
        ..Default::default()
    };
    let mut reviewed = ReviewSnapshot::default();
    let (fields, _) = match collect(&request, Some(&mut reviewed), &checkpoint) {
        Ok(value) => value,
        // A duplicate overlay on one source must not poison another independent group.
        Err(e) if e == "ambiguous_open_buffer" && groups.len() > 1 => {
            return Ok(groups
                .iter()
                .map(|g| {
                    validate_groups(
                        request.project_path.clone(),
                        request.loaded_documents.clone(),
                        std::slice::from_ref(g),
                    )
                    .ok()
                    .and_then(|mut v| v.pop())
                    .unwrap_or_else(|| EvidenceValidation {
                        dependencies_current: false,
                        results: vec![],
                    })
                })
                .collect());
        }
        Err(e) => return Err(e),
    };
    let mut index: HashMap<&SourceKey, HashMap<&str, Option<&Field>>> = HashMap::new();
    for f in &fields {
        index
            .entry(&f.owner)
            .or_default()
            .entry(&f.field)
            .and_modify(|slot| *slot = None)
            .or_insert(Some(f));
    }
    let mut versions = HashMap::new();
    let mut authorities = HashMap::new();
    let mut chapters = HashMap::new();
    let root = Path::new(&request.project_path);
    Ok(groups
        .iter()
        .map(|request| {
            let lookup = |key: &SourceKey, field: &str| -> Result<&Field, String> {
                if request.allowed_sources.as_ref().is_some_and(|s| !s.contains(key)) {
                    return Err("missing".into());
                }
                index
                    .get(key)
                    .and_then(|m| m.get(field))
                    .ok_or("missing")?
                    .ok_or_else(|| "ambiguous".into())
            };
            let dependencies_current = request.dependencies.iter().all(|dep| {
                lookup(&dep.source, &dep.field).is_ok_and(|f| {
                    if *versions
                        .entry((&f.owner, &f.field))
                        .or_insert_with(|| source_version(&f.text))
                        != dep.version
                    {
                        return false;
                    }
                    // A supporting chapter can be retimed without moving the quote. A
                    // missing viewpoint or changed overlay also revokes strict eligibility.
                    if f.owner.kind == "manuscript" && f.field == "scene_structure" {
                        if let Some(policy) = &dep.authority {
                            let Some(workspace) = &reviewed.workspace else { return false };
                            let Some(doc) = workspace.documents.iter().find(|doc| {
                                Some(&doc.story_id) == f.owner.story_id.as_ref()
                                    && doc.id == f.owner.document_id
                            }) else {
                                return false;
                            };
                            let Ok(body) = lookup(&f.owner, "body") else { return false };
                            if body.title != doc.title {
                                return false;
                            }
                            if *chapters.entry((&f.owner, policy)).or_insert_with(|| {
                                crate::services::ai_harness::scene_scope::verified_chapter(
                                    root, workspace, doc, &body.text, policy,
                                )
                                .is_ok_and(|binding| binding == f.text)
                            }) {
                                return true;
                            }
                            // A clipped source is never a full-chapter permission. Validate
                            // each group's actual ranges, even for a shared policy.
                            if policy.cutoff_order.is_none() {
                                return false;
                            }
                            let Ok((binding, spans)) =
                                eligible_scenes(root, workspace, doc, &body.text, policy)
                            else {
                                return false;
                            };
                            if binding != f.text || spans.is_empty() {
                                return false;
                            }
                            let locations = windows(&body.text, spans)
                                .map(|(_, origin)| origin)
                                .collect::<Vec<_>>();
                            let mut quoted = request
                                .anchors
                                .iter()
                                .filter(|a| a.source == f.owner && a.field == "body")
                                .peekable();
                            return quoted.peek().is_some()
                                && quoted
                                    .all(|a| locations.iter().any(|origin| origin.contains(a)));
                        }
                    }
                    // Quotes remain navigable when authority expires. A fact metadata
                    // dependency must also still be eligible under its own approval policy.
                    if f.owner.kind != "world_fact" {
                        return true;
                    }
                    let Some(id) = dep.field.strip_prefix("metadata:") else { return true };
                    let Some(facts) = reviewed.facts.get(&f.owner) else { return false };
                    let policy = dep.authority.clone().unwrap_or_default();
                    let eligible =
                        authorities.entry((&f.owner, policy.clone())).or_insert_with(|| {
                            let states =
                                fact_policy::classify_project_facts(root, facts, Some(&policy));
                            facts
                                .iter()
                                .zip(states)
                                .filter(|(_, state)| state.eligible)
                                .map(|(fact, _)| fact.id.as_str())
                                .collect::<HashSet<_>>()
                        });
                    eligible.contains(id)
                })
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
                            status: if anchor.version == a.version {
                                "current"
                            } else {
                                "relocated"
                            }
                            .into(),
                            anchor: Some(anchor),
                        },
                        Err(status) => AnchorValidation { status, anchor: None },
                    }
                })
                .collect();
            EvidenceValidation { results, dependencies_current }
        })
        .collect())
}
