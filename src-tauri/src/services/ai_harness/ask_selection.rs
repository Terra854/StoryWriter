//! Author-selected advice has a single bounded source. Project the reviewed excerpt before
//! assembling any prompts so ordinary chat retrieval cannot fall back to the complete chapter.
use super::{disclosure::Scope, memory_scope::Snapshot, scene_scope::SelectionPreview};
use crate::models::{
    ai_harness_assistant_chat::{
        AskSelectionAttachment, AskSelectionScope, AssistantLoadedDocument,
    },
    project_workspace::ProjectWorkspace,
    story_memory::{source_version, SourceDependency, SourceKey},
};
use crate::services::document_store::{
    scene_boundaries::ranges,
    word_and_scene_counts::{scene_count, word_count},
};
use serde_json::{json, Value};

/// Match only the specified UTF-16 occurrence. Even a unique occurrence elsewhere is stale.
fn excerpt(text: &str, attachment: &AskSelectionAttachment) -> Result<SelectionPreview, String> {
    let selected = super::text_edit::slice_by_utf16_range(text, attachment.start, attachment.end)
        .filter(|part| !part.trim().is_empty() && *part == attachment.text)
        .ok_or("stale_selection")?;
    let start = selected.as_ptr() as usize - text.as_ptr() as usize;
    let end = start + selected.len();
    if [start, end].iter().any(|&at| text[..at].ends_with('\r') && text[at..].starts_with('\n')) {
        return Err("invalid_selection_boundary".into());
    }
    let bounds = match attachment.scope {
        AskSelectionScope::Selection => Some(start..end),
        AskSelectionScope::Chapter => Some(0..text.len()),
        AskSelectionScope::Scene if attachment.story_id == "world-entry" => None,
        AskSelectionScope::Scene => {
            ranges(text).into_iter().find(|r| start >= r.start && end <= r.end)
        }
    };
    let needs_choice = bounds.is_none();
    let bounds = bounds.unwrap_or(start..end);
    Ok(SelectionPreview {
        raw_range: bounds.clone(),
        selected: selected.into(),
        before_bytes: start - bounds.start,
        after_bytes: bounds.end - end,
        excerpt: text[bounds].into(),
        needs_choice,
    })
}

/// Both preview and authorization repeat this check against the original editor snapshot.
/// The approval digest binds generation, exact input body and the permitted excerpt.
pub(super) fn freeze(
    workspace: &ProjectWorkspace,
    scope: &Scope,
    input: &mut Value,
    story: &str,
    target: &str,
) -> Result<Snapshot, String> {
    let attachment: AskSelectionAttachment =
        serde_json::from_value(input["selection_attachment"].clone())
            .map_err(|_| "invalid_selection")?;
    let mut draft: AssistantLoadedDocument =
        serde_json::from_value(input["loaded_document"].clone())
            .map_err(|_| "missing_selection_draft")?;
    let project = &workspace.project_id;
    let is_world = story == "world-entry";
    let owned = if is_world {
        workspace.world_entries.iter().any(|e| e.id == target && e.project_id == *project)
    } else {
        workspace.stories.iter().any(|s| s.id == story && s.project_id == *project)
            && workspace.documents.iter().any(|d| d.story_id == story && d.id == target)
    };
    if !owned
        || attachment.project_id != *project
        || attachment.story_id != story
        || attachment.document_id != target
        || draft.story_id != story
        || draft.document_id != target
        || input["story_id"] != story
        || input["document_id"] != target
    {
        return Err("stale_selection_owner".into());
    }
    let mut result = Snapshot::default();
    let source = SourceKey {
        project_id: project.clone(),
        kind: if is_world { "world_entry" } else { "manuscript" }.into(),
        story_id: (!is_world).then(|| story.into()),
        document_id: target.into(),
    };
    // A conflicting pin must be resolved explicitly. A selection never inherits the broader
    // research permission or any pinned body from a prior conversation.
    let other_pins = super::assistant_chat::build_document_catalog(workspace)
        .iter()
        .any(|doc| doc.pinned && (doc.story_id != story || doc.document_id != target))
        || scope.pinned_sources.iter().any(|key| key != &source)
        || input["context_documents"].as_array().into_iter().flatten().any(|doc| {
            doc["source"] == "pinned" && (doc["story_id"] != story || doc["document_id"] != target)
        });
    if other_pins {
        result
            .blockers
            .push("Other documents are pinned. Unpin them before asking about one passage.".into());
    }
    if !matches!(scope.mode.as_str(), "" | "active")
        || scope.excluded_sources.contains(&source)
        || scope.confirmed_only
        || scope.writing_guides.is_some()
    {
        return Err("invalid_selection_scope".into());
    }
    let preview = excerpt(&draft.content, &attachment)?;
    if preview.needs_choice {
        result.blockers.push(
            "The passage is outside a single scene. Choose Selection only or the whole chapter."
                .into(),
        );
    }
    // Preserve a version dependency without retaining the unapproved paragraphs in the
    // provider request or the preview response. This also detects changes outside the range.
    result.evidence.dependencies.push(SourceDependency {
        source: source.clone(),
        field: "body".into(),
        version: source_version(&draft.content),
        authority: None,
    });
    result.required_bytes = preview.bytes();
    draft.content.clone_from(&preview.excerpt);
    draft.word_count = word_count(&draft.content);
    draft.scene_count = scene_count(&draft.content);
    result.evidence.selection = Some(preview);
    result.included.push(json!({
        "source":source, "story_id":story, "document_id":target, "title":draft.title,
        "reason":"Reviewed Ask passage", "status":"selected"
    }));
    result.allowed.insert((story.into(), target.into()));
    input["loaded_document"] = json!(draft);
    input["loaded_context_documents"] = json!([]);
    input["context_documents"] = json!([]);
    input["conversation_turns"] = json!([]);
    input["sampling_mode"] = json!("editing");
    // Even if a stale composer has an ideation choice or follow-up, a selected passage is advice.
    input["creative"] = json!({"action":"ask","focus":"general"});
    Ok(result)
}

#[cfg(test)]
#[path = "ask_selection_tests.rs"]
mod tests;
