//! A withdrawn claim remains reviewable and its full prior entry can be restored.
use super::*;
use crate::models::revision::{ListRevisionsRequest, RestoreRevisionRequest};
use crate::services::revisions::revision_history::{list_revisions, restore_revision_checked};
use crate::services::world_store::memory_tests::fixture;
use serde_json::json;
use std::fs;

/// Preserve an intentionally stale quotation and unknown metadata while retiring only its claim.
#[test]
fn withdrawing_a_dispute_restores_eligibility_and_preserves_the_prior_revision() {
    let (_tmp, request, id) = fixture();
    let path = request.project_path;
    let root = Path::new(&path);
    let read = || {
        read_world_entry(ReadWorldEntryRequest { project_path: path.clone(), entry_id: id.clone() })
            .unwrap()
    };
    let first = json!({"id":"a","entry_id":id,"predicate":"Home","value":"Cove","source":"Notes","status":"accepted","confidence":1.0});
    let second = json!({
        "id":"b","entry_id":id,"predicate":"home","value":"Quay","source":"Old page","status":"canon",
        "confidence":0.7,"future_field":{"key":"keep"},
        "provenance":{"source":{"project_id":read().entry.project_id,"kind":"manuscript","story_id":"s","document_id":"gone"},
        "field":"body","quote":"Quay","start":0,"end":4,"before":"","after":"","version":"stale","title":"Old page"}
    });
    let raw = format!("{first}\n{second}\n");
    fs::write(facts_path(root, &id), &raw).unwrap();
    let prior = read();
    assert!(prior.assessments.iter().all(|a| a.classification == "disputed"));
    // A missing quotation must stop a note merge only while it still supports an active claim.
    let review_merge = || {
        tab::read_world_tab(
            ReadWorldEntryRequest { project_path: path.clone(), entry_id: id.clone() },
            &crate::models::document_store_edit_manuscript_text::SaveGuard {
                expected_project_id: Some(prior.entry.project_id.clone()),
                expected_root: Some(root.canonicalize().unwrap().to_string_lossy().into_owned()),
                ..Default::default()
            },
            Some(&[]),
        )
    };
    assert!(review_merge().unwrap_err().contains("quotation changed"));
    let decision: ReviewWorldFactRequest = serde_json::from_value(json!({
        "project_path":path,"entry_id":id,"action":"withdraw","fact_id":"b",
        "expected_disk_version":prior.disk_version
    }))
    .unwrap();
    let saved = review_world_fact(decision.clone()).unwrap();
    let mut expected = prior.facts.clone();
    expected[1].status = "deprecated".into();
    assert_eq!(saved.facts, expected);
    assert!(saved.assessments[0].eligible);
    assert_eq!(saved.assessments[1].classification, "deprecated");
    assert!(!saved.assessments[1].eligible);
    assert_eq!(review_merge().unwrap().disk_version, saved.disk_version);
    assert!(review_world_fact(decision.clone()).unwrap_err().contains("save_conflict"));
    let repeat =
        ReviewWorldFactRequest { expected_disk_version: saved.disk_version.clone(), ..decision };
    assert!(review_world_fact(repeat).is_err());
    let revisions = list_revisions(ListRevisionsRequest {
        project_path: path.clone(),
        target_type: "world_entry".into(),
        entry_id: Some(id.clone()),
        story_id: None,
        document_id: None,
    })
    .unwrap()
    .revisions;
    assert_eq!(revisions.len(), 1);
    restore_revision_checked(
        RestoreRevisionRequest {
            project_path: path.clone(),
            revision_id: revisions[0].id.clone(),
            expected_current_content: Some(saved.notes),
        },
        Some(&saved.disk_version),
    )
    .unwrap();
    assert_eq!(fs::read_to_string(facts_path(root, &id)).unwrap(), raw);
}

/// The caller supplies an identity, never replacement text or an inferred change of authority.
#[test]
fn withdrawal_rejects_proposals_missing_and_ambiguous_ids_and_replacement_content() {
    let (_tmp, request, id) = fixture();
    let path = request.project_path;
    let root = Path::new(&path);
    for (status, count, target, replacement) in [
        ("proposed", 1, "a", None),
        ("rejected", 1, "a", None),
        ("accepted", 1, "missing", None),
        ("accepted", 2, "a", None),
        ("accepted", 1, "a", Some("Changed")),
    ] {
        let claim = json!({"id":"a","entry_id":id,"predicate":"Home","value":"Cove","source":"Notes","status":status,"confidence":1.0});
        let raw = format!("{claim}\n").repeat(count);
        fs::write(facts_path(root, &id), &raw).unwrap();
        let current = snapshot(root, &id).unwrap();
        let request = serde_json::from_value(json!({
            "project_path":path,"entry_id":id,"action":"withdraw","fact_id":target,
            "expected_disk_version":current.version,"value":replacement
        }))
        .unwrap();
        assert!(review_world_fact(request).is_err());
        assert_eq!(fs::read_to_string(facts_path(root, &id)).unwrap(), raw);
    }
}
