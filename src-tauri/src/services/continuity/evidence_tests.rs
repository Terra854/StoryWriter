//! Exercise the live audit's evidence boundary using disposable projects and scripted responses.
use super::continuity_audit::run_continuity_audit;
use crate::{
    models::continuity_audit::ContinuityAuditResponse, services::project_store::project_lifecycle,
};
use serde_json::{json, Value};

/// Supply both records as authorized excerpts, with a numeric disagreement in the same property.
fn review(summary: &str, actions: Vec<Value>, survey: &str) -> ContinuityAuditResponse {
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
    let request=serde_json::from_value(json!({
        "project_path":project.path,"story_id":"story-main","document_id":"chapter-1","model_response":reply.to_string(),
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
