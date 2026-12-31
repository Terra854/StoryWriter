//! Bind each model result to its app-planned source span. Never resolve a repeated passage
//! by prose alone or let a transport envelope supply the rewritten prose.
use super::*;
use crate::services::document_store::scene_boundaries;

/// Outer whitespace, front matter and scene separators belong to the manuscript. A model
/// may echo those framing bytes or omit them, but it cannot create another editable scene.
fn prose(text: &str) -> Result<&str, String> {
    let spans = scene_boundaries::scan(text, |_, _, _, _| {});
    let [span] = spans.as_slice() else {
        return Err("Expected one nonempty scene fragment.".into());
    };
    let core = text[span.clone()].trim();
    if core.is_empty() {
        return Err("Empty scene fragment.".into());
    }
    Ok(core)
}

/// Preserve existing line terminators by ordinal, using the last local style for new lines.
fn restore_breaks(replacement: &str, source: &str, manuscript: &str) -> String {
    let mut source_breaks = source.match_indices(['\r', '\n']).filter_map(|(at, line)| {
        if line == "\r" && source[at..].starts_with("\r\n") {
            Some("\r\n")
        } else if line == "\n" && source[..at].ends_with('\r') {
            None
        } else {
            Some(line)
        }
    });
    // A final single-line scene may have no local terminator to sample.
    let mut style = match manuscript.find(['\r', '\n']) {
        Some(at) if manuscript[at..].starts_with("\r\n") => "\r\n",
        Some(at) if manuscript[at..].starts_with('\r') => "\r",
        _ => "\n",
    };
    let normalized = replacement.replace("\r\n", "\n").replace('\r', "\n");
    let mut lines = normalized.split('\n');
    let mut result = lines.next().unwrap_or_default().to_owned();
    for line in lines {
        style = source_breaks.next().unwrap_or(style);
        result.push_str(style);
        result.push_str(line);
    }
    result
}

/// Reject clear service messages even when their wording is prose or follows an echoed title.
fn appears_to_be_control_text(text: &str) -> bool {
    let first = text
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.starts_with('#'))
        .unwrap_or("");
    let lower = first.to_lowercase().replace('’', "'");
    first.is_empty()
        || first.starts_with(['{', '[', '}'])
        || text.contains("\"proposed_actions\"")
        || text.contains("\"stage_manuscript_text\"")
        || text.contains("\"workflow\"")
        || [
            "i cannot ",
            "i can't ",
            "i am unable to ",
            "i'm unable to ",
            "i'm sorry",
            "i am sorry",
            "i apologize",
            "i decline",
            "i must refuse",
            "i'm afraid i can't",
            "sorry,",
            "as an ai",
            "i won't assist",
            "i won't help",
            "i must decline",
            "i have to decline",
            "here's the revised",
            "here is the revised",
            "here's the rewritten",
            "here is the rewritten",
            "could you clarify",
            "please provide the",
            "could not parse broad rewrite",
            "<think>",
            "error:",
        ]
        .iter()
        .any(|marker| lower.starts_with(marker))
}

/// An unstructured reply is recoverable only from the actual raw Markdown. A structured
/// failure or the explanatory user_visible_text field never qualifies as a replacement.
fn proposed_action(raw: &str) -> Result<(Value, bool), String> {
    let trimmed = raw.trim();
    let body = if let Some(fenced) = trimmed.strip_prefix("```") {
        let (language, body) = fenced.split_once('\n').ok_or("Incomplete fenced response.")?;
        let body = body.strip_suffix("```").ok_or("Incomplete fenced response.")?.trim();
        if language.trim().eq_ignore_ascii_case("json") && !body.starts_with('{') {
            return Err("Malformed JSON edit.".into());
        }
        if !matches!(
            language.trim().to_ascii_lowercase().as_str(),
            "" | "markdown" | "md" | "text" | "json"
        ) {
            return Err("Expected Markdown or a staged edit.".into());
        }
        body
    } else {
        trimmed
    };
    if body.starts_with('{') {
        let response: StructuredResponse =
            serde_json::from_str(body).map_err(|_| "Malformed section edit.")?;
        if response.workflow != WORKFLOW
            || response.status != "success"
            || !response.errors.is_empty()
            || response.proposed_actions.len() != 1
            || action_type(&response.proposed_actions[0]) != "stage_manuscript_text"
        {
            return Err("Expected a successful response with exactly one section edit and no other actions.".into());
        }
        return Ok((response.proposed_actions.into_iter().next().unwrap(), false));
    }
    if body.split_whitespace().count() < 3
        || body.starts_with(['[', '}'])
        || body.contains("```")
        || body.contains("\"action_type\"")
        || body.contains("\"replacement_text\"")
        || body.contains("\"user_visible_text\"")
    {
        return Err("Expected only the complete revised prose.".into());
    }
    Ok((json!({"action_type":"stage_manuscript_text","replacement_text":body}), true))
}

/// Canonicalize coordinates from the frozen section and check the resulting editor hunk
/// against both its exact source and its app-owned UTF-16 range before adding it to a batch.
pub(super) fn review_action(
    document: &ProjectDocumentContent,
    section: &DocumentSection,
    raw: &str,
    warnings: &mut Vec<String>,
) -> Result<Value, String> {
    let (mut action, plain) = proposed_action(raw)?;
    // The planner already excluded structural bytes using the complete raw manuscript.
    let source = section.text.trim();
    let replacement = string_field(
        &action,
        &["replacement_text", "replacementText", "new_text", "newText", "revised_text"],
    )
    .ok_or("Section edit needs replacement text.")?;
    let candidate = prose(&replacement)?;
    if appears_to_be_control_text(candidate)
        || (source.starts_with('#') && !candidate.starts_with('#'))
    {
        return Err(
            "Return revised prose, preserving the heading and omitting service messages.".into()
        );
    }
    let offset = source.as_ptr() as usize - section.text.as_ptr() as usize;
    let start = section.utf16_start + section.text[..offset].encode_utf16().count();
    let end = start + source.encode_utf16().count();
    // Never let a model-supplied field take precedence over the app's selected occurrence.
    let object = action.as_object_mut().ok_or("Expected an edit object.")?;
    for key in [
        "targetRange",
        "source_range",
        "sourceRange",
        "range",
        "range_start",
        "range_end",
        "rangeStart",
        "rangeEnd",
        "start",
        "end",
        "from",
        "to",
    ] {
        object.remove(key);
    }
    object.insert("target_range".into(), json!({"start":start,"end":end}));
    object.insert("original_text".into(), json!(source));
    object.insert(
        "replacement_text".into(),
        json!(restore_breaks(candidate, &section.text[offset..], &document.content)),
    );
    let mut response = StructuredResponse {
        workflow: WORKFLOW.to_string(),
        status: "success".into(),
        user_visible_text: "Validating section edit.".into(),
        proposed_actions: vec![action.clone()],
        metadata: json!({}),
        warnings: vec![],
        errors: vec![],
    };
    let staged = staged_edit_from_response(document, &mut response, false).ok_or_else(|| {
        response.errors.last().cloned().unwrap_or_else(|| "Invalid section edit.".into())
    })?;
    let [hunk] = staged.hunks.as_slice() else { return Err("Expected one complete edit.".into()) };
    if hunk.range_start != start
        || hunk.range_end != end
        || hunk.original_text != source
        || end > section.utf16_end
    {
        return Err("Section edit did not match the planned source.".into());
    }
    if plain {
        warnings.push(format!(
            "Recovered prose-only response as a bounded replacement for {}.",
            section.id
        ));
    }
    Ok(action)
}
