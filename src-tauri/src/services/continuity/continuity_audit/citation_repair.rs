//! One optional citation-only retry. It never resolves a provider lookup, repacks context,
//! replaces the proposed change, or treats an unsuccessful reply as a clean audit.
use super::*;

const REQUEST: &str = "\n\nCitation repair only. Use ONLY the exact sources and target already shown above. Do not request context. Return the same findings, quoting the exact affected manuscript passage and an independent loaded record with its source_id for a record_conflict, or both non-overlapping manuscript passages for an internal_contradiction. Omit unsupported corrections. Never invent evidence.";

/// Restrict repair to a missing second citation. An invented or ambiguous citation
/// is not permission to retrieve more material. Single observations need no retry.
fn missing<'a>(action: &'a Value, prepared: &ContinuityPreparedRequest) -> Option<(&'a str, bool)> {
    if action.get("conflicting_records").is_some() {
        return None;
    }
    let mut quotes = action["evidence"].as_array().into_iter().flatten();
    let first = quotes.next();
    if quotes.next().is_some() || first.is_some_and(finding_evidence::external) {
        return None;
    }
    let record = match action["claim_kind"].as_str() {
        Some("record_conflict") => true,
        Some("internal_contradiction") => false,
        Some(_) => return None,
        None if action.get("suggested_edit").is_some()
            || action.get("related_entry_ids").is_some()
            || action.get("related_fact_ids").is_some() =>
        {
            true
        }
        None => return None,
    };
    if record
        && !prepared.context_candidates.iter().any(|c| {
            matches!(c.item_type.as_str(), "world_entry" | "world_fact")
                && !c.content.trim().is_empty()
        })
    {
        return None;
    }
    let target = first
        .and_then(|v| v["quote"].as_str().or_else(|| v.as_str()))
        .or_else(|| action["suggested_edit"]["original_text"].as_str())
        .or_else(|| action["original_text"].as_str())?;
    verified_quote(&prepared.active_document.excerpt, target, "current", 0)?;
    Some((target, record))
}

/// Keep the exact prior messages and either fit the extra instruction or skip this
/// optional pass. Even a new approved source would change the meaning of this check.
pub(super) async fn retry(
    root: &Path,
    response: &StructuredResponse,
    prepared: &mut ContinuityPreparedRequest,
    next: usize,
    mocks: &[String],
    profile: Option<&ModelProfile>,
    section: Option<String>,
) -> Result<Option<StructuredResponse>, String> {
    if response.status != "success"
        || (!mocks.is_empty() && next >= mocks.len())
        || (mocks.is_empty() && profile.is_none())
        || !response.proposed_actions.iter().any(|a| missing(a, prepared).is_some())
    {
        return Ok(None);
    }
    let Some(original) = prepared.context_plan.budget.as_ref() else { return Ok(None) };
    let mut copy = prepared.clone();
    let Some(last) = copy.messages.last_mut() else { return Ok(None) };
    last.content.push_str(REQUEST);
    let mut plan = rendered_budget(
        original.window,
        &copy.messages,
        OutputClass::Analysis,
        Some(original.preferred),
    )?;
    if plan.require_fit().is_err() {
        return Ok(None);
    }
    plan.components.extend(original.components.iter().filter(|c| c.omitted.is_some()).cloned());
    copy.context_plan.estimated_input_tokens = plan.input;
    copy.context_plan.budget = Some(plan);
    operations::checkpoint()?;
    let reply = model_response_for_pass(next, mocks, profile, &copy, section).await;
    operations::checkpoint()?;
    *prepared = copy;
    let mut corrected = response.clone();
    corrected
        .warnings
        .push("Rechecked missing citations using only the original supplied passages.".into());
    let raw = match reply {
        Ok(raw) => raw,
        Err(error)
            if ["cancelled", "deadline_exceeded", "attempt_limit", "scope_changed"]
                .iter()
                .any(|s| error.contains(s)) =>
        {
            return Err(error)
        }
        Err(_) => return Ok(Some(corrected)),
    };
    // This validator rejects context requests and malformed envelopes. Keep the
    // prior issue if the provider changed its target or made the association ambiguous.
    let Ok(repair) = section_response(root, &raw) else { return Ok(Some(corrected)) };
    for action in &mut corrected.proposed_actions {
        let Some((target, record)) = missing(action, prepared) else { continue };
        let mut matches = repair.proposed_actions.iter().filter(|replacement| {
            let Some(items) = replacement["evidence"].as_array() else { return false };
            items.len() >= 2
                && items.iter().any(finding_evidence::external) == record
                && items.iter().any(|item| {
                    !finding_evidence::external(item)
                        && item["quote"]
                            .as_str()
                            .or_else(|| item.as_str())
                            .is_some_and(|q| q.contains(target))
                })
        });
        let Some(matched) = matches.next() else { continue };
        if matches.next().is_none() {
            action["evidence"] = matched["evidence"].clone();
        }
    }
    Ok(Some(corrected))
}
