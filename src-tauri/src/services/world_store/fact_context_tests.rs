//! Exercise actual guarded world writes and assess only saved, author-approved evidence.
use super::*;
use crate::models::{
    revision::{ListRevisionsRequest, RestoreRevisionRequest},
    story_memory::ScenePolicy,
    world_store_edit_world_entries::{
        ReadWorldEntryRequest, ReviewWorldFactRequest, WorldEntryDetailsResponse,
    },
};
use crate::services::{
    revisions::revision_history::{list_revisions, restore_revision_checked},
    world_store::{
        create_world_entries::create_world_entry,
        edit_world_entries::{read_world_entry, review_world_fact},
        fact_policy::classify_project_facts,
        memory_tests::fixture,
    },
};
use serde_json::{json, Value};
use std::fs;

/// The second author-approved fact deliberately reuses the first fact ID in another entry.
fn project() -> (tempfile::TempDir, String, String, String) {
    let (tmp, mut create, owner) = fixture();
    create.name = "River".into();
    let other = create_world_entry(create.clone()).unwrap().entry.id;
    for (entry_id, year) in [(&owner, 5), (&other, 3)] {
        let row = json!({"entry_id":entry_id, "id":"cause", "predicate":"origin","value":"Port",
            "source":"Notes","status":"accepted","valid_from":year,"valid_to":null,
            "confidence":1.0, "future_key":{"keep":true}});
        fs::write(
            Path::new(&create.project_path).join(format!("world/entries/{entry_id}.facts.jsonl")),
            format!("{row}\n"),
        )
        .unwrap();
    }
    (tmp, create.project_path, owner, other)
}

/// Use the same native API as the review pane to capture an exact owner version.
fn read(path: &str, owner: &str) -> WorldEntryDetailsResponse {
    read_world_entry(ReadWorldEntryRequest { project_path: path.into(), entry_id: owner.into() })
        .unwrap()
}

/// Decode the actual renderer payload, including omitted legacy options.
fn request(project: &str, owner: &str, fields: Value) -> ReviewWorldFactRequest {
    serde_json::from_value(json!({
        "project_path":project, "entry_id":owner, "action":"context","fact_id":"cause",
        "expected_disk_version":read(project,owner).disk_version,"story_context":fields
    }))
    .unwrap()
}

/// A confirmed scene can use a claim only after the named viewpoint learns it.
#[test]
fn knowledge_is_inclusive_and_a_missing_character_cannot_prove_it() {
    let (_temp, path, owner, other) = project();
    let root = Path::new(&path);
    let input = request(
        &path,
        &owner,
        json!({
            "known_by":[{"entry_id":other,"learned_year":7}],
            "relationships":[{"entry_id":other,"label":"Mentor"}],
        }),
    );
    let result = review_world_fact(input.clone()).unwrap();
    assert!(review_world_fact(input).unwrap_err().contains("save_conflict"));
    assert_eq!(result.facts[0].extra["future_key"], json!({"keep":true}));
    assert_eq!(story_context(&result.facts[0]).unwrap().relationships[0].label, "Mentor");
    assert!(result.assessments[0].eligible && !result.assessments[0].viewpoint_known);
    let assess = |year, viewpoint_id| {
        classify_project_facts(
            root,
            &result.facts,
            Some(&ScenePolicy {
                mode: "scene".into(),
                cutoff: Some(year),
                cutoff_order: None,
                viewpoint_id,
            }),
        )[0]
        .clone()
    };
    assert_eq!(assess(4, Some(other.clone())).classification, "future");
    assert_eq!(assess(6, Some(other.clone())).classification, "not_known");
    assert_eq!(assess(7, None).classification, "not_known");
    assert!(!assess(7, Some(owner.clone())).eligible);
    let known = assess(7, Some(other.clone()));
    assert!(known.eligible && known.viewpoint_known && known.reason.contains("7"));
    fs::remove_file(root.join(format!("world/entries/{other}.json"))).unwrap();
    let bad = assess(7, Some(other));
    assert_eq!(bad.classification, "invalid");
    assert!(!bad.eligible && !bad.viewpoint_known);
}

/// External cause approval is bound to the displayed source, even when the owner is unchanged.
#[test]
fn direct_cause_versions_cycles_dates_and_history_are_checked() {
    let (_temp, path, owner, other) = project();
    let mut input =
        request(&path, &owner, json!({"caused_by":[{"entry_id":other,"fact_id":"cause"}]}));
    assert!(review_world_fact(input.clone()).unwrap_err().contains("external cause"));
    input.cause_versions.insert(other.clone(), "stale".into());
    assert!(review_world_fact(input.clone()).unwrap_err().contains("save_conflict"));
    input.cause_versions.insert(other.clone(), read(&path, &other).disk_version);
    let approved = review_world_fact(input).unwrap();
    assert!(approved.assessments[0].eligible);
    let mut inverse =
        request(&path, &other, json!({"caused_by":[{"entry_id":owner,"fact_id":"cause"}]}));
    inverse.cause_versions.insert(owner.clone(), approved.disk_version.clone());
    assert!(review_world_fact(inverse.clone()).unwrap_err().contains("after its effect"));
    // Make the dates coincide. The reverse edge now fails specifically on graph topology.
    let file = Path::new(&path).join(format!("world/entries/{other}.facts.jsonl"));
    let mut cause = read(&path, &other).facts[0].clone();
    cause.valid_from = Some(5);
    fs::write(&file, serde_json::to_string(&cause).unwrap()).unwrap();
    inverse.expected_disk_version = read(&path, &other).disk_version;
    assert!(review_world_fact(inverse).unwrap_err().contains("cycle"));
    let history = list_revisions(ListRevisionsRequest {
        project_path: path.clone(),
        target_type: "world_entry".into(),
        entry_id: Some(owner.clone()),
        story_id: None,
        document_id: None,
    })
    .unwrap()
    .revisions;
    assert_eq!(history.len(), 1);
    restore_revision_checked(
        RestoreRevisionRequest {
            project_path: path.clone(),
            revision_id: history[0].id.clone(),
            expected_current_content: Some(approved.notes),
        },
        Some(&approved.disk_version),
    )
    .unwrap();
    let restored = read(&path, &owner);
    assert!(!restored.facts[0].extra.contains_key("story_context"));
    assert_eq!(restored.facts[0].extra["future_key"], json!({"keep":true}));
}

/// Invalid links never advance the version, and proposals cannot pre-authorize context changes.
#[test]
fn rejects_untrusted_context_and_keeps_the_original_record() {
    let (_temp, path, owner, other) = project();
    let original = read(&path, &owner);
    for data in [
        json!({"known_by":[{"entry_id":other,"learned_year":4}]}),
        json!({"known_by":[{"entry_id":"missing","learned_year":6}]}),
        json!({"known_by":[{"entry_id":other,"learned_year":6},{"entry_id":other,"learned_year":7}]}),
        json!({"relationships":[{"entry_id":owner,"label":"Self"}]}),
        json!({"relationships":[{"entry_id":other,"label":" "}]}),
        json!({"caused_by":[{"entry_id":owner,"fact_id":"cause"}]}),
        json!({"caused_by":[{"entry_id":owner,"fact_id":"not-real"}]}),
        json!({"caused_by":[{"entry_id":"../outside","fact_id":"cause"}]}),
    ] {
        assert!(review_world_fact(request(&path, &owner, data)).is_err());
    }
    let mut proposal =
        request(&path, &owner, json!({"known_by":[{"entry_id":owner,"learned_year":6}]}));
    proposal.action = "propose".into();
    assert!(review_world_fact(proposal).unwrap_err().contains("separately"));
    assert_eq!(read(&path, &owner).disk_version, original.disk_version);
}

/// Knowledge filtering must never make the other half of a contradiction look established.
#[test]
fn hidden_competing_authority_still_prevents_a_definitive_claim() {
    let (_temp, path, owner, other) = project();
    let mut facts = read(&path, &owner).facts;
    let mut hidden = facts[0].clone();
    hidden.id = "different".into();
    hidden.value = "Station".into();
    hidden
        .extra
        .insert("story_context".into(), json!({"known_by":[{"entry_id":other,"learned_year":6}]}));
    facts.push(hidden);
    let policy = ScenePolicy {
        mode: "scene".into(),
        cutoff: Some(7),
        cutoff_order: None,
        viewpoint_id: Some(owner),
    };
    let states = classify_project_facts(Path::new(&path), &facts, Some(&policy));
    assert!(states.iter().all(|s| s.classification == "disputed" && !s.eligible));
}

/// A generic accepted note proposal has no authority to strip or forge reviewed annotations.
#[test]
fn reviewed_links_survive_prose_proposals_and_require_explicit_removal() {
    use crate::models::world_store_edit_world_entries::{
        ApplyWorldEntryEditProposalRequest, WorldEntryEditProposalRequest,
    };
    use crate::services::world_store::edit_world_entries::{
        accept_world_entry_edit_proposal, propose_world_entry_edit,
    };
    let (_temp, path, owner, other) = project();
    let saved = review_world_fact(request(
        &path,
        &owner,
        json!({"known_by":[{"entry_id":other,"learned_year":8}]}),
    ))
    .unwrap();
    let proposal = propose_world_entry_edit(WorldEntryEditProposalRequest {
        project_path: path.clone(),
        entry_id: owner.clone(),
        instruction: "Add a note.".into(),
        draft: None,
    })
    .unwrap()
    .proposal;
    let edited = accept_world_entry_edit_proposal(ApplyWorldEntryEditProposalRequest {
        project_path: path.clone(),
        proposal,
    })
    .unwrap();
    assert_eq!(saved.facts, edited.facts);
    assert_ne!(saved.notes, edited.notes);
    let cleared = review_world_fact(request(
        &path,
        &owner,
        json!({
            "known_by":[], "relationships":[], "caused_by":[]
        }),
    ))
    .unwrap();
    assert!(!cleared.facts[0].extra.contains_key("story_context"));
    assert_eq!(cleared.facts[0].extra["future_key"], json!({"keep":true}));
}

/// A same-entry cause uses the owner's approval version. A corrupted edge elsewhere
/// in the graph must never make its dependent appear as established evidence.
#[test]
fn same_entry_causes_are_versioned_and_a_later_cycle_fails_closed() {
    let (_temp, path, owner, _other) = project();
    let file = Path::new(&path).join(format!("world/entries/{owner}.facts.jsonl"));
    let existing = fs::read_to_string(&file).unwrap();
    let mut earlier = read(&path, &owner).facts[0].clone();
    earlier.id = "earlier".into();
    earlier.valid_from = Some(4);
    earlier.predicate = "arrival".into();
    fs::write(&file, format!("{existing}{}\n", serde_json::to_string(&earlier).unwrap())).unwrap();
    let reviewed = review_world_fact(request(
        &path,
        &owner,
        json!({"caused_by":[{"entry_id":owner,"fact_id":"earlier"}]}),
    ))
    .unwrap();
    assert!(reviewed.assessments.iter().all(|s| s.eligible));
    earlier.valid_from = Some(5);
    earlier.extra.insert(
        "story_context".into(),
        json!({"caused_by":[{"entry_id":owner,"fact_id":"cause"}]}),
    );
    fs::write(
        &file,
        format!(
            "{}\n{}\n",
            serde_json::to_string(&reviewed.facts[0]).unwrap(),
            serde_json::to_string(&earlier).unwrap()
        ),
    )
    .unwrap();
    assert!(read(&path, &owner).assessments.iter().all(|s| !s.eligible && !s.viewpoint_known));
}

/// Changing the start of an accepted claim cannot invalidate an already-reviewed
/// knowledge record. The renderer must explicitly acknowledge both time boundaries.
#[test]
fn reviewed_timing_preserves_knowledge_and_requires_complete_input() {
    let (_tmp, path, owner, other) = project();
    let known = request(
        &path,
        &owner,
        json!({"known_by":[{"entry_id":other,"learned_year":5,"learned_order":2}]}),
    );
    let before = review_world_fact(known).unwrap();
    let mut payload = json!({
        "project_path":path,"entry_id":owner,"expected_disk_version":before.disk_version,
        "fact_id":"cause","action":"timing","valid_from":5,"valid_to":null,"valid_from_order":3
    });
    let guard = crate::models::document_store_edit_manuscript_text::SaveGuard {
        expected_project_id: Some(before.entry.project_id.clone()),
        expected_root: Some(before.workspace.resolved_root.clone()),
        ..Default::default()
    };
    let write = |data| {
        crate::cmd::world_store_edit_world_entries::review_world_fact(data, guard.clone(), None)
    };
    assert!(write(payload.clone()).unwrap_err().contains("both timing boundaries"));
    payload["valid_to_order"] = json!(null);
    assert!(write(payload.clone()).unwrap_err().contains("before its start"));
    assert_eq!(read(&path, &owner).disk_version, before.disk_version);
    payload["valid_from_order"] = json!(1);
    let updated = write(payload.clone()).unwrap();
    assert!(write(payload).unwrap_err().contains("save_conflict"));
    assert_eq!(updated.facts[0].valid_from_order, Some(1));
    assert_eq!(updated.facts[0].extra["future_key"], json!({"keep":true}));
    let assess = |position, viewpoint| {
        let policy = ScenePolicy {
            mode: "scene".into(),
            cutoff: Some(5),
            cutoff_order: position,
            viewpoint_id: viewpoint,
        };
        classify_project_facts(Path::new(&path), &updated.facts, Some(&policy))[0].clone()
    };
    assert!(!assess(Some(1), Some(other.clone())).eligible);
    assert!(!assess(Some(2), None).eligible);
    assert!(assess(Some(2), Some(other.clone())).viewpoint_known);
    assert!(assess(None, Some(other.clone())).eligible);
    let unknown = request(&path, &owner, json!({"known_by":[{"entry_id":other,"learned_year":5}]}));
    let unknown = review_world_fact(unknown).unwrap();
    let policy = ScenePolicy {
        mode: "scene".into(),
        cutoff: Some(5),
        cutoff_order: Some(i32::MAX),
        viewpoint_id: Some(other),
    };
    assert!(!classify_project_facts(Path::new(&path), &unknown.facts, Some(&policy))[0].eligible);
}

/// Same-year causes need known positions to prove an impossible edge. Ties are allowed.
#[test]
fn causes_cannot_postdate_their_effect_in_the_same_year() {
    let (_temp, path, owner, other) = project();
    let mut effect = read(&path, &owner).facts.remove(0);
    effect.valid_from_order = Some(2);
    effect.extra.insert(
        "story_context".into(),
        json!({"caused_by":[{"entry_id":other,"fact_id":"cause"}]}),
    );
    let mut cause = read(&path, &other).facts.remove(0);
    cause.valid_from = Some(5);
    let file = Path::new(&path).join(format!("world/entries/{other}.facts.jsonl"));
    for (position, allowed) in [(Some(3), false), (Some(2), true), (None, true)] {
        cause.valid_from_order = position;
        fs::write(&file, serde_json::to_string(&cause).unwrap()).unwrap();
        assert_eq!(FactGraph::new(Path::new(&path)).verify(&effect).is_ok(), allowed);
    }
}

/// Matching entry bytes and project UUID are insufficient when another folder was opened.
#[test]
fn desktop_fact_reads_and_writes_require_the_opened_root() {
    use crate::cmd::world_store_edit_world_entries as desktop;
    use crate::models::document_store_edit_manuscript_text::SaveGuard;
    let (_tmp, path, owner, _) = project();
    let before = read(&path, &owner);
    let other = tempfile::tempdir().unwrap();
    let incorrect = SaveGuard {
        expected_project_id: Some(before.entry.project_id.clone()),
        expected_root: Some(other.path().to_string_lossy().into_owned()),
        ..Default::default()
    };
    let target = || ReadWorldEntryRequest { project_path: path.clone(), entry_id: owner.clone() };
    let payload = json!({
        "project_path":path, "entry_id":owner, "action":"propose",
        "predicate":"arrival", "value":"Dusk", "source":"Ledger",
        "expected_disk_version":before.disk_version,
    });
    for guard in [incorrect.clone(), SaveGuard::default()] {
        assert!(desktop::read_world_entry_checked(target(), None, guard.clone()).is_err());
        assert!(desktop::review_world_fact(payload.clone(), guard, None).is_err());
    }
    let guard = SaveGuard { expected_root: Some(before.workspace.resolved_root), ..incorrect };
    let current = desktop::read_world_entry_checked(target(), None, guard.clone()).unwrap();
    assert_eq!(current.disk_version, before.disk_version);
    let after = desktop::review_world_fact(payload, guard, None).unwrap();
    assert_eq!(after.facts.last().unwrap().status, "proposed");
}

/// A malformed owner must remain ineligible without overwriting the original line on disk.
#[test]
fn reviewing_one_fact_preserves_unrelated_legacy_bytes() {
    let (_tmp, path, owner, other) = project();
    let file = Path::new(&path).join(format!("world/entries/{owner}.facts.jsonl"));
    let mut foreign = read(&path, &other).facts[0].clone();
    foreign.id = "different".into();
    let suffix = format!("\r\n \t{}\t ", serde_json::to_string(&foreign).unwrap());
    let original = fs::read_to_string(&file).unwrap();
    fs::write(&file, format!("{original}{suffix}")).unwrap();
    let result = review_world_fact(request(
        &path,
        &owner,
        json!({"known_by":[{"entry_id":other,"learned_year":7}]}),
    ))
    .unwrap();
    assert!(!result.assessments[1].eligible);
    assert!(fs::read_to_string(&file).unwrap().ends_with(&suffix));
}
