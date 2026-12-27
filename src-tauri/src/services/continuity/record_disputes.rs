//! Keep disputes between loaded records separate from ordinary manuscript corrections.
use super::continuity_audit::verified_quote;
use crate::models::context_pin_context_entries::ContextEntryCandidate;
use crate::models::continuity_audit::ContinuityPreparedRequest;
use crate::models::structured_response::StructuredResponse;
use serde_json::{json, Value};

/// Older replies identify a disputed phrase and name the records only in prose.
/// Recover the pair only for parallel statements differing at one word inside that
/// phrase. A shared subject or a mention of two sources alone proves nothing.
fn parallel_records(action: &Value, candidates: &[ContextEntryCandidate]) -> Option<Value> {
    let fact = action["current_fact"].as_str()?.trim();
    let message = action["message"].as_str()?;
    if fact.is_empty() || fact.len() > 240 {
        return None;
    }
    let mut named = candidates.iter().filter(|entry| {
        entry.item_type == "world_entry"
            && !entry.title.is_empty()
            && message.contains(&entry.title)
    });
    let a = named.next()?;
    let b = named.next()?;
    if named.next().is_some() || a.title == b.title {
        return None;
    }
    let (matching, other) =
        match (contains_record_value(&a.content, fact), contains_record_value(&b.content, fact)) {
            (true, false) => (a, b),
            (false, true) => (b, a),
            _ => return None,
        };
    let boundaries = ['.', '!', '?', '\n'];
    let mut statements =
        matching.content.split(boundaries).filter(|sentence| contains_record_value(sentence, fact));
    let sentence = statements.next()?.trim();
    if statements.next().is_some() || sentence.matches(fact).count() != 1 {
        return None;
    }
    let (before, after) = sentence.split_once(fact)?;
    let mut alternatives = other.content.split(boundaries).filter_map(|line| {
        let value = line.trim().strip_prefix(before)?.strip_suffix(after)?;
        let words = value.split_whitespace();
        let expected = fact.split_whitespace();
        // Require at least three unchanged words and no insertions or deletions.
        (sentence.split_whitespace().count() >= 4
            && words.clone().count() == expected.clone().count()
            && words.zip(expected).filter(|(x, y)| x != y).count() == 1)
            .then_some(value)
    });
    let alternative = alternatives.next()?;
    alternatives.next().is_none().then(|| {
        json!([
            {"title":matching.id, "value":fact}, {"title":other.id, "value":alternative}
        ])
    })
}

/// A model can cite only the dissenting account. Check the exact sentence it
/// quoted against other records actually supplied to this pass. Never search
/// the catalog or turn a shared name alone into a dispute.
fn competing_account(action: &Value, request: &ContinuityPreparedRequest) -> Option<Value> {
    let items = action["evidence"].as_array()?;
    let mut local = items
        .iter()
        .filter(|i| !super::finding_evidence::external(i))
        .filter_map(|i| i["quote"].as_str().or_else(|| i.as_str()))
        .filter(|q| verified_quote(&request.active_document.excerpt, q, "current", 0).is_some());
    let draft = local.next()?;
    if local.next().is_some() {
        return None;
    }
    let entries = || request.context_candidates.iter().filter(|c| c.item_type == "world_entry");
    let mut records = Vec::new();
    for item in items {
        let (Some(id), Some(quote)) = (item["source_id"].as_str(), item["quote"].as_str()) else {
            continue;
        };
        let mut named = entries().filter(|c| id == c.id || id == super::finding_evidence::label(c));
        let Some(cited) = named.next() else { continue };
        if named.next().is_some()
            || quote.trim().is_empty()
            || cited.content.matches(quote).count() != 1
        {
            continue;
        }
        let breaks = ['.', '!', '?', '\n'];
        for line in quote.split(breaks).map(str::trim).filter(|s| !s.is_empty() && s.len() <= 512) {
            let words: Vec<_> = line.split_whitespace().collect();
            if words.len() < 5 {
                continue;
            }
            for other in entries().filter(|e| e.id != cited.id) {
                for sentence in
                    other.content.split(breaks).map(str::trim).filter(|s| s.len() <= 512)
                {
                    let alternative: Vec<_> = sentence.split_whitespace().collect();
                    if alternative.len() != words.len() {
                        continue;
                    }
                    let mut changes =
                        words.iter().zip(&alternative).enumerate().filter(|(_, (a, b))| a != b);
                    let Some((index, _)) = changes.next() else { continue };
                    // Require a shared subject and an exact phrase around the changed
                    // word. The draft can use a different tense from a reference book.
                    if index < 2
                        || changes.next().is_some()
                        || !contains_record_value(draft, &words[..2].join(" "))
                    {
                        continue;
                    }
                    let span = index - 1..(index + 2).min(words.len());
                    let a = words[span.clone()].join(" ");
                    let b = alternative[span].join(" ");
                    if !contains_record_value(draft, &b)
                        || contains_record_value(draft, &a)
                        || !contains_record_value(line, &a)
                        || !contains_record_value(sentence, &b)
                        || other.content.matches(&b).count() != 1
                        || cited.content.matches(&a).count() != 1
                    {
                        continue;
                    }
                    for (entry, value) in [(other, b), (cited, a)] {
                        let record = json!({"title":entry.id, "value":value});
                        if !records.contains(&record) {
                            records.push(record);
                        }
                    }
                }
            }
        }
    }
    // With three or more supplied accounts keep every citation for review.
    // Only a unique pair may produce a statement of agreement.
    (records.len() >= 2).then_some(Value::Array(records))
}

/// Compare whole words so a value like "ten" cannot match "often" or "10" match "100".
fn contains_record_value(text: &str, value: &str) -> bool {
    text.match_indices(value).any(|(start, _)| {
        !text[..start].ends_with(char::is_alphanumeric)
            && !text[start + value.len()..].starts_with(char::is_alphanumeric)
    })
}

/// Resolve model labels against only what this pass saw. Ambiguous titles, summaries
/// and paraphrased values cannot establish which account matches the quoted passage.
fn disputed_record<'a>(
    record: &'a Value,
    candidates: &'a [ContextEntryCandidate],
) -> Option<(&'a ContextEntryCandidate, &'a str)> {
    let title = record["title"].as_str()?.trim();
    let value = record["value"].as_str()?.trim();
    if title.is_empty() || value.is_empty() || value.len() > 240 {
        return None;
    }
    let mut matches = candidates.iter().filter(|entry| {
        entry.item_type == "world_entry"
            && (entry.title == title
                || entry.id == title
                || title.strip_prefix("world-entry:") == Some(&entry.id))
    });
    let entry = matches.next()?;
    (matches.next().is_none() && contains_record_value(&entry.content, value))
        .then_some((entry, value))
}

/// Leave conflicting authorities for the author. Only describe agreement when one
/// verified value occurs in the current manuscript quote and the other does not.
pub(super) fn review_record_disputes(
    request: &ContinuityPreparedRequest,
    response: &mut StructuredResponse,
) {
    for action in &mut response.proposed_actions {
        let records = action
            .get("conflicting_records")
            .filter(|r| r.as_array().is_some_and(|records| records.len() >= 2))
            .cloned()
            .or_else(|| parallel_records(action, &request.context_candidates))
            .or_else(|| competing_account(action, request));
        let Some(records) = records.as_ref().and_then(Value::as_array).filter(|r| r.len() >= 2)
        else {
            continue;
        };
        // Preserve the independently detected dispute through later issue validation.
        action["conflicting_records"] = json!(records);
        let pair = match records.as_slice() {
            [first, second] => disputed_record(first, &request.context_candidates)
                .zip(disputed_record(second, &request.context_candidates)),
            _ => None,
        };
        let mut message = "The reported disagreement between worldbuilding records could not be verified. Check the sources for this passage.".to_string();
        if let Some(((a, x), (b, y))) = pair.filter(|((a, x), (b, y))| a.id != b.id && x != y) {
            let quotes = action["evidence"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|item| item["quote"].as_str().or_else(|| item.as_str()))
                .filter(|q| {
                    verified_quote(&request.active_document.excerpt, q, "current", 0).is_some()
                })
                .collect::<Vec<_>>();
            let cited = |value| quotes.iter().any(|quote| contains_record_value(quote, value));
            message = match (cited(x), cited(y)) {
                (true, false) => format!(
                    "The draft agrees with {} ({x}) and differs from {} ({y}).",
                    a.title, b.title
                ),
                (false, true) => format!(
                    "The draft agrees with {} ({y}) and differs from {} ({x}).",
                    b.title, a.title
                ),
                _ => format!(
                    "Compare this passage with the differing accounts in {} ({x}) and {} ({y}).",
                    a.title, b.title
                ),
            };
            action["related_entry_ids"] = json!([a.id, b.id]);
        }
        action["message"] = json!(message);
        action["severity"] = json!("Warning");
        action["suggested_action"] =
            json!("Decide which record is authoritative before revising this passage.");
        action.as_object_mut().unwrap().remove("suggested_edit");
    }
}
