//! Draft one insertion at an approved cursor. Nothing in this workflow mutates the
//! manuscript, searches for another target or follows a provider-supplied source request.
use super::{
    budget, disclosure,
    instruction_packs::instruction_pack_for_workflow,
    model_client,
    model_connection_profiles::{send_chat_completion_with_options, ChatCompletionOptions},
    operations,
    scene_scope::cursor_byte,
};
use crate::{
    models::{
        ai_harness_assistant_chat::{
            AssistantActiveDocument, AssistantModelMessage, AssistantPreparedRequest,
        },
        ai_harness_selection_edit::{
            ContinueRequest, InlineSelectionSuggestion, InlineSelectionSuggestionHunk,
            SelectionEditResponse,
        },
        context::OutputClass,
        model_profile::ModelProfile,
        structured_response::StructuredResponse,
    },
    services::{
        document_store::word_and_scene_counts::word_count,
        project_store::project_lifecycle::read_workspace_with_check,
    },
};
use serde::Deserialize;
use serde_json::json;
use std::path::Path;

const REPAIR: &str = "\n\nReturn one valid JSON continuation as specified. Keep within the maximum word count. Provide only new prose in replacement_text, never a range, context request or replacement of existing prose. Stop before any sentence already printed after [cursor]. Do not include that sentence, even as the ending of a new paragraph.";

const REPEAT_WARNING: &str =
    "This insertion repeats the following sentence. Check whether the repetition is intentional.";

/// Only this action can supply prose. Reject even plausible replacement coordinates
/// rather than treating them as alternative instructions about the insertion point.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Insertion {
    #[serde(alias = "type")]
    action_type: String,
    replacement_text: String,
}

/// Parse the envelope strictly. Advisory text, raw prose and malformed tool calls
/// never become edits through a generic response recovery path.
fn inserted_text(raw: &str, max_words: usize) -> Option<String> {
    let mut reply: StructuredResponse = serde_json::from_str(raw).ok()?;
    if reply.workflow != "continue"
        || reply.status != "success"
        || !reply.errors.is_empty()
        || reply.proposed_actions.len() != 1
    {
        return None;
    }
    let action: Insertion = serde_json::from_value(reply.proposed_actions.pop()?).ok()?;
    let text = action.replacement_text;
    if action.action_type != "stage_manuscript_text"
        || text.trim().is_empty()
        || text.len() > 24_000
        || word_count(&text) > max_words
        || text.contains("[cursor]")
        || text.chars().any(|ch| ch.is_control() && !matches!(ch, '\r' | '\n' | '\t'))
    {
        return None;
    }
    Some(text)
}

/// Use the nearest preceding line ending, or the first following one at the
/// beginning of a chapter. Whitespace on either side of the insertion is untouched.
fn local_endings(source: &str, at: usize, text: &str) -> String {
    let newline = source[..at]
        .rfind(['\r', '\n'])
        .or_else(|| source[at..].find(['\r', '\n']).map(|n| at + n));
    let ending = match newline {
        Some(n) if source[n..].starts_with("\r\n") || source[..=n].ends_with("\r\n") => "\r\n",
        Some(n) if source[n..].starts_with('\r') => "\r",
        _ => "\n",
    };
    text.replace("\r\n", "\n").replace('\r', "\n").replace('\n', ending)
}

/// Only join complete Latin-style sentences. Leave spacing inside a word,
/// decimals, initialisms, markup, dialogue marks and paired punctuation alone.
fn needs_sentence_space(left: &str, right: &str) -> bool {
    if !right.chars().next().is_some_and(char::is_uppercase) {
        return false;
    }
    let Some(stem) = left.strip_suffix(['.', '!', '?']) else { return false };
    let mut chars = stem.chars().rev();
    chars.next().is_some_and(char::is_alphabetic) && chars.next().is_some_and(char::is_alphabetic)
}

/// Insert only where a boundary is unambiguous. Never rewrite either neighbor.
fn join_sentences(before: &str, mut insertion: String, after: &str) -> String {
    if needs_sentence_space(before, &insertion) {
        insertion.insert(0, ' ');
    }
    if needs_sentence_space(&insertion, after) {
        insertion.push(' ');
    }
    insertion
}

/// Compare a proposal's closing sentence with the next actual sentence. Require
/// a complete verbatim suffix, not just a shared name or phrase. Longer-range
/// similarities are reviewed separately in the editor.
fn repeats_next(insertion: &str, following: &str) -> bool {
    let following = following.trim_start();
    let Some(end) = following.find(['.', '!', '?']) else { return false };
    let sentence = &following[..=end];
    if word_count(sentence) < 3 || sentence.chars().count() < 12 {
        return false;
    }
    let Some(prefix) = insertion.trim_end().strip_suffix(sentence) else { return false };
    prefix.trim().is_empty()
        || (prefix.ends_with(char::is_whitespace)
            && prefix.trim_end().ends_with(['.', '!', '?', '”', '"']))
}

/// Render only the frozen excerpt, explicit brief, guidance and approved evidence.
/// The complete loaded document stays local for identity and line-ending checks.
pub(super) fn prepare(
    request: &ContinueRequest,
    profile: &ModelProfile,
    approved: &[crate::models::context_pin_context_entries::ContextEntryCandidate],
) -> Result<AssistantPreparedRequest, String> {
    let pack = instruction_pack_for_workflow("continue")?;
    let (cost, excerpt) = disclosure::selection_context().ok_or("preview_required")?;
    let brief = request.edit.instruction.as_deref().unwrap_or_default();
    let guidance = disclosure::writing_guidance().unwrap_or_default();
    let doc = &request.edit.loaded_document;
    let (mut context_plan, mut context_candidates) = budget::pack_candidates(
        &doc.document_id,
        "continue",
        cost.saturating_add(brief.len()).saturating_add(guidance.len()),
        approved,
        profile.context_limit,
        OutputClass::Selection,
    );
    let mut messages =
        vec![AssistantModelMessage { role: "system".into(), content: pack.system_prompt }];
    budget::fit_rendered(
        &mut context_plan,
        &mut messages,
        &mut context_candidates,
        OutputClass::Selection,
        ChatCompletionOptions::selection_edit(profile).max_tokens,
        |evidence| {
            format!(
            "Author brief:\n{brief}\n\nApproved writing guidance:\n{guidance}\n\nRead-only evidence:\n{evidence}\n\nRead-only manuscript excerpt. Insert only at [cursor]:\n{excerpt}\n\nMaximum {} words.",request.max_words)
        },
    );
    Ok(AssistantPreparedRequest {
        workflow: "continue".into(),
        instruction_template_id: pack.template.id,
        model_profile_id: Some(profile.id.clone()),
        model_profile_name: Some(profile.name.clone()),
        model_name: Some(profile.model_name.clone()),
        active_document: AssistantActiveDocument {
            story_id: doc.story_id.clone(),
            document_id: doc.document_id.clone(),
            title: doc.title.clone(),
            excerpt,
            word_count: doc.word_count,
            scene_count: doc.scene_count,
        },
        document_catalog: Vec::new(),
        context_plan,
        context_candidates,
        messages,
    })
}

/// Draft once, with at most one format/length repair using exactly the same
/// approved sources. Model retries, Stop and deadlines all share the operation.
pub async fn continue_from_cursor(
    request: ContinueRequest,
) -> Result<SelectionEditResponse, String> {
    operations::checkpoint()?;
    let profile = disclosure::pinned_profile().ok_or("preview_required")?;
    let edit = &request.edit;
    let doc = &edit.loaded_document;
    if edit.workflow != "continue"
        || doc.story_id == "world-entry"
        || edit.story_id.as_ref().is_some_and(|s| s != &doc.story_id)
        || edit.document_id.as_ref().is_some_and(|d| d != &doc.document_id)
        || !(1..=500).contains(&request.max_words)
    {
        return Err("invalid_cursor".into());
    }
    let byte = cursor_byte(&doc.content, &edit.selection)?;
    let workspace =
        read_workspace_with_check(Path::new(&edit.project_path), &operations::checkpoint)?;
    let options = ChatCompletionOptions {
        temperature: profile.temperature_defaults.drafting,
        ..ChatCompletionOptions::selection_edit(&profile)
    };
    let approved = disclosure::approved_candidates().ok_or("preview_required")?;
    let mut prepared_request = prepare(&request, &profile, &approved)?;
    // The approval dialog can explain a shortfall. Execution must stop before the first call.
    prepared_request.context_plan.budget.as_ref().ok_or("budget_exceeded")?.require_fit()?;
    let after = &doc.content[byte..];
    let shared_after = after.get(..disclosure::following_bytes()).unwrap_or_default();
    let mut repeated = None;
    for attempt in 0..2 {
        operations::checkpoint()?;
        if attempt == 1 {
            // No reranking, added sources or reproduction of model-controlled content.
            prepared_request
                .messages
                .last_mut()
                .ok_or("invalid_ai_request")?
                .content
                .push_str(REPAIR);
            let plan = budget::rendered_budget(
                profile.context_limit,
                &prepared_request.messages,
                OutputClass::Selection,
                options.max_tokens,
            )?;
            plan.require_fit()?;
            prepared_request.context_plan.estimated_input_tokens = plan.input;
            prepared_request.context_plan.budget = Some(plan);
        }
        let raw = model_client::phase(
            "continue",
            None,
            send_chat_completion_with_options(&profile, &prepared_request.messages, options),
        )
        .await?;
        operations::checkpoint()?;
        let text = inserted_text(&raw, request.max_words);
        if attempt == 0 && text.as_deref().is_some_and(|value| repeats_next(value, shared_after)) {
            // A likely echo merits one retry only if that source was already shared.
            // Never strip a model paragraph or give a hidden suffix away via a retry.
            repeated = text;
            continue;
        }
        let Some(text) = text.or_else(|| repeated.clone()) else { continue };
        let insertion =
            join_sentences(&doc.content[..byte], local_endings(&doc.content, byte, &text), after);
        let mut warnings = Vec::new();
        if attempt == 1 {
            warnings.push(if repeated.is_some() {
                "The first proposal repeated the following sentence and was retried.".into()
            } else {
                "The first proposal failed validation and was retried.".into()
            });
        }
        // Hidden prose affects only local review, never the provider request.
        let nearby =
            after.get(..after.floor_char_boundary(after.len().min(2048))).unwrap_or_default();
        let duplicate = repeats_next(&insertion, nearby);
        if duplicate {
            warnings.push(REPEAT_WARNING.into());
        }
        let offset = edit.selection.start;
        let id = format!("continue_{}", uuid::Uuid::new_v4());
        let suggestion = InlineSelectionSuggestion {
            id: id.clone(),
            workflow: "continue".into(),
            title: "Continue from cursor".into(),
            explanation: if duplicate {
                REPEAT_WARNING
            } else {
                "Review the proposed insertion before adding it to the manuscript."
            }
            .into(),
            range_start: offset,
            range_end: offset,
            original_text: String::new(),
            replacement_text: insertion.clone(),
            hunks: vec![InlineSelectionSuggestionHunk {
                id: format!("{id}_hunk_1"),
                range_start: offset,
                range_end: offset,
                original_text: String::new(),
                replacement_text: insertion.clone(),
                status: "pending".into(),
            }],
        };
        // Never let provider metadata manufacture evidence, a destination, or a second action.
        let mut metadata =
            json!({"word_count":word_count(&insertion),"max_words":request.max_words});
        disclosure::attach_evidence(&mut metadata, &prepared_request.context_candidates);
        let parsed_response = StructuredResponse {
            workflow: "continue".into(),
            status: "success".into(),
            user_visible_text: "Insertion ready for review.".into(),
            proposed_actions: vec![
                json!({"action_type":"stage_manuscript_text","replacement_text":insertion}),
            ],
            metadata,
            warnings,
            errors: vec![],
        };
        operations::checkpoint()?;
        return Ok(SelectionEditResponse {
            parsed_response,
            prepared_request,
            retrieval_steps: Vec::new(),
            suggestion,
            workspace,
        });
    }
    Err("invalid_edit: No valid insertion within the approved word limit was returned.".into())
}
