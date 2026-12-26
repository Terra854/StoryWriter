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

/// Record selected targets before consuming their replies. A missing fixture never opens a socket.
struct AuditProvider {
    replies: Vec<Option<Value>>,
    captured: Vec<AttemptRequest>,
}
impl AttemptProvider for AuditProvider {
    fn provide(&mut self, request: &AttemptRequest) -> Result<Vec<ProviderEvent>, String> {
        self.captured.push(request.clone());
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
    let provider = Arc::new(Mutex::new(AuditProvider { replies, captured: vec![] }));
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
        "# Scene 1\n\nLyra leaves the Citadel.\n\n# Scene 2\n\n{}Lyra leaves again.",
        "Filler paragraph.\n\n".repeat(180)
    );
    project_lifecycle::save_document(&project.path, "story-main", "chapter-1", &manuscript)
        .expect("save document");
    let issue = json!({"action_type":"create_continuity_issue","severity":"High",
        "message":"Lyra leaves despite canon saying she never leaves.",
        "suggested_action":"Rewrite the departure.",
        "evidence":[{"section_id":"section-1","quote":"Lyra leaves the Citadel."}],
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
            note: None,
        })
        .expect("planned");
    assert_eq!(planned.state.status, "planned_revision");
}
