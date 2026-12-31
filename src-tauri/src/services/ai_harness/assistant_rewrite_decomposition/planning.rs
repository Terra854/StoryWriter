//! Shared section costing for the reviewed preview, authorization and actual broad rewrite.
use super::*;
use crate::models::ai_harness_assistant_chat::CreativeAction;

/// The author's own question must identify a whole-document rewrite. A reused answer,
/// selection attachment or advice action must never promote a local request to a rewrite.
pub(crate) fn explicit_broad_revision(request: &AssistantChatRequest) -> bool {
    if request.selection_attachment.is_some()
        || request.story_id.as_deref() == Some("world-entry")
        || request.loaded_document.as_ref().is_some_and(|doc| doc.story_id == "world-entry")
        || request.creative.as_ref().map(|r| r.action) != Some(CreativeAction::Revise)
    {
        return false;
    }
    // Match the scope in the same affirmative clause as the edit, so a sentence like
    // "Do not rewrite the whole chapter, just revise this line" stays a local request.
    let question = request.question.to_lowercase().replace(" but ", ",");
    question.split(['.', '!', '?', ',', ';', ':', '\n']).any(|clause| {
        if !super::super::assistant_chat::question_requests_document_wide_edit(clause) {
            return false;
        }
        let words = clause.split_whitespace().collect::<Vec<_>>();
        words.iter().enumerate().any(|(i, verb)| {
            if !matches!(*verb, "rewrite" | "revise" | "revamp" | "rework" | "retcon" | "edit" | "polish" | "tighten" | "expand" | "shorten") {
                return false;
            }
            let target = match &words[i + 1..] {
                ["the" | "this" | "my", rest @ ..] => rest,
                rest => rest,
            };
            let rest = match target {
                ["whole" | "entire" | "full", "chapter" | "manuscript" | "story" | "document" | "text", rest @ ..] => rest,
                ["chapter" | "story", rest @ ..] if matches!(*verb,"rewrite" | "revamp" | "rework" | "retcon") => rest,
                _ => return false,
            };
            // Avoid matching "rewrite the chapter title" or "the chapter opening".
            matches!(rest.first().copied(), None | Some("to" | "so" | "and" | "as" | "with" | "without" | "from" | "in" | "using" | "for" | "while" | "but"))
        })
    })
}

/// The section count controls the send budget. Derive it from the exact same mandatory
/// source bytes at all stages, including the complete approved guide and any quoted reuse.
pub(super) fn targets(
    content: &str,
    request: &AssistantChatRequest,
    limit: usize,
    candidates: &[ContextEntryCandidate],
    guidance: Option<&str>,
) -> Result<Vec<DocumentSection>, String> {
    let pinned = candidates
        .iter()
        .filter(|c| super::super::budget::required(c))
        .fold(0usize, |n, c| n.saturating_add(c.content.len()));
    let question_bytes = request
        .question
        .trim()
        .len()
        .saturating_add(super::super::assistant_chat::creative::brief(request).len())
        .saturating_add(guidance.map_or(0, str::len));
    let allowance = rewrite_section_allowance(limit, question_bytes, pinned);
    // Reject impossible workloads before allocating a target per byte in a near-full window.
    if allowance > 0 && content.len() > allowance.saturating_mul(62) {
        return Err(
            "attempt_limit: narrow the proposed rewrite or use a larger verified window".into()
        );
    }
    let mut sections = Vec::new();
    // Recognize front matter and dividers on the intact manuscript. Splitting first could
    // turn a long divider or a YAML value into editable prose when it crosses a byte limit.
    let spans = crate::services::document_store::scene_boundaries::ranges(content);
    let (mut cursor, mut scalar, mut utf16) = (0, 0, 0);
    for (index, span) in spans.iter().enumerate() {
        let prefix = &content[cursor..span.start];
        scalar += prefix.chars().count();
        utf16 += prefix.encode_utf16().count();
        cursor = span.start;
        for mut section in bounded_sections(&content[span.clone()], allowance)? {
            if section.text.trim().is_empty() {
                continue;
            }
            if sections.len() >= 62 {
                return Err(
                    "attempt_limit: narrow the proposed rewrite or use a larger verified window"
                        .into(),
                );
            }
            section.id = format!("section-{}", sections.len() + 1);
            if spans.len() > 1 && section.title == "Document" {
                section.title = format!("Scene {}", index + 1);
            }
            section.range_start += scalar;
            section.range_end += scalar;
            section.utf16_start += utf16;
            section.utf16_end += utf16;
            sections.push(section);
        }
    }
    Ok(sections)
}

/// Preflight the semantic contract without consulting a project, provider or unreviewed prose.
pub(crate) fn planned_rewrite_budget(
    request: &AssistantChatRequest,
    profile: &ModelProfile,
    catalog: &[AssistantAvailableDocument],
    candidates: &[ContextEntryCandidate],
    guidance: Option<&str>,
) -> Result<(usize, TokenBudget, Vec<ContextEntryCandidate>), String> {
    let loaded = request.loaded_document.as_ref().ok_or("target_required")?;
    let document = super::super::context_assembly::loaded_document_content(request, loaded)?;
    let window = profile.context_limit;
    let (mut plan, mut candidates) = super::super::context_assembly::build_context_plan(
        &document,
        candidates,
        window,
        WORKFLOW,
        profile.decomposition_enabled,
    );
    let sections = targets(&document.content, request, window, &candidates, guidance)?;
    if sections.is_empty() {
        return Err("empty_target: there is no text to rewrite".into());
    }
    render_phase(
        "semantic-contract",
        request,
        &document.title,
        catalog,
        &mut plan,
        &mut candidates,
        Some(profile),
        vec![sections_catalog_block(&sections)],
        guidance,
    );
    Ok((sections.len(), plan.budget.ok_or("budget_exceeded: unknown rewrite cost")?, candidates))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Use a single unbroken scene to force byte partitions independent of heading rules.
    fn fixture() -> AssistantChatRequest {
        serde_json::from_value(json!({
            "project_path":"unused","question":"Rewrite the entire chapter.",
            "creative":{"action":"revise","focus":"general","reuse":{"label":"Idea","text":"Rewrite the chapter."}},
            "loaded_document":{"story_id":"s","document_id":"d","title":"Opening",
                "content":"a".repeat(10000),"word_count":1,"scene_count":1}
        })).unwrap()
    }

    /// Reused instructions and local edits must not grant permission for a whole-document edit.
    #[test]
    fn scope_must_come_from_affirmative_revision_instructions() {
        let mut request = fixture();
        assert!(explicit_broad_revision(&request));
        for local in [
            "Rewrite this sentence.",
            "Rewrite the chapter title.",
            "Make major changes to this sentence.",
            "Do not rewrite the whole chapter, just revise this sentence.",
            "Polish the first line of the entire chapter.",
        ] {
            request.question = local.into();
            assert!(!explicit_broad_revision(&request), "{local}");
        }
        request.question = "Rewrite the entire chapter.".into();
        for action in [CreativeAction::Ask, CreativeAction::Explore] {
            request.creative.as_mut().unwrap().action = action;
            assert!(!explicit_broad_revision(&request));
        }
    }

    /// Structural text is never itself a target, even when longer than a model window.
    #[test]
    fn front_matter_and_oversized_dividers_are_outside_the_editable_targets() {
        let request = fixture();
        let source = format!(
            "---\r\ntitle: {}\r\n---\r\nFirst 🌙.\r\n{}\r\nLast.",
            "x".repeat(8000),
            "*".repeat(8000)
        );
        let sections = targets(&source, &request, 16384, &[], None).unwrap();
        assert_eq!(sections.len(), 2);
        assert_eq!(sections[0].text, "First 🌙.");
        assert_eq!(sections[1].text, "Last.");
        assert_eq!(sections[1].utf16_start, source.encode_utf16().count() - 5);
    }

    /// Byte-heavy approved guidance reduces the actual allowance and raises the preview count.
    #[test]
    fn preview_and_execution_charge_guide_bytes_for_the_same_targets() {
        let request = fixture();
        let profile: ModelProfile = serde_json::from_value(json!({
            "id":"offline","name":"Fixture","request_mode":"chat",
            "model_service_address":"https://fixture.invalid/v1","model_name":"fixture",
            "context_limit":16384,"decomposition_enabled":true
        }))
        .unwrap();
        let bare = planned_rewrite_budget(&request, &profile, &[], &[], None).unwrap();
        let guide = "☀".repeat(2000);
        let guided = planned_rewrite_budget(&request, &profile, &[], &[], Some(&guide)).unwrap();
        let content = &request.loaded_document.as_ref().unwrap().content;
        let sections =
            targets(content, &request, profile.context_limit, &[], Some(&guide)).unwrap();
        assert_eq!(guided.0, sections.len());
        assert!(guided.0 > bare.0);
        assert!(guided.1.input >= bare.1.input + guide.len());
    }
}
