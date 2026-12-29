//! Bind extracted claims to the precise passages actually present in a single model pass.
//! Available catalog rows are labels, never proof of a manuscript or record value.
use crate::models::{
    context_pin_context_entries::ContextEntryCandidate,
    continuity_audit::{AuditCitation, ContinuityPreparedRequest},
    continuity_issue::ContinuityIssue,
    project_workspace::{ProjectDocumentContent, ProjectWorkspace},
    story_memory::{make_anchor, source_version, EvidenceAnchor, SourceDependency, SourceKey},
};
use crate::services::ai_harness::{disclosure, text_edit::find_unique_text_range};
use serde_json::Value;

/// A source label changes the lookup domain even if a local passage happens to match.
pub(super) fn external(item: &Value) -> bool {
    [
        "source_id",
        "source",
        "story_id",
        "document_id",
        "entry_id",
        "sourceId",
        "document_path",
        "source_key",
        "sourceKey",
        "project_id",
    ]
    .iter()
    .any(|field| item.get(*field).is_some())
}

/// Never resolve model-generated IDs as paths. Compare to opaque labels of supplied items.
pub(super) fn label(candidate: &ContextEntryCandidate) -> String {
    match candidate.item_type.as_str() {
        "world_entry" => format!("world-entry:{}", candidate.id),
        "document" | "manuscript" => format!("manuscript/{}", candidate.id.replacen(':', "/", 1)),
        kind => format!("{kind}/{}", candidate.id),
    }
}

/// Accept a qualified source key or a label copied directly from the evidence list.
fn matches_source(
    item: &Value,
    candidate: &ContextEntryCandidate,
    source: &SourceKey,
    field: &str,
) -> bool {
    if item["field"].as_str().is_some_and(|f| f != field) {
        return false;
    }
    if let Some(key) = item
        .get("source_key")
        .or_else(|| item.get("sourceKey"))
        .or_else(|| item.get("source").filter(|k| k.is_object()))
        .or_else(|| item.get("project_id").map(|_| item))
    {
        return serde_json::from_value::<SourceKey>(key.clone()).as_ref().ok() == Some(source);
    }
    if let Some(story) = item["story_id"].as_str() {
        return (source.story_id.as_deref() == Some(story)
            || (story == "world-entry" && source.kind == "world_entry"))
            && item["document_id"].as_str() == Some(source.document_id.as_str());
    }
    if let Some(id) = item["entry_id"].as_str() {
        return source.kind == "world_entry" && id == source.document_id;
    }
    let Some(id) = ["source_id", "source", "sourceId", "document_path", "document_id"]
        .iter()
        .find_map(|k| item[*k].as_str())
    else {
        return false;
    };
    id == label(candidate)
        || id == candidate.id
        || (source.kind == "world_entry" && id == format!("world_entry/{}", source.document_id))
}

/// Fixed excerpts retain the original full-field version and global offsets. Explicit
/// full-document follow-ups use the complete supplied body, including open drafts.
fn candidate_quote(
    workspace: &ProjectWorkspace,
    candidate: &ContextEntryCandidate,
    item: &Value,
    quote: &str,
) -> Option<EvidenceAnchor> {
    if quote.trim().is_empty() || !candidate.content.contains(quote) {
        return None;
    }
    let base = disclosure::candidate_anchor(candidate);
    let (source, field, text, offset) = if let Some(anchor) = base.as_ref() {
        (anchor.source.clone(), anchor.field.as_str(), anchor.quote.as_str(), anchor.start)
    } else {
        if matches!(
            candidate.content.as_str(),
            "[Open editor version is blank.]" | "[Document is blank.]"
        ) {
            return None;
        }
        let (kind, story, doc) = match candidate.item_type.as_str() {
            "world_entry" => ("world_entry", None, candidate.id.as_str()),
            "document" | "manuscript" => {
                let (story, id) = candidate.id.split_once(':')?;
                ("manuscript", Some(story.into()), id)
            }
            _ => return None,
        };
        (
            SourceKey {
                project_id: workspace.project_id.clone(),
                kind: kind.into(),
                story_id: story,
                document_id: doc.into(),
            },
            "body",
            candidate.content.as_str(),
            0,
        )
    };
    if !matches_source(item, candidate, &source, field) {
        return None;
    }
    let (start, end, _) = find_unique_text_range(text, quote, "Audit source").ok()?;
    let story_name = workspace
        .stories
        .iter()
        .find(|s| Some(&s.id) == source.story_id.as_ref())
        .map(|s| s.name.clone());
    let mut result = make_anchor(source, field, &candidate.title, story_name, text, start, end)?;
    if let Some(base) = base {
        result.version = base.version;
        result.start += offset;
        result.end += offset;
    }
    Some(result)
}

/// Verify an external reference against exactly one sent source, never its catalog summary.
fn external_quote(
    workspace: &ProjectWorkspace,
    prepared: &ContinuityPreparedRequest,
    item: &Value,
    quote: &str,
) -> Option<EvidenceAnchor> {
    let mut matching = prepared
        .context_candidates
        .iter()
        .filter_map(|c| candidate_quote(workspace, c, item, quote));
    let anchor = matching.next()?;
    matching.next().is_none().then_some(anchor)
}

/// A location is not proof. Re-evaluate the source shape both while binding a model
/// reply and when the UI returns a pending decision, even if it still says verified.
pub(super) fn has_proof(issue: &ContinuityIssue) -> bool {
    let Some(story) = issue.story_id.as_deref() else { return false };
    let Some(range) = issue.range.as_ref() else { return false };
    let Some(target) = issue.evidence.iter().find(|a| {
        a.source.kind == "manuscript"
            && a.field == "body"
            && a.source.document_id == issue.document_id
            && a.source.story_id.as_deref() == Some(story)
            && a.start == range.start
            && a.end == range.end
    }) else {
        return false;
    };
    if issue.evidence.iter().any(|a| {
        a.source.project_id != target.source.project_id
            || a.quote.trim().is_empty()
            || a.end.checked_sub(a.start) != Some(a.quote.encode_utf16().count())
    }) || issue.current_fact.as_ref().is_some_and(|v| v.is_empty() || !target.quote.contains(v))
    {
        return false;
    }
    if let Some(edit) = &issue.suggested_edit {
        let Some(at) = &edit.range else { return false };
        if at.start < target.start
            || at.end > target.end
            || at.end <= at.start
            || crate::services::ai_harness::text_edit::slice_by_utf16_range(
                &target.quote,
                at.start - target.start,
                at.end - target.start,
            ) != Some(edit.original_text.as_str())
        {
            return false;
        }
    }
    match issue.claim_kind.as_str() {
        "record_conflict" => {
            // The binder already reduced qualified labels to their owner or field.
            // Recheck those links when a pending decision crosses the UI boundary.
            let records = issue
                .evidence
                .iter()
                .filter(|a| {
                    matches!(a.source.kind.as_str(), "world_entry" | "world_fact")
                        && !a.field.trim().is_empty()
                })
                .collect::<Vec<_>>();
            !records.is_empty()
                && issue
                    .related_entry_ids
                    .iter()
                    .all(|id| records.iter().any(|a| &a.source.document_id == id))
                && issue.related_fact_ids.iter().all(|id| {
                    records.iter().any(|a| a.source.kind == "world_fact" && &a.field == id)
                })
        }
        "internal_contradiction" => {
            issue.related_entry_ids.is_empty()
                && issue.related_fact_ids.is_empty()
                && issue.evidence.iter().all(|a| a.source.kind == "manuscript" && a.field == "body")
                && issue.evidence.iter().any(|a| {
                    a.quote != target.quote
                        && (a.source != target.source
                            || a.end <= target.start
                            || target.end <= a.start)
                })
        }
        _ => false,
    }
}

/// Older providers may omit the tag. Infer only a proof type evident from the
/// supplied source domains. A tagged observation can never become a correction.
fn claim_kind(action: &Value, issue: &ContinuityIssue) -> &'static str {
    let record = !issue.related_entry_ids.is_empty()
        || !issue.related_fact_ids.is_empty()
        || issue
            .evidence
            .iter()
            .any(|a| matches!(a.source.kind.as_str(), "world_entry" | "world_fact"));
    match action.get("claim_kind").map(|v| v.as_str().unwrap_or("")) {
        Some("record_conflict") => "record_conflict",
        Some("internal_contradiction") => "internal_contradiction",
        Some("observation") => "observation",
        Some(_) => "unknown",
        None if record => "record_conflict",
        None if issue.evidence.len() >= 2 => "internal_contradiction",
        None => "observation",
    }
}

/// Enrich verified active ranges and external quotations with versioned owner identity.
/// Bare numbers, failed quotes and unsupported edits cannot create actionable evidence.
pub(super) fn bind(
    issue: &mut ContinuityIssue,
    action: &Value,
    citations: &[AuditCitation],
    document: &ProjectDocumentContent,
    workspace: &ProjectWorkspace,
    prepared: &ContinuityPreparedRequest,
) {
    let owner = SourceKey {
        project_id: workspace.project_id.clone(),
        kind: "manuscript".into(),
        story_id: Some(document.story_id.clone()),
        document_id: document.document_id.clone(),
    };
    let story_name =
        workspace.stories.iter().find(|s| s.id == document.story_id).map(|s| s.name.clone());
    let mut anchors = citations
        .iter()
        .filter_map(|c| {
            make_anchor(
                owner.clone(),
                "body",
                &document.title,
                story_name.clone(),
                &document.content,
                c.start,
                c.end,
            )
        })
        .collect::<Vec<_>>();
    let mut supported = !anchors.is_empty() && anchors.len() == citations.len();
    if let Some(fact) = issue.current_fact.as_ref() {
        supported &= !fact.is_empty() && anchors.iter().any(|a| a.quote.contains(fact));
    }
    for item in action["evidence"].as_array().into_iter().flatten() {
        let Some(quote) = item["quote"].as_str().or_else(|| item.as_str()) else {
            supported = false;
            continue;
        };
        if external(item) {
            if let Some(verified) = external_quote(workspace, prepared, item, quote) {
                anchors.push(verified);
            } else {
                supported = false;
            }
        } else if !anchors.iter().any(|a| a.source == owner && a.quote == quote) {
            supported = false;
        }
    }
    // Preserve independent links to the two values even when the authorities conflict.
    if let Some(records) = action["conflicting_records"].as_array() {
        for record in records {
            let (Some(title), Some(value)) = (record["title"].as_str(), record["value"].as_str())
            else {
                continue;
            };
            let mut entries = prepared.context_candidates.iter().filter(|c| {
                c.item_type == "world_entry"
                    && (c.title == title || c.id == title || label(c) == title)
            });
            let Some(entry) = entries.next() else {
                continue;
            };
            if entries.next().is_some() {
                continue;
            }
            if let Some(verified) =
                candidate_quote(workspace, entry, &serde_json::json!({"entry_id":entry.id}), value)
            {
                // The model may already have quoted this value within a longer passage.
                if !anchors.iter().any(|a| {
                    a.source == verified.source
                        && a.field == verified.field
                        && a.start <= verified.start
                        && a.end >= verified.end
                }) {
                    anchors.push(verified);
                }
            }
        }
    }
    anchors.sort();
    anchors.dedup();
    supported &=
        resolve_records(&mut issue.related_entry_ids, &mut issue.related_fact_ids, &anchors);
    let mut dependencies = anchors
        .iter()
        .map(|a| SourceDependency {
            authority: None,
            source: a.source.clone(),
            field: a.field.clone(),
            version: a.version.clone(),
        })
        .collect::<Vec<_>>();
    let approved = disclosure::approved_dependencies();
    // The active structure matters even for edits that cite no secondary passage.
    dependencies.extend(
        approved.iter().filter(|d| d.field == "scene_structure" && d.authority.is_none()).cloned(),
    );
    for anchor in &anchors {
        if anchor.source.kind == "world_fact" {
            // A note alias can make an accepted fact relevant to a particular name.
            // Recheck its parent metadata without introducing the note body.
            dependencies.extend(
                approved
                    .iter()
                    .filter(|d| {
                        d.field == "metadata"
                            && d.source.kind == "world_entry"
                            && d.source.project_id == anchor.source.project_id
                            && d.source.document_id == anchor.source.document_id
                    })
                    .cloned(),
            );
        }
        if anchor.source.kind == "world_entry" {
            if let Some(entry) =
                workspace.world_entries.iter().find(|e| e.id == anchor.source.document_id)
            {
                if !approved.iter().any(|d| d.source == anchor.source && d.field == "metadata") {
                    if let Ok(serialized) = serde_json::to_string(entry) {
                        dependencies.push(SourceDependency {
                            authority: None,
                            source: anchor.source.clone(),
                            field: "metadata".into(),
                            version: source_version(&serialized),
                        });
                    }
                }
            }
        }
        dependencies.extend(
            approved
                .iter()
                .filter(|d| {
                    d.source == anchor.source
                        && (matches!(d.field.as_str(), "metadata" | "scene_structure")
                            || d.field == anchor.field
                            || d.field == format!("metadata:{}", anchor.field))
                })
                .cloned(),
        );
    }
    dependencies.sort();
    dependencies.dedup();
    issue.evidence = anchors;
    issue.dependencies = dependencies;
    issue.claim_kind = claim_kind(action, issue).into();
    // An exact edit can supply a location, but never one of the two required quotes.
    let quoted = action["evidence"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|item| !external(item))
        .filter_map(|item| item["quote"].as_str().or_else(|| item.as_str()))
        .collect::<std::collections::HashSet<_>>();
    supported &= issue
        .evidence
        .iter()
        .filter(|a| a.source == owner)
        .all(|a| quoted.contains(a.quote.as_str()));
    supported &= has_proof(issue);
    issue.verification =
        if action["conflicting_records"].as_array().is_some_and(|r| r.len() >= 2) {
            "disputed"
        } else if supported {
            "verified"
        } else {
            "unverified"
        }
        .into();
    if issue.verification != "verified"
        || issue.suggested_edit.as_ref().is_some_and(|edit| {
            !edit.range.as_ref().is_some_and(|range| {
                citations.iter().any(|c| c.start <= range.start && c.end >= range.end)
            })
        })
    {
        issue.suggested_edit = None;
    }
    super::chronology::review(issue);
}

/// Resolve only labels reproduced from a verified quote. Never split a model ID
/// into guessed owner and field parts. Several quotes can refer to the same field.
fn resolve_records(
    entries: &mut [String],
    facts: &mut [String],
    anchors: &[EvidenceAnchor],
) -> bool {
    let mut quoted = std::collections::BTreeSet::new();
    for anchor in anchors {
        if anchor.source.kind == "world_fact" {
            quoted.insert((&anchor.source, &anchor.field));
        }
    }
    let resolve_fact = |id: &str, allow_bare: bool| {
        let mut matches = quoted.iter().filter(|(source, field)| {
            (allow_bare && id == field.as_str())
                || id == format!("world_fact/{}:{field}", source.document_id)
        });
        let first = matches.next()?;
        matches.next().is_none().then_some(first)
    };
    for entry in entries {
        if let Some((owner, _)) = resolve_fact(entry, false) {
            *entry = owner.document_id.clone();
        } else if let Some(anchor) = anchors.iter().find(|a| {
            let owner = &a.source.document_id;
            (a.source.kind.starts_with("world_") && entry == owner)
                || (a.source.kind == "world_entry"
                    && entry.strip_prefix("world-entry:") == Some(owner))
        }) {
            *entry = anchor.source.document_id.clone();
        } else {
            return false;
        }
    }
    for fact in facts {
        let Some((_, field)) = resolve_fact(fact, true) else { return false };
        *fact = field.to_string();
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Mirror the two equally named fields that can occur in different character records.
    fn lamp(owner: &str) -> EvidenceAnchor {
        let source = SourceKey {
            project_id: "estuary".into(),
            kind: "world_fact".into(),
            story_id: None,
            document_id: owner.into(),
        };
        make_anchor(source, "lamp", "World fact", None, "lantern color: blue, never green.", 0, 33)
            .unwrap()
    }

    /// The quoted field must identify the full label, even if only the entry list is populated.
    #[test]
    fn gemma_fact_labels_require_the_quoted_owner_and_field() {
        let mara = lamp("entry_mara");
        let other = lamp("entry_lee");
        let label = "world_fact/entry_mara:lamp";
        let mut entry = [label.to_owned()];
        assert!(resolve_records(&mut entry, &mut [], std::slice::from_ref(&mara)));
        assert_eq!(entry, ["entry_mara"]);
        assert!(!resolve_records(&mut [label.into()], &mut [], &[]));
        assert!(!resolve_records(&mut [label.into()], &mut [], std::slice::from_ref(&other)));
        assert!(!resolve_records(
            &mut ["world_fact/entry_mara:signal".into()],
            &mut [],
            std::slice::from_ref(&mara)
        ));
        let both = [mara, other];
        assert!(!resolve_records(&mut [], &mut ["lamp".into()], &both));
        let mut fact = [label.to_owned()];
        assert!(resolve_records(&mut [], &mut fact, &both));
        assert_eq!(fact, ["lamp"]);
    }
}
