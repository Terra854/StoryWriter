// Implements AI harness behavior for Context assembly. Model output is parsed, repaired,
// traced, or staged so author content is never silently overwritten.
use std::collections::HashSet;
use std::path::Path;

use crate::models::ai_harness_assistant_chat::{
    AssistantActiveDocument, AssistantChatRequest, AssistantContextDocumentRequest,
    AssistantLoadedDocument,
};
use crate::models::ai_harness_context_assembly::{ContextAssemblyRequest, ContextAssemblyResponse};
use crate::models::context::{ContextAssemblyPlan, OutputClass};
use crate::models::context_pin_context_entries::ContextEntryCandidate;
use crate::models::project_workspace::{ProjectDocumentContent, ProjectWorkspace};
use crate::models::world_entry::WorldEntry;
use crate::models::world_store_edit_world_entries::ReadWorldEntryRequest;
use crate::services::context::automatic_suggestions_projection::{
    project_linked_context_entries, suggestion_candidates,
};
use crate::services::context::pin_context_entries_projection::{
    merge_context_entry_candidates, project_pinned_context_entries,
};
use crate::services::project_store::project_lifecycle;
use crate::services::world_store::create_world_entries::read_world_entries;
use crate::services::world_store::edit_world_entries::read_world_entry;

/// Defines the DEFAULT CONTEXT LIMIT constant used by Context assembly.
pub const DEFAULT_CONTEXT_LIMIT: usize = 32_768;
/// Defines the WORKFLOW constant used by Context assembly.
const WORKFLOW: &str = "assistant_chat";
/// Defines the OPEN EDITOR BLANK CONTEXT constant used by Context assembly.
const OPEN_EDITOR_BLANK_CONTEXT: &str = "[Open editor version is blank.]";
/// Defines the DOCUMENT BLANK CONTEXT constant used by Context assembly.
const DOCUMENT_BLANK_CONTEXT: &str = "[Document is blank.]";

/// Carries Assistant Context Assembly data across the Context assembly backend boundary.
pub struct AssistantContextAssembly {
    pub document: ProjectDocumentContent,
    pub active_document: AssistantActiveDocument,
    pub context_plan: ContextAssemblyPlan,
    pub context_candidates: Vec<ContextEntryCandidate>,
    pub workspace: ProjectWorkspace,
}

/// Implements the assemble context from worldbuilding operation for Context assembly.
pub fn assemble_context_from_worldbuilding(
    request: ContextAssemblyRequest,
) -> Result<ContextAssemblyResponse, String> {
    let root = Path::new(&request.project_path);
    let question = request.question.as_deref().unwrap_or_default();
    let context_limit = request.context_limit.unwrap_or(DEFAULT_CONTEXT_LIMIT);
    let assistant_request = AssistantChatRequest {
        selection_attachment: None,
        creative: None,
        project_path: request.project_path.clone(),
        story_id: request.story_id.clone(),
        document_id: request.document_id.clone(),
        question: question.to_string(),
        model_profile_id: None,
        sampling_mode: None,
        conversation_turns: Vec::new(),
        model_response: None,
        model_responses: Vec::new(),
        loaded_document: request.loaded_document.clone(),
        loaded_context_documents: request.loaded_context_documents.clone(),
        context_documents: request.context_documents.clone(),
    };
    let workflow = request.workflow.as_deref().unwrap_or(WORKFLOW);
    let assembly =
        assemble_assistant_context(root, &assistant_request, question, context_limit, workflow)?;

    Ok(ContextAssemblyResponse {
        active_document: assembly.active_document,
        context_plan: assembly.context_plan,
        context_candidates: assembly.context_candidates,
        workspace: assembly.workspace,
    })
}

/// Implements the assemble assistant context operation for Context assembly.
pub fn assemble_assistant_context(
    root: &Path,
    request: &AssistantChatRequest,
    question: &str,
    context_limit: usize,
    workflow: &str,
) -> Result<AssistantContextAssembly, String> {
    let document = read_target_document(root, request)?;
    let mut entries = match super::disclosure::pinned_world() {
        Some(entries) => entries,
        None => read_world_entries(root)?,
    };
    // Filter before relevance ranking so excluded sources cannot affect the prompt.
    entries.retain(|entry| super::disclosure::permits("world-entry", &entry.id));
    let context_candidates =
        resolve_context_candidates(root, request, &entries, &document, question)?;
    Ok(assemble_frozen(
        project_lifecycle::read_workspace(root)?,
        request,
        document,
        &context_candidates,
        context_limit,
        workflow,
    ))
}

/// Preview already has a verified target, workspace and candidate set. Pack them exactly as
/// dispatch does, without rescanning the library or fetching additional context.
pub(super) fn assemble_frozen(
    workspace: ProjectWorkspace,
    request: &AssistantChatRequest,
    document: ProjectDocumentContent,
    candidates: &[ContextEntryCandidate],
    context_limit: usize,
    workflow: &str,
) -> AssistantContextAssembly {
    let (context_plan, context_candidates) = build_context_plan(
        &document,
        candidates,
        context_limit,
        workflow,
        super::disclosure::pinned_profile().is_some_and(|p| p.decomposition_enabled),
    );
    let active_uses_loaded_document = request.loaded_document.as_ref().is_some_and(|loaded| {
        loaded.story_id == document.story_id && loaded.document_id == document.document_id
    });
    let active_document = AssistantActiveDocument {
        story_id: document.story_id.clone(),
        document_id: document.document_id.clone(),
        title: document.title.clone(),
        excerpt: super::disclosure::selection_context().map(|(_, excerpt)| excerpt).unwrap_or_else(
            || prompt_document_text(&document.content, active_uses_loaded_document),
        ),
        word_count: document.word_count,
        scene_count: document.scene_count,
    };

    AssistantContextAssembly {
        document,
        active_document,
        context_plan,
        context_candidates,
        workspace,
    }
}

/// Implements the read target document operation for Context assembly.
fn read_target_document(
    root: &Path,
    request: &AssistantChatRequest,
) -> Result<ProjectDocumentContent, String> {
    if let Some(loaded_document) = request.loaded_document.as_ref() {
        return loaded_document_content(request, loaded_document);
    }

    match (request.story_id.as_deref(), request.document_id.as_deref()) {
        (Some("world-entry"), Some(entry_id)) => read_target_world_entry(root, entry_id),
        (Some(story_id), Some(document_id)) => {
            project_lifecycle::read_document(root, story_id, document_id)
        }
        (None, None) => project_lifecycle::read_active_document(root)?
            .ok_or_else(|| "Open a document before asking the assistant.".to_string()),
        _ => Err("Story id and document id are both required for assistant chat.".to_string()),
    }
}

/// Implements the read context document operation for Context assembly.
fn read_context_document(
    root: &Path,
    request: &AssistantChatRequest,
    story_id: &str,
    document_id: &str,
) -> Result<ProjectDocumentContent, String> {
    if let Some(loaded_document) = loaded_document_for_reference(request, story_id, document_id) {
        return Ok(project_document_content_from_loaded(loaded_document));
    }

    if story_id == "world-entry" {
        return read_target_world_entry(root, document_id);
    }

    project_lifecycle::read_document(root, story_id, document_id)
}

/// Implements the loaded document content operation for Context assembly.
pub(super) fn loaded_document_content(
    request: &AssistantChatRequest,
    loaded_document: &AssistantLoadedDocument,
) -> Result<ProjectDocumentContent, String> {
    let request_story_id = request.story_id.as_deref().unwrap_or(&loaded_document.story_id);
    let request_document_id =
        request.document_id.as_deref().unwrap_or(&loaded_document.document_id);

    if loaded_document.story_id != request_story_id
        || loaded_document.document_id != request_document_id
    {
        return Err("Loaded assistant document did not match the requested document.".to_string());
    }

    Ok(project_document_content_from_loaded(loaded_document))
}

/// Implements the project document content from loaded operation for Context assembly.
fn project_document_content_from_loaded(
    loaded_document: &AssistantLoadedDocument,
) -> ProjectDocumentContent {
    ProjectDocumentContent {
        disk_version: None,
        story_id: loaded_document.story_id.clone(),
        document_id: loaded_document.document_id.clone(),
        title: loaded_document.title.clone(),
        content: loaded_document.content.clone(),
        word_count: loaded_document.word_count,
        scene_count: loaded_document.scene_count,
        entity_links: Vec::new(),
        last_saved_at: None,
    }
}

/// Implements the loaded document for reference operation for Context assembly.
fn loaded_document_for_reference<'a>(
    request: &'a AssistantChatRequest,
    story_id: &str,
    document_id: &str,
) -> Option<&'a AssistantLoadedDocument> {
    request.loaded_document.iter().chain(request.loaded_context_documents.iter()).find(
        |loaded_document| {
            loaded_document.story_id == story_id && loaded_document.document_id == document_id
        },
    )
}

/// Implements the read target world entry operation for Context assembly.
pub(crate) fn read_target_world_entry(
    root: &Path,
    entry_id: &str,
) -> Result<ProjectDocumentContent, String> {
    let details = read_world_entry(ReadWorldEntryRequest {
        project_path: root.to_string_lossy().to_string(),
        entry_id: entry_id.to_string(),
    })?;

    Ok(ProjectDocumentContent {
        disk_version: None,
        story_id: "world-entry".to_string(),
        document_id: details.entry.id,
        title: details.entry.name,
        content: details.notes.clone(),
        word_count: count_words(&details.notes),
        scene_count: count_scenes(&details.notes),
        entity_links: Vec::new(),
        last_saved_at: None,
    })
}

/// Implements the build context candidates operation for Context assembly.
fn build_context_candidates(
    entries: &[WorldEntry],
    manuscript: &str,
    question: &str,
    links: &[crate::models::entity_link::EntityLink],
) -> Vec<ContextEntryCandidate> {
    let pinned = project_pinned_context_entries(entries);
    let pinned_ids: HashSet<String> = pinned.iter().map(|candidate| candidate.id.clone()).collect();
    let ignored_ids = HashSet::new();
    let automatic = suggestion_candidates(&project_linked_context_entries(
        entries,
        manuscript,
        "",
        question,
        &pinned_ids,
        &ignored_ids,
        links,
    ));
    merge_context_entry_candidates(pinned, automatic)
}

/// Implements the resolve context candidates operation for Context assembly.
fn resolve_context_candidates(
    root: &Path,
    request: &AssistantChatRequest,
    entries: &[WorldEntry],
    document: &ProjectDocumentContent,
    question: &str,
) -> Result<Vec<ContextEntryCandidate>, String> {
    let mut candidates = if let Some(frozen) = super::disclosure::approved_candidates() {
        // Only a new approval may widen retrieval or replace an open draft.
        frozen
    } else {
        let links = if document.story_id == "world-entry" {
            Vec::new()
        } else if request.loaded_document.is_some() {
            crate::services::context::inline_entity_links::links_for_draft(
                root,
                &document.story_id,
                &document.document_id,
                &document.content,
                entries,
            )
            .unwrap_or_default()
        } else {
            document.entity_links.clone()
        };
        hydrate_world_entry_candidates_with_documents(
            root,
            request,
            entries,
            build_context_candidates(entries, &document.content, question, &links),
        )?
    };

    for context_document in &request.context_documents {
        // Initial pins were frozen as evidence. Only a later, catalog-authorized
        // tool result may add a body, always from the matching reviewed snapshot.
        if super::disclosure::pinned_profile().is_some()
            && (context_document.source.as_deref() != Some("requested")
                || super::disclosure::followup_blocker(&context_document.story_id, &context_document.document_id).is_some()
                || !request.loaded_context_documents.iter().any(|snapshot| {
                    snapshot.story_id == context_document.story_id
                        && snapshot.document_id == context_document.document_id
                }))
        {
            return Err("context_unavailable: source was not reviewed for follow-up".into());
        }
        if !super::disclosure::permits(&context_document.story_id, &context_document.document_id) {
            return Err("scope_changed".into());
        }
        let candidate = read_context_document_candidate(root, request, context_document)?;
        upsert_context_candidate(&mut candidates, candidate);
    }

    Ok(candidates)
}

/// Implements the hydrate world entry candidates with documents operation for Context
/// assembly.
fn hydrate_world_entry_candidates_with_documents(
    root: &Path,
    request: &AssistantChatRequest,
    entries: &[WorldEntry],
    candidates: Vec<ContextEntryCandidate>,
) -> Result<Vec<ContextEntryCandidate>, String> {
    candidates
        .into_iter()
        .map(|candidate| {
            if candidate.item_type == "world_entry" {
                return hydrate_world_entry_candidate(root, request, entries, candidate);
            }
            Ok(candidate)
        })
        .collect()
}

/// Implements the hydrate world entry candidate operation for Context assembly.
fn hydrate_world_entry_candidate(
    root: &Path,
    request: &AssistantChatRequest,
    entries: &[WorldEntry],
    mut candidate: ContextEntryCandidate,
) -> Result<ContextEntryCandidate, String> {
    if let Some(loaded_document) =
        loaded_document_for_reference(request, "world-entry", &candidate.id)
    {
        candidate.title = loaded_document.title.clone();
        candidate.content = prompt_document_text(&loaded_document.content, true);
        if !candidate.reason.contains("open editor version") {
            candidate.reason = format!("{}; using open editor version", candidate.reason);
        }
        return Ok(candidate);
    }

    // Reuse the existing metadata projection instead of rebuilding a workspace
    // for every matched note in the standalone context inspector.
    let entry = entries.iter().find(|entry| entry.id == candidate.id).ok_or("missing_source")?;
    let notes = crate::services::search::retrieval::read_owned_text(
        root,
        &entry.notes_path,
        "world-entry",
        &entry.id,
    )?;
    candidate.title = entry.name.clone();
    candidate.content = prompt_document_text(&notes, false);
    Ok(candidate)
}

/// Implements the read context document candidate operation for Context assembly.
fn read_context_document_candidate(
    root: &Path,
    request: &AssistantChatRequest,
    context_document: &AssistantContextDocumentRequest,
) -> Result<ContextEntryCandidate, String> {
    let story_id =
        required_text(&context_document.story_id, "Context document story id is required.")?;
    let document_id =
        required_text(&context_document.document_id, "Context document id is required.")?;
    let used_open_document =
        loaded_document_for_reference(request, &story_id, &document_id).is_some();
    let document = read_context_document(root, request, &story_id, &document_id)?;
    let source = context_document
        .source
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("requested");
    let reason = context_document
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| {
            if source == "pinned" {
                "Pinned document"
            } else {
                "Requested for additional context"
            }
        });
    let reason = if used_open_document && !reason.contains("open editor version") {
        format!("{reason}; using open editor version")
    } else {
        reason.to_string()
    };
    let priority = context_document.priority.unwrap_or(if source == "pinned" { 0 } else { 10 });
    let item_type = if story_id == "world-entry" { "world_entry" } else { "document" };
    let id = if story_id == "world-entry" {
        document_id
    } else {
        context_document_candidate_id(&story_id, &document_id)
    };

    Ok(ContextEntryCandidate {
        item_type: item_type.to_string(),
        id,
        title: document.title,
        content: prompt_document_text(&document.content, used_open_document),
        reason,
        priority,
        source: source.to_string(),
        inclusion: if source == "pinned" { "guaranteed" } else { "selected" }.to_string(),
    })
}

/// Implements the context document candidate id operation for Context assembly.
fn context_document_candidate_id(story_id: &str, document_id: &str) -> String {
    format!("{story_id}:{document_id}")
}

/// Implements the upsert context candidate operation for Context assembly.
fn upsert_context_candidate(
    candidates: &mut Vec<ContextEntryCandidate>,
    candidate: ContextEntryCandidate,
) {
    if let Some(existing) = candidates
        .iter_mut()
        .find(|existing| existing.item_type == candidate.item_type && existing.id == candidate.id)
    {
        // A weaker duplicate may not demote a pin into an optional suggestion.
        if !super::budget::required(existing) || super::budget::required(&candidate) {
            *existing = candidate;
        }
        return;
    }

    candidates.push(candidate);
}

/// Use the selected route's target allowance at both preview and transport time.
pub(super) fn build_context_plan(
    document: &ProjectDocumentContent,
    candidates: &[ContextEntryCandidate],
    context_limit: usize,
    workflow: &str,
    decomposition_enabled: bool,
) -> (ContextAssemblyPlan, Vec<ContextEntryCandidate>) {
    let selection = super::disclosure::selection_context();
    let class = if selection.is_some() {
        OutputClass::Selection
    } else if workflow == "continuity_audit" {
        OutputClass::Analysis
    } else {
        OutputClass::Chat
    };
    super::budget::pack_candidates(
        &document.document_id,
        workflow,
        // Automatic section routes render a bounded target later. Packing against
        // the entire manuscript here would discard every permitted optional excerpt.
        if let Some((cost, _)) = selection {
            cost
        } else if decomposition_enabled {
            document.content.len().min(context_limit / 2)
        } else {
            document.content.len()
        },
        candidates,
        context_limit,
        class,
    )
}

/// Implements the prompt document text operation for Context assembly.
fn prompt_document_text(content: &str, using_open_editor_version: bool) -> String {
    if content.trim().is_empty() {
        if using_open_editor_version {
            OPEN_EDITOR_BLANK_CONTEXT.to_string()
        } else {
            DOCUMENT_BLANK_CONTEXT.to_string()
        }
    } else {
        content.to_string()
    }
}

/// Implements the count words operation for Context assembly.
fn count_words(content: &str) -> usize {
    content
        .split_whitespace()
        .filter(|word| word.chars().any(|character| character.is_alphanumeric()))
        .count()
}

/// Implements the count scenes operation for Context assembly.
fn count_scenes(content: &str) -> usize {
    crate::services::document_store::word_and_scene_counts::scene_count(content)
}

/// Implements the required text operation for Context assembly.
fn required_text(value: &str, message: &str) -> Result<String, String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        Err(message.to_string())
    } else {
        Ok(trimmed.to_string())
    }
}
