// Exercise the desktop continuity command with deterministic transport frames and a pinned profile.
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use storytelling_ai_canvas_lib::cmd::continuity::{
    create_planned_revision_from_continuity_issue, update_continuity_issue_state,
};
use storytelling_ai_canvas_lib::cmd::continuity_audit::run_continuity_audit;
use storytelling_ai_canvas_lib::models::continuity_audit::{
    ContinuityAuditRequest, ContinuityAuditResponse,
};
use storytelling_ai_canvas_lib::models::continuity_issue_state::{
    PlannedRevisionFromContinuityIssueRequest, UpdateContinuityIssueStateRequest,
};
use storytelling_ai_canvas_lib::models::model_profile::ModelProfile;
use storytelling_ai_canvas_lib::services::ai_harness::{
    execution::{AttemptProvider, AttemptRequest, ProviderEvent},
    model_client,
};
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

#[path = "continuity_interpretation.rs"]
mod interpretation;

/// Record selected targets before consuming their replies. A missing fixture never opens a socket.
struct AuditProvider {
    replies: Vec<Option<Value>>,
    captured: Vec<AttemptRequest>,
    bodies: Vec<Value>,
    cancel: Option<Box<dyn Fn() + Send>>,
}
impl AttemptProvider for AuditProvider {
    fn observe_request(&mut self, body: &Value) {
        self.bodies.push(body.clone());
    }

    fn provide(&mut self, request: &AttemptRequest) -> Result<Vec<ProviderEvent>, String> {
        self.captured.push(request.clone());
        if let Some(cancel) = self.cancel.take() {
            cancel();
        }
        let response = self.replies.get(self.captured.len() - 1).ok_or("replay_exhausted")?;
        let Some(response) = response else { return Err("interrupted".into()) };
        let data =
            json!({"choices":[{"delta":{"content":response.to_string()},"finish_reason":"stop"}]});
        Ok(vec![
            ProviderEvent {
                elapsed_ms: 1,
                event: json!({"kind":"frame","text":format!("data: {data}\n\ndata: [DONE]\n\n")}),
            },
            ProviderEvent { elapsed_ms: 2, event: json!({"kind":"end"}) },
        ])
    }
}

/// A complete audit reply can carry short source quotes into the next target.
fn reply(actions: Value, quotes: Value) -> Option<Value> {
    Some(
        json!({"workflow":"continuity_audit","status":"success","user_visible_text":"Checked the target.",
        "proposed_actions":actions,"metadata":{"evidence_quotes":quotes},"warnings":[],"errors":[]}),
    )
}

/// Each run has its own fake profile and service. Never read the ambient active model.
fn run(
    project: &str,
    replies: Vec<Option<Value>>,
) -> (ContinuityAuditResponse, Vec<AttemptRequest>) {
    let provider = Arc::new(Mutex::new(AuditProvider {
        replies,
        captured: vec![],
        bodies: vec![],
        cancel: None,
    }));
    let profile:ModelProfile=serde_json::from_value(json!({
        "id":"disposable","name":"Audit fixture","model_service_address":"https://never-contact.invalid/v1",
        "model_name":"simulated","request_mode":"chat","context_limit":32768,"decomposition_enabled":true,
    })).unwrap();
    let request: ContinuityAuditRequest = serde_json::from_value(json!({
        "project_path":project,"story_id":"story-main","document_id":"chapter-1"
    }))
    .unwrap();
    let result = tauri::async_runtime::block_on(model_client::with_provider(
        profile,
        provider.clone(),
        run_continuity_audit(request),
    ))
    .expect("audit");
    let captured = provider.lock().unwrap().captured.clone();
    (result, captured)
}

/// The three targets include a non-BMP character so source offsets must be UTF-16 safe.
fn three_sections() -> (tempfile::TempDir, String, String) {
    let parent = tempfile::tempdir().unwrap();
    let project = project_lifecycle::create_project(parent.path(), "Cross section audit").unwrap();
    let manuscript=format!("# First\n\n🕰 The ferry left Monday.\n\n{}\n\n# Second\n\n{}\n\n# Third\n\nThe ferry left Tuesday.\n",
        "Harbor bells rang. ".repeat(65),"Fog covered the crossing. ".repeat(65));
    project_lifecycle::save_document(&project.path, "story-main", "chapter-1", &manuscript)
        .unwrap();
    (parent, project.path, manuscript)
}

/// A disagreement between records leaves the choice of authority to the author.
#[test]
fn disputed_records_cannot_force_a_manuscript_correction() {
    let (_dir, project, _) = three_sections();
    let issue = json!({"action_type":"create_continuity_issue","severity":"High",
        "conflicting_records":[{"title":"Timetable","value":"Monday"},{"title":"Log","value":"Friday"}],
        "current_fact":"Monday",
        "message":"The draft agrees with the timetable (Monday) and differs from the log (Friday).",
        "evidence":[{"section_id":"CURRENT","quote":"The ferry left Monday."}],
        "suggested_action":"Change the departure to Friday.",
        "suggested_edit":{"original_text":"Monday","replacement_text":"Friday"}});
    let (result, _) = run(
        &project,
        vec![
            reply(json!([issue]), json!([])),
            reply(json!([]), json!([])),
            reply(json!([]), json!([])),
        ],
    );
    assert_eq!(result.issues.len(), 1);
    let finding = &result.issues[0];
    assert_eq!(finding.severity, "Warning");
    assert!(finding.message.contains("could not be verified"));
    assert!(finding.suggested_edit.is_none());
    assert!(finding.suggested_action.as_deref().unwrap().contains("authoritative"));
    assert_eq!(result.coverage.unwrap().evidence[&finding.id].len(), 1);
}

/// Duplicate findings must point to both source locations exactly once, never the overlap.
#[test]
fn links_first_and_last_evidence_without_resending_the_manuscript() {
    let (_dir, project, manuscript) = three_sections();
    let issue = json!({"action_type":"create_continuity_issue","severity":"High","message":"Ferry departure days disagree.",
        "evidence":[{"section_id":"section-1","quote":"The ferry left Monday."},
            {"section_id":"section-3","quote":"The ferry left Tuesday."}]});
    let (result, captured) = run(
        &project,
        vec![
            reply(json!([]), json!(["The ferry left Monday.", "invented quote"])),
            reply(json!([]), json!([])),
            reply(json!([issue, issue]), json!([])),
        ],
    );
    assert_eq!(
        captured.iter().filter_map(|r| r.section_id.as_deref()).collect::<Vec<_>>(),
        vec!["section-1", "section-2", "section-3"]
    );
    assert_eq!(result.issues.len(), 1);
    assert!(result.prepared_request.messages.iter().all(|message| {
        !message.content.contains("Audit the whole manuscript")
            && !message.content.contains("complete active manuscript")
    }));
    let coverage = serde_json::to_value(&result).unwrap()["coverage"].clone();
    assert_eq!(coverage["completed"], json!(["section-1", "section-2", "section-3"]));
    assert_eq!(coverage["missing"], json!([]));
    let citations = coverage["evidence"][&result.issues[0].id].as_array().unwrap();
    assert_eq!(citations.len(), 2);
    let utf16 = manuscript.encode_utf16().collect::<Vec<_>>();
    let mut verified = Vec::new();
    for citation in citations {
        let start = citation["start"].as_u64().unwrap() as usize;
        let end = citation["end"].as_u64().unwrap() as usize;
        verified.push(String::from_utf16(&utf16[start..end]).unwrap());
    }
    assert_eq!(verified, vec!["The ferry left Monday.", "The ferry left Tuesday."]);
    let last = result.prepared_request.messages.last().unwrap();
    assert!(last.content.contains("The ferry left Monday."));
    assert!(last.content.contains("The ferry left Tuesday."));
    assert!(!last.content.contains("invented quote") && !last.content.contains(&manuscript));
}

/// A failed middle target must remain explicit even when earlier targets found no issues.
#[test]
fn failed_target_cannot_be_counted_as_clean() {
    let (_dir, project, _) = three_sections();
    let (result, captured) = run(&project, vec![reply(json!([]), json!([])), None]);
    assert_eq!(captured.len(), 2);
    assert_eq!(result.parsed_response.status, "partial");
    let coverage = serde_json::to_value(&result).unwrap()["coverage"].clone();
    assert_eq!(coverage["completed"], json!(["section-1"]));
    assert_eq!(coverage["missing"], json!(["section-2", "section-3"]));
    assert!(result.issues.is_empty());
    assert!(!result.parsed_response.user_visible_text.to_lowercase().contains("no issues"));
}

/// Empty targets do not call the provider and cannot produce a false clean audit.
#[test]
fn blank_manuscript_is_unavailable() {
    let parent = tempfile::tempdir().unwrap();
    let project = project_lifecycle::create_project(parent.path(), "Blank audit").unwrap();
    project_lifecycle::save_document(&project.path, "story-main", "chapter-1", "").unwrap();
    let (result, calls) = run(&project.path, vec![]);
    assert!(calls.is_empty());
    assert_eq!(result.parsed_response.status, "not_run");
    assert!(result.issues.is_empty());
}

/// A provider cannot manufacture complete coverage using a plain-text non-response.
#[test]
fn malformed_middle_target_does_not_erase_valid_neighbors() {
    let (_dir, project, _) = three_sections();
    let (result, calls) = run(
        &project,
        vec![
            reply(json!([]), json!([])),
            Some(json!({"workflow":"continuity_audit","status":"success"})),
            // A malformed repair must not turn a missing target into a clean one.
            Some(json!({"workflow":"continuity_audit","status":"success"})),
            reply(json!([]), json!([])),
        ],
    );
    assert_eq!(calls.len(), 4);
    assert_eq!(calls[1].section_id, calls[2].section_id);
    let coverage = result.coverage.unwrap();
    assert_eq!(coverage.completed, ["section-1", "section-3"]);
    assert_eq!(coverage.missing, ["section-2"]);
    assert_eq!(result.parsed_response.status, "partial");
}

/// Retrying a completed but unusable reply must keep the same scope and target.
#[test]
fn repairs_incomplete_section_and_anchors_flat_original_text() {
    let (_dir, project, manuscript) = three_sections();
    let incomplete = json!({"workflow":"continuity_audit","status":"needs_context",
        "user_visible_text":"Two records disagree.","proposed_actions":[],"metadata":{},
        "warnings":[],"errors":[]});
    let action = json!({"action_type":"create_continuity_issue","severity":"high",
        "message":"Departure disagrees with the timetable.",
        "evidence":[{"section_id":"Timetable","quote":"No weekday crossings."}],
        "original_text":"The ferry left Monday.","suggested_edit":"A free-form instruction"});
    let (result, calls) = run(
        &project,
        vec![
            Some(incomplete),
            reply(json!([action]), json!([])),
            reply(json!([]), json!([])),
            reply(json!([]), json!([])),
        ],
    );
    assert_eq!(
        calls.iter().map(|c| c.section_id.as_deref().unwrap()).collect::<Vec<_>>(),
        ["section-1", "section-1", "section-2", "section-3"]
    );
    assert_eq!(result.parsed_response.status, "success");
    assert_eq!(result.coverage.unwrap().completed.len(), 3);
    let issue = &result.issues[0];
    assert_eq!(issue.severity, "High");
    assert!(issue.suggested_edit.is_none());
    let range = issue.range.as_ref().unwrap();
    assert_eq!(range.start, manuscript.split("The ferry").next().unwrap().encode_utf16().count());
}

/// Retrieve a recurring detail even if the earlier model selected different carry-forward facts.
#[test]
fn retrieves_unreported_distant_details_and_suppresses_historical_repeats() {
    let (_dir, project, _) = three_sections();
    let draft = format!("# One\n\nLow tide. The silver brooch depicted a bird.\n\n{}\n\n# Two\n\nThe cart had wheels.\n\n# Three\n\nThe silver brooch depicted a tree.",
        "The wind blew. ".repeat(100));
    project_lifecycle::save_document(&project, "story-main", "chapter-1", &draft).unwrap();
    let first = json!({"action_type":"create_continuity_issue","severity":"Warning",
        "message":"Wheels conflict with the inventory.","evidence":[{"quote":"The cart had wheels."}]});
    let repeated = json!({"action_type":"create_continuity_issue","message":"The earlier cart should lack wheels.",
        "evidence":[{"section_id":"section-2","quote":"The cart had wheels."}]});
    let conflict = json!({"action_type":"create_continuity_issue","message":"Brooch images disagree.",
        "evidence":[{"section_id":"section-1","quote":"The silver brooch depicted a bird."},
        {"section_id":"section-3","quote":"The silver brooch depicted a tree."}]});
    let (result, calls) = run(
        &project,
        vec![
            reply(json!([]), json!(["Low tide."])),
            reply(json!([first]), json!([])),
            reply(json!([repeated, conflict]), json!([])),
        ],
    );
    assert_eq!(calls.len(), 3);
    assert!(result
        .prepared_request
        .messages
        .last()
        .unwrap()
        .content
        .contains("The silver brooch depicted a bird."));
    assert_eq!(result.issues.len(), 2);
    let coverage = result.coverage.unwrap();
    assert_eq!(coverage.evidence[&result.issues[0].id].len(), 1);
    assert_eq!(coverage.evidence[&result.issues[1].id].len(), 2);
    assert!(coverage.missing.is_empty());
}

/// A world source, an ambiguous quote and an invented location are never editor offsets.
#[test]
fn retries_unanchored_evidence_without_borrowing_a_world_quote() {
    let (_dir, project, _) = three_sections();
    let bad = json!({"action_type":"create_continuity_issue","message":"Check the bells.",
        "evidence":[{"section_id":"World notes","quote":"The ferry left Monday."},
        {"section_id":"section-1","quote":"Harbor bells rang."}]});
    let fixed = json!({"action_type":"create_continuity_issue","message":"Check the bells.",
        "evidence":[{"section_id":"section-1","quote":"The ferry left Monday."}]});
    let (result, calls) = run(
        &project,
        vec![
            reply(json!([bad]), json!([])),
            reply(json!([fixed]), json!([])),
            reply(json!([]), json!([])),
            reply(json!([]), json!([])),
        ],
    );
    assert_eq!(calls.len(), 4);
    assert_eq!(result.issues.len(), 1);
    assert!(result.issues[0].range.is_some());
    assert!(result.coverage.unwrap().missing.is_empty());
}

/// A real sentence can still be unrelated to the disputed detail. A corrected
/// response must quote the claimed value, with paraphrases of the same fact merged.
#[test]
fn requires_the_disputed_detail_inside_the_cited_passage() {
    let (_dir, project, _) = three_sections();
    let bad = json!({"action_type":"create_continuity_issue","message":"The tower clock is blue.",
        "current_fact":"blue clock","evidence":[{"section_id":"CURRENT","quote":"The ferry left Monday."}]});
    let first = json!({"action_type":"create_continuity_issue","message":"Wrong departure day.",
        "current_fact":"Monday","evidence":[{"section_id":"CURRENT","quote":"The ferry left Monday."}]});
    let mut repeated = first.clone();
    repeated["message"] = json!("The ferry schedule disagrees.");
    let (result, calls) = run(
        &project,
        vec![
            reply(json!([bad]), json!([])),
            reply(json!([first, repeated]), json!([])),
            reply(json!([]), json!([])),
            reply(json!([]), json!([])),
        ],
    );
    assert_eq!(calls.len(), 4);
    assert_eq!(result.issues.len(), 1);
    assert_eq!(result.issues[0].message, "Wrong departure day.");
    assert!(result.coverage.unwrap().missing.is_empty());
}

/// A provider may attach a real but irrelevant current sentence to an old conflict.
/// Only the repeated fact is discarded. A different supported finding must survive.
#[test]
fn historical_fact_with_unrelated_current_quote_keeps_other_findings() {
    let (_dir, project, _) = three_sections();
    let first = json!({"action_type":"create_continuity_issue","current_fact":"Monday",
        "message":"Departure date mismatch.","evidence":[{"section_id":"CURRENT","quote":"The ferry left Monday."}]});
    let repeated = json!({"action_type":"create_continuity_issue","current_fact":"Monday",
        "message":"Schedule conflicts with the first crossing.",
        "evidence":[{"section_id":"CURRENT","quote":"# Second"},
        {"section_id":"section-1","quote":"The ferry left Monday."}]});
    let valid = json!({"action_type":"create_continuity_issue","current_fact":"Second",
        "message":"The chapter number contradicts the outline.","evidence":[{"section_id":"CURRENT","quote":"# Second"}]});
    let (result, calls) = run(
        &project,
        vec![
            reply(json!([first]), json!(["The ferry left Monday."])),
            reply(json!([valid, repeated]), json!([])),
            reply(json!([]), json!([])),
        ],
    );
    assert_eq!(calls.len(), 3);
    assert_eq!(result.issues.len(), 2);
    assert!(result.issues[1].message.contains("chapter number"));
    assert!(result.coverage.unwrap().missing.is_empty());
}

/// Checks that decomposed continuity audit reports route trace and persists issue state.
#[test]
fn decomposed_continuity_audit_reports_route_trace_and_persists_issue_state() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Large Continuity")
        .expect("create project");
    let manuscript = format!(
        "# Scene 1\n\nLyra never leaves the Citadel. Lyra leaves the Citadel.\n\n# Scene 2\n\n{}Lyra leaves again.",
        "Filler paragraph.\n\n".repeat(180)
    );
    project_lifecycle::save_document(&project.path, "story-main", "chapter-1", &manuscript)
        .expect("save document");
    let issue = json!({"action_type":"create_continuity_issue","severity":"High",
        "message":"Lyra leaves despite the prior claim she never leaves.",
        "suggested_action":"Rewrite the departure.",
        "claim_kind":"internal_contradiction","evidence":[{"section_id":"section-1","quote":"Lyra never leaves the Citadel."},{"section_id":"section-1","quote":"Lyra leaves the Citadel."}],
        "suggested_edit":{"original_text":"Lyra leaves the Citadel.","replacement_text":"Lyra remains inside the Citadel.","review_mode":"replace"}});
    let audit = || {
        run(&project.path, vec![reply(json!([issue]), json!([])), reply(json!([]), json!([]))]).0
    };
    let response = audit();
    assert_eq!(response.route_mode, "decomposed");
    assert!(response.phase_trace.iter().any(|phase| phase.phase == "catalog"));
    assert!(response.phase_trace.iter().any(|phase| phase.phase == "validate_findings"));
    assert_eq!(response.issues.len(), 1);
    let issue = response.issues[0].clone();
    assert_eq!(issue.status, "open");

    let state = update_continuity_issue_state(UpdateContinuityIssueStateRequest {
        project_path: project.path.clone(),
        document_id: "chapter-1".to_string(),
        story_id: Some("story-main".into()),
        issue: Some(issue.clone()),
        loaded_documents: vec![],
        issue_id: issue.id.clone(),
        status: "ignored".to_string(),
        note: Some("Intentional exception.".to_string()),
    })
    .expect("state");
    assert_eq!(state.state.status, "ignored");

    let rerun = audit();
    assert_eq!(rerun.issues[0].status, "ignored");
    let planned =
        create_planned_revision_from_continuity_issue(PlannedRevisionFromContinuityIssueRequest {
            project_path: project.path,
            document_id: "chapter-1".to_string(),
            issue: rerun.issues[0].clone(),
            story_id: Some("story-main".into()),
            loaded_documents: vec![],
            note: None,
        })
        .expect("planned");
    assert_eq!(planned.state.status, "planned_revision");
    assert_eq!(
        planned.state.note,
        Some(format!("Model interpretation for review — {}", issue.message))
    );
}

/// Keep these scenarios on the production provider path so assertions can inspect actual sends.
fn review_with(
    root: &str,
    story: &str,
    sections: bool,
    replies: Vec<Option<Value>>,
) -> (ContinuityAuditResponse, Vec<Value>) {
    let provider = Arc::new(Mutex::new(AuditProvider {
        replies,
        captured: vec![],
        bodies: vec![],
        cancel: None,
    }));
    let profile = serde_json::from_value(json!({
        "id":"audit", "name":"Offline", "model_service_address":"https://never-contact.invalid/v1",
        "model_name":"scripted","request_mode":"chat","context_limit":32768,
        "decomposition_enabled":sections
    }))
    .unwrap();
    let request = serde_json::from_value(json!({
        "project_path":root, "story_id":story, "document_id":"chapter-1"
    }))
    .unwrap();
    let result = tauri::async_runtime::block_on(model_client::with_provider(
        profile,
        provider.clone(),
        run_continuity_audit(request),
    ))
    .unwrap();
    let bodies = provider.lock().unwrap().bodies.clone();
    (result, bodies)
}

/// Both chapter owners deliberately start with the same text and local document ID.
fn duplicate_owners() -> (tempfile::TempDir, String) {
    use storytelling_ai_canvas_lib::services::document_store::create_stories::create_story;
    let parent = tempfile::tempdir().unwrap();
    let project = project_lifecycle::create_project(parent.path(), "Stories").unwrap();
    let second = create_story(
        serde_json::from_value(json!({
            "project_path":project.path,"name":"Other","kind":"novel","status":"draft","logline":""
        }))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(second.story.id, "story-other");
    for story in ["story-main", "story-other"] {
        project_lifecycle::save_document(
            &project.path,
            story,
            "chapter-1",
            "# First\n\n🌊 The ferry left Monday. The ferry only runs on Friday.\n\n# Second\n\nThe tide fell.",
        )
        .unwrap();
    }
    (parent, project.path)
}

/// A reworded warning should reconnect to one unchanged, source-backed decision.
fn warning(message: &str) -> Value {
    json!({"action_type":"create_continuity_issue","message":message,"current_fact":"Monday",
        "evidence":[{"quote":"The ferry left Monday."}]})
}

/// The renderer returns the original issue for independent server-side freshness checks.
fn ignore(
    root: &str,
    issue: &storytelling_ai_canvas_lib::models::continuity_issue::ContinuityIssue,
) -> UpdateContinuityIssueStateRequest {
    serde_json::from_value(json!({"project_path":root,"document_id":"chapter-1",
        "story_id":issue.story_id, "issue_id":issue.id, "issue":issue,"status":"ignored"}))
    .unwrap()
}

/// The same quotations must be judged by event time on both audit routes.
#[test]
fn chronological_review_keeps_both_locations_and_protects_later_violations() {
    let (_temp, root) = duplicate_owners();
    let boundary = "In 1930 Jo sold her only violin and never played it again.";
    for (event, severity) in [
        ("Jo remembered the winter of 1920 when she played.", "Info"),
        ("In 1940 Jo played the same violin.", "High"),
    ] {
        project_lifecycle::save_document(
            &root,
            "story-main",
            "chapter-1",
            &format!("# First\n\n{boundary} {event}\n\n# Second\n\nThe tide fell."),
        )
        .unwrap();
        let action = json!({"action_type":"create_continuity_issue","message":"Check the violin.",
            "current_fact":"never played it again","severity":"High",
            "evidence":[{"quote":boundary},{"quote":event}],
            "suggested_edit":{"original_text":boundary,"replacement_text":"Jo borrowed a violin."}});
        for sections in [false, true] {
            let mut replies = vec![reply(json!([action]), json!([]))];
            if sections {
                replies.push(reply(json!([]), json!([])));
            }
            let result = review_with(&root, "story-main", sections, replies).0;
            assert_eq!(result.issues.len(), 1);
            let issue = &result.issues[0];
            assert_eq!(issue.evidence.len(), 2);
            assert_eq!(issue.severity, severity);
            if severity == "Info" {
                assert!(issue.suggested_edit.is_none() && issue.message.contains("1920"));
            }
        }
    }
}

/// A project-wide legacy row cannot be guessed into one of two current owners.
#[test]
fn same_chapter_decisions_are_qualified_and_route_independent() {
    // Reconnecting an author decision requires both sides of the schedule conflict.
    let supported = |message| {
        let mut action = warning(message);
        action["evidence"]
            .as_array_mut()
            .unwrap()
            .push(json!({"quote":"The ferry only runs on Friday."}));
        action
    };
    let (_temp, root) = duplicate_owners();
    let audit = |story| {
        review_with(
            &root,
            story,
            false,
            vec![reply(json!([supported("Check departure.")]), json!([]))],
        )
        .0
    };
    let initial = audit("story-main");
    let file = std::path::Path::new(&root).join("ai/continuity-issue-states.json");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file,json!({"issues":[{"document_id":"chapter-1","issue_id":initial.issues[0].id,"status":"ignored","updated_at":"earlier"}]}).to_string()).unwrap();
    let a = audit("story-main");
    assert_eq!(a.issues[0].status, "open");
    assert_eq!(a.coverage.unwrap().unresolved_decisions.len(), 1);
    let stored = update_continuity_issue_state(ignore(&root, &a.issues[0])).unwrap();
    assert_eq!(stored.states.len(), 2);
    let b = audit("story-other");
    assert_eq!(b.issues[0].status, "open");
    assert_ne!(b.issues[0].id, a.issues[0].id);
    let sections = review_with(
        &root,
        "story-main",
        true,
        vec![
            reply(json!([supported("Schedule mismatch.")]), json!([])),
            reply(json!([]), json!([])),
        ],
    )
    .0;
    assert_eq!(sections.route_mode, "decomposed");
    assert_eq!(sections.issues[0].status, "ignored");
    assert_eq!(sections.issues[0].id, a.issues[0].id);
    let mut tampered = ignore(&root, &a.issues[0]);
    tampered.issue.as_mut().unwrap().current_fact = Some("Tuesday".into());
    assert!(update_continuity_issue_state(tampered).is_err());
    project_lifecycle::save_document(
        &root,
        "story-main",
        "chapter-1",
        "🌊 The ferry left Monday. Updated details.",
    )
    .unwrap();
    assert_eq!(audit("story-main").issues[0].status, "open");
}

/// The same request is valid in direct mode and midway through a bounded section.
fn need(path: &str) -> Option<Value> {
    Some(
        json!({"workflow":"continuity_audit","status":"needs_context","user_visible_text":"Need a source.",
        "proposed_actions":[{"action_type":"request_context_documents","document_ids":[path]}],
        "metadata":{},"warnings":[],"errors":[]}),
    )
}

/// Validate a second manuscript only after its actual text enters the prompt.
#[test]
fn both_routes_retrieve_the_same_authorized_chapter_and_recheck_dirty_sources() {
    let (_temp, root) = duplicate_owners();
    let path = "manuscript/story-other/chapter-1";
    let quote = "The ferry left Friday.";
    project_lifecycle::save_document(&root, "story-other", "chapter-1", &format!("🧭 {quote}"))
        .unwrap();
    let mut action = warning("The schedules differ.");
    action["evidence"].as_array_mut().unwrap().push(json!({"source_id":path,"quote":quote}));
    for sections in [false, true] {
        let (audit, bodies) = review_with(
            &root,
            "story-main",
            sections,
            vec![need(path), reply(json!([action]), json!([])), reply(json!([]), json!([]))],
        );
        assert!(!bodies[0].to_string().contains(quote));
        assert!(bodies[1].to_string().contains(quote));
        assert!(audit.retrieval_steps[0].continued);
        let issue = &audit.issues[0];
        assert_eq!(issue.verification, "verified");
        assert!(issue.evidence.iter().any(|a| a.source.story_id.as_deref() == Some("story-other")
            && a.start == 3
            && a.quote == quote));
        let mut state = ignore(&root, issue);
        state.loaded_documents=serde_json::from_value(json!([{"story_id":"story-other","document_id":"chapter-1","title":"First","content":""}])).unwrap();
        assert!(update_continuity_issue_state(state).unwrap_err().contains("stale"));
    }
}

/// An absent, repeated or unfit source must not turn into another identical call or a clean audit.
#[test]
fn unresolved_followups_stop_and_preserve_other_sections() {
    let (_temp, root) = duplicate_owners();
    let path = "manuscript/story-other/chapter-1";
    for sections in [false, true] {
        for (requested, repeated, large) in [
            ("manuscript/no-owner/chapter-1", false, false),
            (path, true, false),
            (path, false, true),
        ] {
            let text = if large { "x".repeat(90_000) } else { "A valid note.".into() };
            project_lifecycle::save_document(&root, "story-other", "chapter-1", &text).unwrap();
            let mut replies = vec![need(requested)];
            if repeated {
                replies.push(need(requested));
            }
            if sections {
                replies.push(reply(json!([]), json!([])));
            }
            let count = replies.len();
            let (audit, bodies) = review_with(&root, "story-main", sections, replies);
            assert_eq!(bodies.len(), count);
            assert_eq!(audit.parsed_response.status, "partial");
            let coverage = audit.coverage.unwrap();
            assert_eq!(coverage.missing.len(), 1);
            assert_eq!(coverage.gaps.len(), 1);
            assert_eq!(coverage.completed.len(), usize::from(sections));
        }
    }
}

/// A quote with a foreign label cannot borrow the active document's matching words.
#[test]
fn unsent_citations_cannot_authorize_review_or_edits() {
    let (_temp, root) = duplicate_owners();
    let mut action = warning("Unseen evidence.");
    action["suggested_edit"] = json!({"original_text":"Monday","replacement_text":"Tuesday"});
    for label in [
        json!({"source_id":"manuscript/story-other/chapter-1"}),
        json!({"source_key":{"project_id":"different-project","kind":"manuscript",
            "story_id":"story-main","document_id":"chapter-1"}}),
    ] {
        let mut item = label;
        item["quote"] = json!("The ferry left Monday.");
        action["evidence"][0] = item;
        let (result, _) =
            review_with(&root, "story-main", false, vec![reply(json!([action]), json!([]))]);
        let issue = &result.issues[0];
        assert_eq!(issue.verification, "unverified");
        assert!(issue.suggested_edit.is_none());
        assert!(issue.evidence.is_empty());
        assert!(update_continuity_issue_state(ignore(&root, issue)).is_err());
    }
}

/// Cancellation during the initial reply must prevent the newly requested source being sent.
#[test]
fn cancellation_prevents_a_followup_on_either_route() {
    use storytelling_ai_canvas_lib::services::ai_harness::{
        execution::MonotonicClock,
        operations::{OperationOwner, Registry},
    };
    let (_temp, root) = duplicate_owners();
    for sections in [false, true] {
        let registry = Arc::new(Registry::new(Arc::new(MonotonicClock::default())));
        let id = uuid::Uuid::new_v4();
        let run = registry
            .register(
                OperationOwner {
                    operation_id: id,
                    window: "audit".into(),
                    session_id: "session".into(),
                    target_id: "target".into(),
                },
                100_000,
                2,
                |_| {},
            )
            .unwrap();
        let provider = Arc::new(Mutex::new(AuditProvider {
            replies: vec![need("manuscript/story-other/chapter-1")],
            captured: vec![],
            bodies: vec![],
            cancel: Some(Box::new(move || {
                registry.cancel("audit", id);
            })),
        }));
        let profile=serde_json::from_value(json!({
            "id":"audit","name":"Offline","model_service_address":"https://never-contact.invalid/v1",
            "model_name":"scripted","request_mode":"chat","context_limit":32768,
            "decomposition_enabled":sections
        })).unwrap();
        let request = serde_json::from_value(
            json!({"project_path":root,"story_id":"story-main","document_id":"chapter-1"}),
        )
        .unwrap();
        let error = tauri::async_runtime::block_on(async {
            run.run(model_client::with_provider(
                profile,
                provider.clone(),
                run_continuity_audit(request),
            ))
            .await
            .unwrap_err()
        });
        assert!(error.contains("cancelled"));
        assert_eq!(provider.lock().unwrap().captured.len(), 1);
    }
}

/// Preserve safe single-owner decisions from versions that stored a provider-specific ID.
#[test]
fn legacy_decision_with_one_exact_owner_remains_reviewable() {
    let parent = tempfile::tempdir().unwrap();
    let project = project_lifecycle::create_project(parent.path(), "Legacy").unwrap();
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "The ferry left Monday. The ferry only runs on Friday.",
    )
    .unwrap();
    let path = std::path::Path::new(&project.path).join("ai/continuity-issue-states.json");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let old = json!({"issues":[{"document_id":"chapter-1","issue_id":"older-finding",
        "status":"planned_revision","note":"Explain timing","updated_at":"earlier"}]})
    .to_string();
    std::fs::write(&path, &old).unwrap();
    let mut finding = warning("Departure date.");
    finding["evidence"]
        .as_array_mut()
        .unwrap()
        .push(json!({"quote":"The ferry only runs on Friday."}));
    finding["id"] = json!("older-finding");
    let (result, _) =
        review_with(&project.path, "story-main", false, vec![reply(json!([finding]), json!([]))]);
    assert_eq!(result.issues[0].status, "planned_revision");
    assert_eq!(std::fs::read_to_string(path).unwrap(), old);
}
/// Reject a mixed batch before retrieving any body. An invalid owner must never
/// be stripped off an otherwise resolvable local ID or silently disappear.
#[test]
fn denied_structured_request_cannot_hide_behind_a_valid_sibling() {
    let (_temp, root) = duplicate_owners();
    for sections in [false, true] {
        for denied in [
            json!("invalid-path"),
            json!({"source_key":{
                "project_id":"another-project","kind":"manuscript","story_id":"story-other","document_id":"chapter-1"
            }}),
        ] {
            let mut mixed = need("manuscript/story-other/chapter-1").unwrap();
            mixed["proposed_actions"][0] = json!({"action_type":"request_context_documents","documents":[
                {"story_id":"story-other","document_id":"chapter-1"},denied
            ]});
            let (audit, wire) = review_with(
                &root,
                "story-main",
                sections,
                vec![Some(mixed), reply(json!([]), json!([]))],
            );
            assert_eq!(wire.len(), if sections { 2 } else { 1 });
            assert_eq!(audit.parsed_response.status, "partial");
            let coverage = audit.coverage.unwrap();
            assert_eq!(coverage.missing.len(), 1);
            assert_eq!(coverage.completed.len(), usize::from(sections));
            assert!(!serde_json::to_string(&coverage.gaps).unwrap().contains("another-project"));
        }
    }
}

/// Two pending decisions share one JSON file. Both must survive overlapping acknowledgements.
#[test]
fn concurrent_story_decisions_preserve_both_owners() {
    let (_temp, root) = duplicate_owners();
    let requests = ["story-main", "story-other"].map(|story| {
        let mut finding = warning("Check departure.");
        finding["evidence"]
            .as_array_mut()
            .unwrap()
            .push(json!({"quote":"The ferry only runs on Friday."}));
        let result = review_with(&root, story, false, vec![reply(json!([finding]), json!([]))]).0;
        ignore(&root, &result.issues[0])
    });
    let barrier = std::sync::Barrier::new(2);
    std::thread::scope(|scope| {
        for request in requests {
            let ready = &barrier;
            scope.spawn(move || {
                ready.wait();
                update_continuity_issue_state(request).unwrap();
            });
        }
    });
    let saved = std::fs::read_to_string(
        std::path::Path::new(&root).join("ai/continuity-issue-states.json"),
    )
    .unwrap();
    let saved: Value = serde_json::from_str(&saved).unwrap();
    let rows = saved["issues"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert_ne!(rows[0]["source"]["story_id"], rows[1]["source"]["story_id"]);
    assert!(rows.iter().all(|row| row["status"] == "ignored"));
}

/// The later passage is the correction target even when the first citation sorts earlier.
/// The optional missing-quote retry must not retrieve a new chapter or replace the edit.
#[test]
fn both_routes_preserve_later_targets_and_repair_only_missing_citations() {
    let (_temp, root) = duplicate_owners();
    let manuscript =
        "# First\n\n🌊 The lamp was blue. The lamp was red.\n\n# Second\n\nThe tide fell.";
    project_lifecycle::save_document(&root, "story-main", "chapter-1", manuscript).unwrap();
    let incomplete = json!({"action_type":"create_continuity_issue","message":"Conflicting lamp colors.",
        "claim_kind":"internal_contradiction","current_fact":"red","severity":"High",
        "evidence":[{"quote":"The lamp was red."}],
        "suggested_edit":{"original_text":"red","replacement_text":"blue"}});
    let mut complete = incomplete.clone();
    complete["evidence"] = json!([{"quote":"The lamp was blue."},{"quote":"The lamp was red."}]);
    complete["suggested_edit"]["replacement_text"] = json!("unrelated");
    for sections in [false, true] {
        for repaired in [false, true] {
            let second = if repaired {
                reply(json!([complete]), json!([]))
            } else {
                need("manuscript/story-other/chapter-1")
            };
            let (result, bodies) = review_with(
                &root,
                "story-main",
                sections,
                vec![reply(json!([incomplete]), json!([])), second, reply(json!([]), json!([]))],
            );
            assert_eq!(bodies.len(), 2 + usize::from(sections));
            assert!(bodies[1].to_string().contains("Citation repair only"));
            assert!(result.retrieval_steps.is_empty());
            let issue = &result.issues[0];
            let range = issue.range.as_ref().unwrap();
            assert_eq!(
                range.start,
                manuscript.split_once("The lamp was red.").unwrap().0.encode_utf16().count()
            );
            assert_eq!(issue.verification == "verified", repaired);
            assert_eq!(
                issue.suggested_edit.as_ref().map(|e| e.replacement_text.as_str()),
                repaired.then_some("blue")
            );
            assert_eq!(issue.severity, if repaired { "High" } else { "Info" });
            if !repaired {
                assert!(issue.message.contains('?') && issue.suggested_action.is_none());
                assert!(update_continuity_issue_state(ignore(&root, issue)).is_err());
            }
        }
    }
}
