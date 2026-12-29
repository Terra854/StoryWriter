//! Exercise the live audit's evidence boundary using disposable projects and scripted responses.
use super::continuity_audit::run_continuity_audit;
use crate::{
    models::continuity_audit::ContinuityAuditResponse, services::project_store::project_lifecycle,
};
use serde_json::{json, Value};

/// Supply both records as authorized excerpts, with a numeric disagreement in the same property.
fn review(summary: &str, actions: Vec<Value>, survey: &str) -> ContinuityAuditResponse {
    review_with_retry(summary, actions, survey, None, 1)
}

/// Supply a second scripted reply without contacting a provider or requesting new context.
fn review_with_retry(
    summary: &str,
    actions: Vec<Value>,
    survey: &str,
    retry: Option<Value>,
    max_passes: usize,
) -> ContinuityAuditResponse {
    let parent = tempfile::tempdir().unwrap();
    let project = project_lifecycle::create_project(parent.path(), "Estuary").unwrap();
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "West Pier had exactly six cranes.",
    )
    .unwrap();
    let reply = json!({"workflow":"continuity_audit","status":"success","user_visible_text":summary,
        "proposed_actions":actions,"metadata":{},"warnings":[],"errors":[]});
    let mut replies = vec![reply.to_string()];
    if let Some(action) = retry {
        let mut followup = reply;
        followup["proposed_actions"] = json!([action]);
        replies.push(followup.to_string());
    }
    let request=serde_json::from_value(json!({
        "project_path":project.path,"story_id":"story-main","document_id":"chapter-1","model_responses":replies,"max_passes":max_passes,
        "context_documents":[{"story_id":"world-entry","document_id":"survey"},{"story_id":"world-entry","document_id":"register"}],
        "loaded_context_documents":[
            {"story_id":"world-entry","document_id":"survey","title":"Survey","content":survey,"word_count":6,"scene_count":0},
            {"story_id":"world-entry","document_id":"register","title":"Register","content":"West Pier has exactly eight cranes.","word_count":6,"scene_count":0}
        ]
    })).unwrap();
    tauri::async_runtime::block_on(run_continuity_audit(request)).unwrap()
}

/// One cited register can obscure the other authorized account even with perfect quotations.
fn one_sided_claim() -> Value {
    json!({"action_type":"create_continuity_issue","severity":"High","message":"The register lists eight cranes.",
        "current_fact":"six cranes","evidence":[{"quote":"West Pier had exactly six cranes."},
            {"source_id":"world-entry:register","quote":"West Pier has exactly eight cranes."}],
        "suggested_edit":{"original_text":"six cranes","replacement_text":"eight cranes"}})
}

/// Telling the author to correct an unresolved dispute would silently choose a winner.
#[test]
fn one_sided_claim_checks_other_supplied_authorities() {
    let response =
        review("Review complete.", vec![one_sided_claim()], "West Pier has exactly six cranes.");
    let issue = &response.issues[0];
    assert_eq!(issue.verification, "disputed");
    assert_eq!(issue.severity, "Warning");
    assert!(issue.suggested_edit.is_none());
    assert_eq!(
        issue
            .evidence
            .iter()
            .filter(|a| a.source.kind == "world_entry")
            .map(|a| &a.source.document_id)
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        2
    );
    assert!(issue.message.contains("Survey") && issue.message.contains("Register"));
}

/// The second pass may add a missing quote, never a new record or a replacement.
#[test]
fn record_retry_obeys_the_pass_limit_and_original_scope() {
    let mut incomplete = one_sided_claim();
    incomplete["claim_kind"] = json!("record_conflict");
    incomplete["evidence"].as_array_mut().unwrap().pop();
    for (source, passes, supported) in
        [("register", 2, true), ("register", 1, false), ("unloaded", 2, false)]
    {
        let mut retry = one_sided_claim();
        retry["evidence"][1]["source_id"] = json!(format!("world-entry:{source}"));
        retry["suggested_edit"]["replacement_text"] = json!("nine cranes");
        let result = review_with_retry(
            "Review complete.",
            vec![incomplete.clone()],
            "East Pier has exactly six cranes.",
            Some(retry),
            passes,
        );
        let issue = &result.issues[0];
        assert_eq!(issue.verification == "verified", supported, "{issue:?}");
        assert_eq!(
            issue.suggested_edit.as_ref().map(|edit| edit.replacement_text.as_str()),
            supported.then_some("eight cranes")
        );
    }
}

/// Similar sentences about a different pier supply no authority for the current one.
#[test]
fn qualified_record_ids_require_a_real_matching_quote() {
    let mut claim = one_sided_claim();
    claim["related_entry_ids"] = json!(["world-entry:register"]);
    let other = "East Pier has exactly six cranes.";
    let response = review("Review complete.", vec![claim.clone()], other);
    let issue = &response.issues[0];
    assert_eq!(issue.verification, "verified");
    assert_eq!(issue.related_entry_ids, vec!["register"]);
    claim["evidence"].as_array_mut().unwrap().pop();
    let missing = review("Review complete.", vec![claim], other);
    assert_eq!(missing.issues[0].verification, "unverified");
    assert!(missing.issues[0].suggested_edit.is_none());
}

/// An intervening adjective should not turn a clean summary into a source-free accusation.
#[test]
fn clean_and_mixed_summary_claims_are_distinct() {
    let clean = review(
        "The manuscript is consistent and contains no internal contradictions.",
        vec![],
        "Registry.",
    );
    assert_eq!(clean.parsed_response.status, "success");
    let mixed = review(
        "No internal contradictions, but a conflict with the register remains.",
        vec![],
        "Registry.",
    );
    assert_eq!(mixed.parsed_response.status, "partial");
}

/// The edit target is useful for navigation but cannot stand in for corroboration.
#[test]
fn record_corrections_require_the_authorized_field_and_an_explicit_target() {
    let local = json!({"quote":"West Pier had exactly six cranes."});
    let external =
        json!({"source_id":"world-entry:register","quote":"West Pier has exactly eight cranes."});
    for (evidence, named, valid) in [
        (json!([]), false, false),
        (json!([local]), false, false),
        (json!([local]), true, false),
        (
            json!([local,{"source_id":"world-entry:register","quote":"This is invented."}]),
            true,
            false,
        ),
        (json!([local, external]), true, true),
        (json!([local,{"quote":"six cranes"}]), false, false),
        (
            json!([local,{"source_id":"world-entry:unavailable","quote":"West Pier has exactly eight cranes."}]),
            false,
            false,
        ),
    ] {
        let mut claim = one_sided_claim();
        claim["evidence"] = evidence;
        if named {
            claim["related_entry_ids"] = json!(["register"]);
        }
        let result = review("Review complete.", vec![claim], "East Pier has exactly six cranes.");
        let issue = &result.issues[0];
        assert!(issue.range.is_some());
        assert_eq!(issue.verification == "verified", valid, "{issue:?}");
        assert_eq!(issue.suggested_edit.is_some(), valid);
        assert_eq!(super::continuity_issue_state::decision_key(issue).is_some(), valid);
        let mut forged = issue.clone();
        forged.verification = "verified".into();
        forged.evidence.retain(|a| a.source.kind == "manuscript");
        assert!(super::continuity_issue_state::decision_key(&forged).is_none());
    }
}
