//! Project approved manuscript and record text into one frozen, versioned evidence set.
//! The search ranker receives only eligible sources. A model request can never grant access.
use super::disclosure::{project_input, Scope, Sources};
use super::scene_excerpts::{windows, SceneOrigin};
use super::scene_scope::{eligible_scenes, selection_context, verified_chapter, SelectionPreview};
use crate::models::{
    ai_harness_assistant_chat::{AssistantAvailableDocument, AssistantLoadedDocument},
    context_pin_context_entries::ContextEntryCandidate,
    project_workspace::ProjectWorkspace,
    story_memory::{make_anchor, source_version, EvidenceAnchor, SourceDependency, SourceKey},
    world_entry::WorldEntry,
};
use crate::services::{
    search::retrieval::{
        rank_passages, rank_semantic_passages, read_owned_text, RankedPassage, RankedSource,
    },
    world_store::fact_policy::{
        classify_chronology_event, classify_project_facts, fact_text, read_world_facts,
    },
};
use serde::Serialize;
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    path::Path,
};

/// Scope decisions use canonical owner keys even though older provider paths use story/item.
fn owner(project: &str, story: &str, document: &str) -> SourceKey {
    let manuscript = story != "world-entry";
    SourceKey {
        project_id: project.into(),
        kind: if manuscript { "manuscript" } else { "world_entry" }.into(),
        story_id: manuscript.then(|| story.into()),
        document_id: document.into(),
    }
}

/// An excerpt is tied to the exact version used for ranking, including unsaved drafts.
#[derive(Default, Serialize)]
pub(super) struct Evidence {
    pub candidates: Vec<ContextEntryCandidate>,
    pub anchors: Vec<EvidenceAnchor>,
    pub dependencies: Vec<SourceDependency>,
    /// Selection workflows render the exact selected text separately from this
    /// bounded neighborhood. The charged input includes both.
    pub selection: Option<SelectionPreview>,
    /// Only populated for whole-target requests where strict eligibility is uncertain.
    pub target_warning: Option<String>,
    #[serde(skip)]
    pub body_sizes: BTreeMap<(String, String), usize>,
    /// Full bodies stay in the request. This index lets a permitted, later follow-up
    /// prove the exact identity of a complete body without a second copy of its text.
    #[serde(skip)]
    full_sources: BTreeMap<(String, String), (SourceKey, Option<String>, String, String)>,
}

/// Match only a candidate actually drawn from the frozen set. Never trust provider metadata.
impl Evidence {
    /// Full follow-up bodies must match the same version as the authorized snapshot.
    pub fn anchor(&self, candidate: &ContextEntryCandidate) -> Option<EvidenceAnchor> {
        self.candidates
            .iter()
            .position(|c| {
                c.item_type == candidate.item_type
                    && c.id == candidate.id
                    && c.content == candidate.content
            })
            .map(|i| self.anchors[i].clone())
            .or_else(|| {
                let (source, story_name, title, version) =
                    self.full_sources.get(&(candidate.item_type.clone(), candidate.id.clone()))?;
                if *version != source_version(&candidate.content) {
                    return None;
                }
                make_anchor(
                    source.clone(),
                    "body",
                    title,
                    story_name.clone(),
                    &candidate.content,
                    0,
                    candidate.content.encode_utf16().count(),
                )
            })
    }

    /// Preserve original identifiers consumed by record dispute checks and follow-ups.
    fn include(&mut self, anchor: EvidenceAnchor, reason: String, pinned: bool) {
        let source = &anchor.source;
        let (kind, id) = match source.kind.as_str() {
            "manuscript" => (
                "document",
                format!(
                    "{}:{}",
                    source.story_id.as_deref().unwrap_or_default(),
                    source.document_id
                ),
            ),
            "world_entry" => ("world_entry", source.document_id.clone()),
            _ => (source.kind.as_str(), format!("{}:{}", source.document_id, anchor.field)),
        };
        if self.candidates.iter().any(|c| c.item_type == kind && c.id == id) {
            return;
        }
        let title = anchor
            .story_name
            .as_ref()
            .map(|s| format!("{s} / {}", anchor.title))
            .unwrap_or_else(|| anchor.title.clone());
        self.candidates.push(ContextEntryCandidate {
            item_type: kind.into(),
            id,
            title,
            content: anchor.quote.clone(),
            reason,
            priority: if pinned { 0 } else { 20 + self.candidates.len() as i32 },
            source: if pinned { "pinned" } else { "automatic" }.into(),
            inclusion: if pinned { "guaranteed" } else { "selected" }.into(),
        });
        self.anchors.push(anchor);
    }

    /// Bind each permitted field to its source text and associated interpretation.
    fn depend(&mut self, source: &SourceKey, field: &str, text: &str) {
        self.dependencies.push(SourceDependency {
            authority: None,
            source: source.clone(),
            field: field.into(),
            version: source_version(text),
        });
    }
}

/// Alternate word and meaning matches without double-counting a source field or
/// trusting that either independent ranking accounted for the other one's bytes.
fn combine_passages(
    lexical: Vec<RankedPassage>,
    related: Vec<RankedPassage>,
    limit: usize,
    mut remaining: usize,
) -> Vec<RankedPassage> {
    let mut chosen = Vec::new();
    let mut fields = HashSet::new();
    let mut words = lexical.into_iter();
    let mut meaning = related.into_iter();
    while words.len() + meaning.len() > 0 {
        for hit in [words.next(), meaning.next()].into_iter().flatten() {
            if chosen.len() == limit || remaining == 0 {
                return chosen;
            }
            let anchor = &hit.anchor;
            if anchor.quote.len() <= remaining
                && fields.insert((anchor.source.clone(), anchor.field.clone()))
            {
                remaining -= anchor.quote.len();
                chosen.push(hit);
            }
        }
    }
    chosen
}

/// A duplicate hit costs nothing. Different fields and same-slug chapters stay distinct.
#[test]
fn hybrid_passages_respect_field_identity_order_and_utf8_budget() {
    let hit = |story: &str, field: &str, quote: &str| RankedPassage {
        anchor: make_anchor(
            owner("p", story, "chapter"),
            field,
            "Title",
            None,
            quote,
            0,
            quote.encode_utf16().count(),
        )
        .unwrap(),
        reason: "match".into(),
        score: 1,
    };
    let words = vec![hit("s", "body", "a"), hit("s", "title", "too long")];
    let related = vec![hit("s", "body", "b"), hit("other", "body", "🌊"), hit("s", "title", "c")];
    let merged = combine_passages(words.clone(), related.clone(), 3, 5);
    assert_eq!(merged.iter().map(|p| p.anchor.quote.as_str()).collect::<Vec<_>>(), ["a", "🌊"]);
    assert_eq!(combine_passages(words, related, 1, 100).len(), 1);
}

/// Internal builder result includes local explanations separately from the permitted catalog.
#[derive(Default)]
pub(super) struct Snapshot {
    pub allowed: Sources,
    pub catalog: Vec<AssistantAvailableDocument>,
    pub catalog_omitted: usize,
    pub world: Vec<WorldEntry>,
    pub included: Vec<Value>,
    pub omitted: Vec<Value>,
    pub blockers: Vec<String>,
    pub evidence: Evidence,
    pub required_bytes: usize,
}

/// All phases share the same small roster. Its limit bounds cumulative body requests
/// as well as metadata disclosure, independently of per-pass transport limits.
pub(super) const MAX_FOLLOWUP_DOCUMENTS: usize = 12;

/// Bound the catalog before preview and freeze exactly the owners a provider can
/// request later. Keep automatic ranking and pinning separate from this permission.
fn review_catalog(
    snapshot: &mut Snapshot,
    scope: &Scope,
    input: &Value,
    story: &str,
    target: &str,
    window: usize,
) {
    let enabled = scope.allow_followups
        && !scope.confirmed_only
        && scope.mode != "active"
        && input["workflow"] != "continue"
        && !matches!(input["creative"]["action"].as_str(), Some("ask" | "explore"));
    // Charge a conservative per-row allowance for each workflow's formatting. This
    // is also below continuity's 2 KiB chapter list bound. Final prompts are refit.
    let mut remaining = (window / 8).min(2048);
    let mut roster = Vec::new();
    for doc in std::mem::take(&mut snapshot.catalog) {
        if doc.pinned || (doc.story_id == story && doc.document_id == target) {
            continue;
        }
        let owner = (doc.story_id.clone(), doc.document_id.clone());
        let size = snapshot.evidence.body_sizes.get(&owner).copied().unwrap_or(0);
        if size == 0
            || size >= window
            || snapshot.evidence.anchors.iter().any(|a| {
                a.field == "body"
                    && matches!(a.source.kind.as_str(), "manuscript" | "world_entry")
                    && a.source.story_id.as_deref().unwrap_or("world-entry") == doc.story_id
                    && a.source.document_id == doc.document_id
                    && a.quote.len() == size
            })
        {
            continue;
        }
        let cost = 96
            + doc.story_id.len()
            + doc.document_id.len()
            + doc.document_type.len()
            + doc.title.len()
            + doc.status.len()
            + doc.kind.as_ref().map_or(0, String::len);
        // Control characters could forge an extra catalog row in a plain-text prompt.
        let malformed = [&doc.story_id, &doc.document_id, &doc.title, &doc.status]
            .iter()
            .any(|text| text.chars().any(char::is_control))
            || doc.kind.as_ref().is_some_and(|text| text.chars().any(char::is_control))
            || doc.story_id.len() > 512
            || doc.document_id.len() > 512;
        if !enabled || malformed || roster.len() == MAX_FOLLOWUP_DOCUMENTS || cost > remaining {
            snapshot.catalog_omitted += 1;
            continue;
        }
        remaining -= cost;
        roster.push(doc);
    }
    snapshot.catalog = roster;
    // Continuity renders a separate world catalog. Never convey aliases, a generated
    // note summary, or a name outside the roster through this alternate representation.
    snapshot.world.retain_mut(|entry| {
        entry.aliases.clear();
        entry.summary.clear();
        snapshot
            .catalog
            .iter()
            .any(|doc| doc.story_id == "world-entry" && doc.document_id == entry.id)
    });
}

/// A long title must not consume the list, and neither cap may be bypassed by
/// shrinking the other. Malformed line breaks must never forge a second owner.
#[test]
fn reviewed_catalog_limits_metadata_and_owner_count_independently() {
    let roster = |window: usize| {
        let mut snapshot = Snapshot::default();
        for index in 0..20 {
            let id = index.to_string();
            let title = match index {
                0 => "🌊".repeat(900),
                1 => "Label\nforged row".into(),
                _ => format!("Book {index}"),
            };
            snapshot.evidence.body_sizes.insert(("s".into(), id.clone()), 10);
            snapshot.catalog.push(AssistantAvailableDocument {
                story_id: "s".into(),
                document_id: id,
                document_type: "manuscript".into(),
                title,
                status: "draft".into(),
                kind: None,
                pinned: false,
            });
        }
        let scope = Scope { mode: "project".into(), allow_followups: true, ..Default::default() };
        review_catalog(&mut snapshot, &scope, &json!({}), "s", "target", window);
        snapshot
    };
    let roomy = roster(32_768);
    assert_eq!(roomy.catalog.len(), MAX_FOLLOWUP_DOCUMENTS);
    assert_eq!(roomy.catalog[0].document_id, "2");
    assert_eq!(roomy.catalog_omitted, 20 - MAX_FOLLOWUP_DOCUMENTS);
    let small = roster(2048);
    assert!(!small.catalog.is_empty() && small.catalog.len() < MAX_FOLLOWUP_DOCUMENTS);
    assert_eq!(small.catalog.len() + small.catalog_omitted, 20);
}

/// Resolve legacy IDs against the complete catalog before narrowing it to the approved set.
fn selected_keys(
    scope: &Scope,
    project: &str,
    catalog: &[AssistantAvailableDocument],
    workspace: &ProjectWorkspace,
) -> Result<HashSet<SourceKey>, String> {
    if !matches!(scope.mode.as_str(), "" | "active" | "story" | "selected" | "project")
        || scope.temporal.as_ref().is_some_and(|t| {
            !matches!(t.mode.as_str(), "research" | "scene")
                || t.cutoff_order.is_some_and(|order| order < 0 || t.cutoff.is_none())
        })
    {
        return Err("invalid_scope".into());
    }
    let mut selected = HashSet::new();
    let mut known: HashSet<_> =
        catalog.iter().map(|d| owner(project, &d.story_id, &d.document_id)).collect();
    if known.len() != catalog.len() {
        return Err("invalid_scope".into());
    }
    for item in &workspace.world_entries {
        known.insert(SourceKey {
            project_id: project.into(),
            kind: "world_fact".into(),
            story_id: None,
            document_id: item.id.clone(),
        });
    }
    for event in &workspace.timeline_events {
        known.insert(SourceKey {
            project_id: project.into(),
            kind: "timeline_event".into(),
            story_id: None,
            document_id: event.id.clone(),
        });
    }
    if scope.mode == "selected" {
        for key in &scope.source_keys {
            if !known.contains(key) || !selected.insert(key.clone()) {
                return Err("invalid_scope".into());
            }
        }
        let mut by_id = HashMap::new();
        for document in catalog {
            by_id
                .entry(&document.document_id)
                .and_modify(|entry| *entry = None)
                .or_insert(Some(document));
        }
        for id in &scope.document_ids {
            let doc = by_id.get(id).copied().flatten().ok_or("invalid_scope")?;
            if !selected.insert(owner(project, &doc.story_id, id)) {
                return Err("invalid_scope".into());
            }
        }
    }
    if scope.excluded_sources.iter().any(|key| key.project_id != project || !known.contains(key)) {
        return Err("invalid_scope".into());
    }
    Ok(selected)
}

/// Read exactly one body using the workspace's validated metadata, with an explicit blank
/// buffer winning over the saved file. Do not build the UI details response per document.
fn load_body(
    root: &Path,
    doc: &AssistantAvailableDocument,
    open: Option<&Value>,
    metadata: Option<(&str, usize, usize)>,
) -> Result<Value, String> {
    let (path, word_count, scene_count) = metadata.ok_or("invalid_source_owner")?;
    if let Some(draft) = open {
        return Ok(draft.clone());
    }
    let content = read_owned_text(root, path, &doc.story_id, &doc.document_id)?;
    Ok(json!(AssistantLoadedDocument {
        story_id: doc.story_id.clone(),
        document_id: doc.document_id.clone(),
        title: doc.title.clone(),
        word_count,
        scene_count,
        content
    }))
}

/// Filter and freeze before retrieving any body or counting a match. Repeating this step at
/// dispatch rejects changed documents without reopening files in follow-up model phases.
pub(super) fn freeze(
    root: &Path,
    workspace: &ProjectWorkspace,
    scope: &Scope,
    input: &mut Value,
    story: &str,
    target: &str,
    window: usize,
) -> Result<Snapshot, String> {
    // An attachment has a smaller permission set than a general chat turn. Resolve
    // its owner and approved slice before touching any unrelated project source.
    if input["selection_attachment"].is_object() {
        return super::ask_selection::freeze(workspace, scope, input, story, target);
    }
    let mut result = Snapshot::default();
    let project = workspace.project_id.as_str();
    let catalog = super::assistant_chat::build_document_catalog(workspace);
    let selected = selected_keys(scope, project, &catalog, workspace)?;
    let scene = scope.temporal.as_ref().is_some_and(|t| t.mode == "scene");
    let strict = scope.temporal.as_ref().filter(|_| scene && scope.strict_scene);
    if scope.confirmed_only {
        // A confirmed-only approval cannot be reused as research or with a note as its target.
        let policy = strict.filter(|_| story != "world-entry").ok_or("invalid_scope")?;
        if !policy.viewpoint_id.as_ref().is_some_and(|id| {
            workspace
                .world_entries
                .iter()
                .any(|entry| entry.project_id == project && entry.id == *id)
        }) {
            result.blockers.push("Choose an existing viewpoint and apply the scene before sending confirmed knowledge.".into());
        }
    }
    if scene && scope.temporal.as_ref().and_then(|t| t.cutoff).is_none() {
        result.blockers.push("Set a scene cutoff year before sending.".into());
    }
    let mut pins: HashSet<_> = scope.pinned_sources.iter().cloned().collect();
    // An incoming request cannot synthesize a tool result, pin a previously unreviewed
    // body, or attach the active target again to bypass a bounded selection. Desktop
    // pin hints are redundant with the on-disk pins and the explicitly reviewed scope.
    for doc in input["context_documents"].as_array().into_iter().flatten() {
        let s = doc["story_id"].as_str().unwrap_or_default();
        let id = doc["document_id"].as_str().unwrap_or_default();
        if doc["source"] != "pinned"
            || (s == story && id == target)
            || !(pins.contains(&owner(project, s, id))
                || catalog
                    .iter()
                    .any(|item| item.pinned && item.story_id == s && item.document_id == id))
        {
            return Err("invalid_context_request".into());
        }
    }
    let mut active = None;
    let mut snapshots = Vec::new();
    let mut ranked = Vec::new();
    let saved_root = root.canonicalize().ok().map(std::sync::Arc::new);
    let mut classifications = BTreeMap::new();

    // Index immutable metadata and input once per approval, never across author decisions.
    let stories: HashMap<_, _> = workspace
        .stories
        .iter()
        .filter(|s| s.project_id == project)
        .map(|s| (s.id.as_str(), s.name.as_str()))
        .collect();
    let entries: HashMap<_, _> = workspace
        .world_entries
        .iter()
        .filter(|e| e.project_id == project)
        .map(|e| (e.id.as_str(), e))
        .collect();
    let documents: HashMap<_, _> =
        workspace.documents.iter().map(|d| ((d.story_id.as_str(), d.id.as_str()), d)).collect();
    let exclusions: HashSet<_> = scope.excluded_sources.iter().collect();
    let mut drafts = HashMap::new();
    for overlay in std::iter::once(&input["loaded_document"])
        .chain(input["loaded_context_documents"].as_array().into_iter().flatten())
    {
        if let (Some(s), Some(id)) = (overlay["story_id"].as_str(), overlay["document_id"].as_str())
        {
            drafts.entry((s, id)).or_insert_with(Vec::new).push(overlay);
        }
    }
    // The rankers identify excerpts by their input field digest. Repeated identical
    // scenes are ambiguous, so never promote an arbitrary occurrence to a citation.
    let mut clipped: HashMap<SourceKey, HashMap<String, Option<SceneOrigin>>> = HashMap::new();
    let mut required_pin_bytes = 0usize;
    for mut doc in catalog {
        super::operations::checkpoint()?;
        let key = owner(project, &doc.story_id, &doc.document_id);
        let is_target = doc.story_id == story && doc.document_id == target;
        let explicit_pin = pins.remove(&key);
        doc.pinned |= explicit_pin;
        let excluded = exclusions.contains(&key);
        if scope.confirmed_only && !is_target {
            // Even date-verified prose can contain knowledge the viewpoint lacks. Do
            // not read it, index it, or offer its title or body for a follow-up.
            if doc.pinned {
                result.blockers.push(format!("Unpin {} or turn off confirmed knowledge only. Supporting prose and notes cannot be confirmed.", doc.title));
            }
            result.omitted.push(
                json!({"source":key,"story_id":doc.story_id,"document_id":doc.document_id,
                "story_name":stories.get(doc.story_id.as_str()),"title":doc.title,
                "pinned":doc.pinned,"status":"omitted","reason":"confirmed facts only"}),
            );
            continue;
        }
        let permitted = is_target
            || scope.mode == "project"
            || selected.contains(&key)
            || (scope.mode == "story" && story != "world-entry" && doc.story_id == story);
        if excluded || !permitted {
            if doc.pinned {
                result
                    .blockers
                    .push("A required pin is excluded or outside the approved scope.".into());
            }
            if is_target {
                return Err("invalid_scope".into());
            }
            // This row only populates the author's local scope selector. It is never
            // copied to the approved catalog, rendered prompt or retrieval corpus.
            result.omitted.push(json!({"source":key,"story_id":doc.story_id,"document_id":doc.document_id,
                "story_name":stories.get(doc.story_id.as_str()),"title":doc.title,
                "pinned":doc.pinned,"status":"omitted","reason":if doc.pinned{"excluded pin"}else if excluded{"excluded"}else{"outside scope"}}));
            continue;
        }
        let story_name = stories.get(doc.story_id.as_str()).map(|name| name.to_string());
        let identity = (doc.story_id.as_str(), doc.document_id.as_str());
        let mut overlays = drafts.get(&identity).into_iter().flatten().copied();
        let open = overlays.next();
        if let Some(first) = open {
            if overlays.any(|other| {
                other["content"] != first["content"] || other["title"] != first["title"]
            }) {
                return Err("ambiguous_open_buffer".into());
            }
        }
        let entry = if doc.story_id == "world-entry" {
            entries.get(doc.document_id.as_str()).copied()
        } else {
            None
        };
        let record = documents.get(&identity).copied();
        let metadata = if doc.story_id == "world-entry" {
            entry.map(|e| (e.notes_path.as_str(), 0, 0))
        } else {
            record
                .filter(|_| story_name.is_some())
                .map(|d| (d.content_path.as_str(), d.word_count, d.scene_count))
        };
        let snapshot = match load_body(root, &doc, open, metadata) {
            Ok(snapshot) => snapshot,
            Err(_) if is_target => return Err("stale_source".into()),
            Err(_) => {
                if doc.pinned {
                    result.blockers.push(format!("Required pin unavailable: {}", doc.title));
                }
                result.omitted.push(json!({"source":key,"story_id":doc.story_id,"document_id":doc.document_id,
                    "story_name":story_name,"title":doc.title,"pinned":doc.pinned,"status":"unresolved","reason":"source unavailable"}));
                continue;
            }
        };
        let text = snapshot["content"].as_str().ok_or("invalid_ai_request")?;
        doc.title = snapshot["title"].as_str().unwrap_or_default().to_owned();
        if let Some(policy) = strict.filter(|_| !is_target || !input["selection"].is_object()) {
            let eligibility = match record {
                None => Err("Free-form notes have no verified scene date"),
                Some(saved) if !is_target && saved.title != doc.title => {
                    Err("Unsaved chapter title")
                }
                Some(saved) => verified_chapter(root, workspace, saved, text, policy),
            };
            // Mixed supporting chapters may contribute individual, approved scenes.
            // Do not register these chapters for whole-body follow-ups, and never
            // downgrade a required full pin to an excerpt without the author's input.
            if eligibility.is_err() && !is_target && !doc.pinned && policy.cutoff_order.is_some() {
                if let Some(saved) = record.filter(|saved| saved.title == doc.title) {
                    if let Ok((binding, spans)) =
                        eligible_scenes(root, workspace, saved, text, policy)
                    {
                        if !spans.is_empty() {
                            let offsets = clipped.entry(key.clone()).or_default();
                            for (excerpt, origin) in windows(text, spans) {
                                super::operations::checkpoint()?;
                                offsets
                                    .entry(source_version(excerpt))
                                    .and_modify(|slot| *slot = None)
                                    .or_insert(Some(origin));
                                ranked.push(RankedSource {
                                    saved_root: if open.is_some() {
                                        None
                                    } else {
                                        saved_root.clone()
                                    },
                                    source: key.clone(),
                                    field: "body".into(),
                                    title: "Manuscript scene".into(),
                                    story_name: None,
                                    text: excerpt.to_owned(),
                                    aliases: Vec::new(),
                                });
                            }
                            result.evidence.dependencies.push(SourceDependency {
                                source: key.clone(),
                                field: "scene_structure".into(),
                                version: source_version(&binding),
                                authority: Some(policy.clone()),
                            });
                            result.included.push(json!({"source":key,"story_id":doc.story_id,
                                "document_id":doc.document_id,"title":doc.title,"story_name":story_name,
                                "pinned":false,"reason":"Eligible scenes only. Full chapter unavailable.","status":"available"}));
                            continue;
                        }
                    }
                }
            }
            match eligibility {
                Err(reason) if is_target => {
                    // A whole-document task cannot silently substitute a smaller target.
                    result.evidence.target_warning = Some(reason.into());
                    if !scope.allow_full_target {
                        result.blockers.push("Review the current document before allowing its full text in this scene.".into());
                    }
                }
                Err(reason) => {
                    if doc.pinned {
                        result.blockers.push(format!(
                            "Required pin unavailable in strict scene mode: {}. {reason}.",
                            doc.title
                        ));
                    }
                    result.omitted.push(json!({"source":key,"story_id":doc.story_id,"document_id":doc.document_id,
                        "story_name":story_name,"title":doc.title,"pinned":doc.pinned,"status":"omitted","reason":reason}));
                    continue;
                }
                Ok(binding) if !is_target => {
                    result.evidence.dependencies.push(SourceDependency {
                        source: key.clone(),
                        field: "scene_structure".into(),
                        version: source_version(&binding),
                        authority: Some(policy.clone()),
                    });
                }
                Ok(_) => {}
            }
        }
        let reason = if text.is_empty() && open.is_some() {
            "open blank draft"
        } else if is_target {
            "active target"
        } else if doc.pinned {
            "required pin"
        } else {
            "available for retrieval"
        };
        result.included.push(json!({"source":key,"story_id":doc.story_id,"document_id":doc.document_id,"story_name":story_name,"title":doc.title,
           "pinned":doc.pinned,"reason":reason,"status":if doc.pinned||is_target{"selected"}else{"available"}}));
        let pair = (doc.story_id.clone(), doc.document_id.clone());
        result.allowed.insert(pair.clone());
        result.evidence.body_sizes.insert(pair, text.len());
        let aliases = if let Some(entry) = entry {
            // Freeze aliases and authority even when the note is first used on a
            // follow-up. A later workspace read cannot vouch for an earlier prompt.
            result.evidence.depend(
                &key,
                "metadata",
                &serde_json::to_string(entry).map_err(|_| "invalid_metadata")?,
            );
            let mut item = entry.clone();
            item.pinned = doc.pinned;
            item.name = doc.title.clone();
            if open.is_some() {
                item.summary = text.chars().take(320).collect();
            }

            result.world.push(item);
            entry.aliases.clone()
        } else {
            let record = record.ok_or("invalid_metadata")?;
            if is_target {
                let binding = crate::services::document_store::scenes::structure_context(
                    root, record, workspace,
                )?;
                result.evidence.depend(&key, "scene_structure", &binding);
            }
            result.evidence.depend(
                &key,
                "metadata",
                &serde_json::to_string(record).map_err(|_| "invalid_metadata")?,
            );
            Vec::new()
        };
        if is_target {
            if input["selection"].is_object() {
                let selection = if input["workflow"] == "continue" {
                    super::scene_scope::cursor_context(
                        text,
                        &input["selection"],
                        window,
                        scope
                            .selection_context
                            .unwrap_or(super::scene_scope::SelectionMode::Selection),
                        input["include_following"].as_bool().unwrap_or(false),
                    )?
                } else {
                    selection_context(
                        text,
                        &input["selection"],
                        window,
                        scope.selection_context.unwrap_or_else(|| {
                            if strict.is_some() {
                                super::scene_scope::SelectionMode::Selection
                            } else {
                                super::scene_scope::SelectionMode::Scene
                            }
                        }),
                    )?
                };
                if selection.needs_choice {
                    result.blockers.push("The selection crosses a scene boundary or falls outside a scene. Choose how much surrounding text to include.".into());
                }
                result.required_bytes = result.required_bytes.saturating_add(selection.bytes());
                result.evidence.selection = Some(selection);
            } else {
                result.required_bytes = result.required_bytes.saturating_add(text.len());
            }
            active = Some(snapshot);
        } else {
            if text.len() < window {
                let id = if doc.story_id == "world-entry" {
                    ("world_entry".to_string(), doc.document_id.clone())
                } else {
                    ("document".to_string(), format!("{}:{}", doc.story_id, doc.document_id))
                };
                result.evidence.full_sources.insert(
                    id,
                    (key.clone(), story_name.clone(), doc.title.clone(), source_version(text)),
                );
            }
            if doc.pinned {
                required_pin_bytes = required_pin_bytes.saturating_add(text.len());
                result.required_bytes = result.required_bytes.saturating_add(text.len());
                if text.trim().is_empty() {
                    result.blockers.push(format!("Required pin is blank: {}", doc.title));
                } else if text.len() <= window {
                    let anchor = make_anchor(
                        key.clone(),
                        "body",
                        &doc.title,
                        story_name,
                        text,
                        0,
                        text.encode_utf16().count(),
                    )
                    .ok_or("invalid_anchor")?;
                    result.evidence.include(anchor, "Required pin".into(), true);
                }
            } else if !text.is_empty() {
                ranked.push(RankedSource {
                    saved_root: if open.is_some() { None } else { saved_root.clone() },
                    source: key,
                    field: "body".into(),
                    title: doc.title.clone(),
                    story_name,
                    text: text.into(),
                    aliases,
                });
            }
            snapshots.push(snapshot);
        }
        result.catalog.push(doc);
    }
    let active = active.ok_or("stale_source")?;
    if !input["loaded_document"].is_null() && input["loaded_document"] != active {
        return Err("stale_source".into());
    }
    // Unattributed prior messages cannot be filtered by source or scene.
    project_input(
        input,
        &result.allowed,
        scope.mode == "project" && scope.excluded_sources.is_empty() && !scene,
    )?;
    if input.get("context_documents").is_some() {
        // Pins have already been materialized as reviewed, versioned evidence. Full
        // follow-up attachments originate solely within the running approved operation.
        input["context_documents"] = json!([]);
    }
    input["loaded_document"] = active;
    input["loaded_context_documents"] = Value::Array(snapshots);
    collect_records(
        root,
        workspace,
        scope,
        &selected,
        &mut ranked,
        &mut classifications,
        &mut result,
    )?;
    // An explicit record pin includes each complete eligible field. For a scene this
    // cannot restore future facts, or turn an inaccessible set into a successful pin.
    let mut covered = HashSet::new();
    for record in ranked.iter().filter(|record| pins.contains(&record.source)) {
        if record.text.trim().is_empty() {
            continue;
        }
        covered.insert(record.source.clone());
        required_pin_bytes = required_pin_bytes.saturating_add(record.text.len());
        result.required_bytes = result.required_bytes.saturating_add(record.text.len());
        if required_pin_bytes < window {
            let anchor = make_anchor(
                record.source.clone(),
                &record.field,
                &record.title,
                None,
                &record.text,
                0,
                record.text.encode_utf16().count(),
            )
            .ok_or("invalid_anchor")?;
            let reason = classifications
                .get(&(record.source.clone(), record.field.clone()))
                .ok_or("invalid_scope")?;
            result.evidence.include(anchor, format!("Required pin • {reason}"), true);
        }
    }
    ranked.retain(|r| !covered.contains(&r.source));
    pins.retain(|key| !covered.contains(key));
    if !pins.is_empty() && scope.confirmed_only {
        result.blockers.push("Unpin unavailable sources or turn off confirmed knowledge only. Fact pins require at least one eligible fact learned by this viewpoint.".into());
    } else if !pins.is_empty() {
        result.blockers.push("A required pin is missing or unavailable.".into());
    }
    if required_pin_bytes >= window {
        result.blockers.push("Required pins exceed the context window. Remove a pin or choose a larger model window.".into());
    }
    // Rank against the exact approved source span. Display markers such as "[cursor]"
    // are not author prose and must not trigger an unrelated entity suggestion.
    let continuation = input["workflow"] == "continue";
    let full_text = input["loaded_document"]["content"].as_str().unwrap_or_default();
    let excerpt = result.evidence.selection.as_ref().map(|s| s.raw_range.clone());
    let active_text = match &excerpt {
        Some(range) => full_text.get(range.clone()).ok_or("invalid_selection")?,
        None if continuation => return Err("invalid_cursor".into()),
        None => full_text,
    };
    let question = input["question"].as_str().or(input["instruction"].as_str()).unwrap_or_default();
    let selection = input["selection"]["text"].as_str().unwrap_or_default();
    let query = if !selection.is_empty() {
        format!("{selection} {question}")
    } else if !question.trim().is_empty() {
        question.to_string()
    } else {
        active_text.chars().take(3000).collect()
    };
    let allowance = window.saturating_sub(required_pin_bytes).saturating_sub(question.len()) / 4;
    // Leave space for the task, response and catalog. The fully rendered request is
    // independently checked after any section routing, follow-up or repair.
    let max_bytes = allowance.min(8192);
    let mut passages = rank_passages(&ranked, &query, Some(story), 12, max_bytes);
    // Only sources left after exclusions, scene checks and mandatory pins reach the encoder.
    if scope.semantic && scope.mode != "active" && !ranked.is_empty() {
        match rank_semantic_passages(&ranked, &query, Some(story), 12, max_bytes) {
            Ok(related) => passages = combine_passages(passages, related, 12, max_bytes),
            Err(error) if error == "cancelled" || error == "deadline_exceeded" => return Err(error),
            Err(_) => result.blockers.push(
                "Meaning search could not run. Check the local search model or turn off matches by meaning and review again.".into()
            ),
        }
    }
    let mut remaining = max_bytes;
    for passage in passages {
        let mut anchor = passage.anchor;
        let mut reason = passage.reason;
        if let Some(offsets) = clipped.get(&anchor.source) {
            let Some(Some(origin)) = offsets.get(&anchor.version) else { continue };
            origin.restore(&mut anchor);
            reason.push_str(" • Eligible scene excerpt only.");
        }
        if let Some(interpretation) =
            classifications.get(&(anchor.source.clone(), anchor.field.clone()))
        {
            reason = format!("{reason} • {interpretation}");
        } else if scene && !clipped.contains_key(&anchor.source) {
            reason.push_str(" • Unverified scene evidence. Viewpoint knowledge is unknown.");
        }
        remaining = remaining.saturating_sub(anchor.quote.len());
        result.evidence.include(anchor, reason, false);
    }
    // A saved link can resolve a shared alias that plain lexical ranking must leave
    // ambiguous. Use only permitted entries and do not read note bodies again.
    if remaining > 0 && !result.world.is_empty() {
        let mut links = if !continuation
            && story != "world-entry"
            && workspace.documents.iter().any(|doc| {
                doc.story_id == story && doc.id == target && !doc.entity_links.is_empty()
            }) {
            crate::services::context::inline_entity_links::links_for_draft(
                root,
                story,
                target,
                full_text,
                &result.world,
            )?
        } else {
            Vec::new()
        };
        if let Some(range) = excerpt {
            // Resolve identity on the original draft first. Re-resolving on an excerpt
            // could attach a link from a different occurrence of an identical quote.
            let offset = full_text[..range.start].encode_utf16().count();
            let end = offset + active_text.encode_utf16().count();
            links.retain_mut(|link| {
                if link.range_start < offset
                    || link.range_end > end
                    || link.range_start >= link.range_end
                {
                    return false;
                }
                link.range_start -= offset;
                link.range_end -= offset;
                super::text_edit::slice_by_utf16_range(
                    active_text,
                    link.range_start,
                    link.range_end,
                ) == Some(link.text.as_str())
            });
        }
        let pinned = result.world.iter().filter(|w| w.pinned).map(|w| w.id.clone()).collect();
        let suggestions=crate::services::context::automatic_suggestions_projection::project_linked_context_entries(
            &result.world,active_text,selection,question,&pinned,&HashSet::new(),&links);
        for suggestion in suggestions.into_iter().take(8) {
            if remaining == 0 {
                break;
            }
            let candidate = suggestion.candidate;
            let Some(source) = ranked
                .iter()
                .find(|s| s.source.kind == "world_entry" && s.source.document_id == candidate.id)
            else {
                continue;
            };
            if result.evidence.anchors.iter().any(|a| a.source == source.source) {
                continue;
            }
            if let Some(passage) =
                rank_passages(std::slice::from_ref(source), &source.title, None, 1, remaining).pop()
            {
                remaining = remaining.saturating_sub(passage.anchor.quote.len());
                result.evidence.include(passage.anchor, candidate.reason, false);
            }
        }
    }
    // Preview badges follow the selected excerpt, while rows that were merely
    // authorized remain available for a later, bounded context request.
    for (index, anchor) in result.evidence.anchors.iter().enumerate() {
        if let Some(row) = result.included.iter_mut().find(|v| v["source"] == json!(anchor.source))
        {
            row["pinned"] = json!(super::budget::required(&result.evidence.candidates[index]));
            row["status"] = json!("selected");
            row["reason"] = json!(result.evidence.candidates[index].reason);
            row["anchor"] = json!(anchor);
        }
    }
    review_catalog(&mut result, scope, input, story, target, window);
    Ok(result)
}

/// Apply field-level authority and chronology before any name lookup or lexical ranking.
fn collect_records(
    root: &Path,
    workspace: &ProjectWorkspace,
    scope: &Scope,
    selected: &HashSet<SourceKey>,
    ranked: &mut Vec<RankedSource>,
    classifications: &mut BTreeMap<(SourceKey, String), String>,
    result: &mut Snapshot,
) -> Result<(), String> {
    let project = workspace.project_id.as_str();
    let exclusions: HashSet<_> = scope.excluded_sources.iter().collect();
    let saved_root = root.canonicalize().ok().map(std::sync::Arc::new);
    // A note and its facts are independent choices. Excluding the owner closes both.
    let strict = scope.strict_scene && scope.temporal.as_ref().is_some_and(|s| s.mode == "scene");
    for entry in &workspace.world_entries {
        super::operations::checkpoint()?;
        let note = owner(project, "world-entry", &entry.id);
        let key = SourceKey { kind: "world_fact".into(), ..note.clone() };
        let mut row = json!({"source":key,"story_id":"world-fact","document_id":entry.id,"title":format!("{} — facts",entry.name),
            "reason":"outside scope","status":"omitted","pinned":false});
        if exclusions.contains(&note) || exclusions.contains(&key) {
            row["reason"] = json!("excluded");
        }
        if exclusions.contains(&note)
            || exclusions.contains(&key)
            || (scope.mode != "project" && !selected.contains(&key))
        {
            result.omitted.push(row);
            continue;
        }
        if entry.project_id != project {
            row["status"] = json!("unresolved");
            row["reason"] = json!("source owner changed");
            result.omitted.push(row);
            continue;
        }
        let Ok(facts) = read_world_facts(root, &entry.id) else {
            row["status"] = json!("unresolved");
            row["reason"] = json!("facts unavailable");
            result.omitted.push(row);
            continue;
        };
        let mut eligible = false;
        for (fact, assessment) in
            facts.iter().zip(classify_project_facts(root, &facts, scope.temporal.as_ref()))
        {
            if !assessment.eligible
                || fact.entry_id != entry.id
                || (scope.confirmed_only && !assessment.viewpoint_known)
            {
                continue;
            }
            eligible = true;
            let text = fact_text(fact);
            let meta = serde_json::to_string(fact).map_err(|_| "invalid_fact")?;
            // A sibling dispute or broken link can revoke authority without changing this row.
            result.evidence.dependencies.push(SourceDependency {
                source: key.clone(),
                field: format!("metadata:{}", fact.id),
                version: source_version(&meta),
                authority: Some(scope.temporal.clone().unwrap_or_default()),
            });
            classifications.insert(
                (key.clone(), fact.id.clone()),
                format!("{} • {}", assessment.classification, assessment.reason),
            );
            ranked.push(RankedSource {
                saved_root: saved_root.clone(),
                source: key.clone(),
                field: fact.id.clone(),
                // An undated note title can give away the same secret as the note body.
                title: if strict { "World fact".into() } else { entry.name.clone() },
                story_name: None,
                text,
                // A record can be independently approved. Only the note's scope
                // grants permission to use its private aliases as retrieval clues.
                aliases: if result.allowed.contains(&("world-entry".to_owned(), entry.id.clone())) {
                    entry.aliases.clone()
                } else {
                    Vec::new()
                },
            });
        }
        if eligible {
            row["status"] = json!("available");
            row["reason"] = if scope.confirmed_only {
                json!("only facts learned by this viewpoint")
            } else {
                json!("eligible facts only")
            };
            result.included.push(row);
        } else {
            row["reason"] = if scope.confirmed_only {
                json!("no eligible facts learned by this viewpoint by the cutoff")
            } else {
                json!("no eligible facts")
            };
            result.omitted.push(row);
        }
    }
    // An excluded parent cannot supply even the existence of a timeline dependency.
    let chronology: Vec<_> = workspace
        .timeline_events
        .iter()
        .filter(|event| {
            let key = SourceKey {
                project_id: project.into(),
                kind: "timeline_event".into(),
                story_id: None,
                document_id: event.id.clone(),
            };
            !scope.confirmed_only
                && event.project_id == project
                && !exclusions.contains(&key)
                && (scope.mode == "project" || selected.contains(&key))
        })
        .cloned()
        .collect();
    for event in &workspace.timeline_events {
        super::operations::checkpoint()?;
        let key = SourceKey {
            kind: "timeline_event".into(),
            project_id: project.into(),
            story_id: None,
            document_id: event.id.clone(),
        };
        let mut row = json!({"source":key,"story_id":"timeline-event","document_id":event.id,"title":event.title,
            "reason":"outside scope","status":"omitted","pinned":false});
        if exclusions.contains(&key) {
            row["reason"] = json!("excluded");
        }
        if scope.confirmed_only {
            // Dates alone cannot prove that the viewpoint knows about an event.
            row["reason"] = json!("timeline events have no confirmed viewpoint knowledge");
            result.omitted.push(row);
            continue;
        }
        if exclusions.contains(&key) || (scope.mode != "project" && !selected.contains(&key)) {
            result.omitted.push(row);
            continue;
        }
        if event.project_id != project {
            row["status"] = json!("unresolved");
            row["reason"] = json!("source owner changed");
            result.omitted.push(row);
            continue;
        }
        let status = classify_chronology_event(event, &chronology, scope.temporal.as_ref());
        row["reason"] = json!(status.reason);
        if !status.eligible {
            result.omitted.push(row);
            continue;
        }
        row["status"] = json!("available");
        result.included.push(row);
        result.evidence.depend(
            &key,
            "metadata",
            &serde_json::to_string(event).map_err(|_| "invalid_event")?,
        );
        for (field, text) in [("title", &event.title), ("description", &event.description)] {
            classifications.insert(
                (key.clone(), field.into()),
                format!("{} • {}", status.classification, status.reason),
            );
            ranked.push(RankedSource {
                saved_root: saved_root.clone(),
                source: key.clone(),
                field: field.into(),
                title: event.title.clone(),
                story_name: None,
                text: text.clone(),
                aliases: vec![],
            });
        }
    }

    Ok(())
}
