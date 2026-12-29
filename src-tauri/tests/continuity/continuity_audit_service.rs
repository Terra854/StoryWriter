// Exercises Continuity Audit service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::ai_harness_assistant_chat::AssistantLoadedDocument;
use storytelling_ai_canvas_lib::models::continuity_audit::ContinuityAuditRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_categories::CreateWorldCategoryRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_entries::CreateWorldEntryRequest;
use storytelling_ai_canvas_lib::models::world_store_edit_world_entries::UpdateWorldEntryRequest;
use storytelling_ai_canvas_lib::services::continuity::continuity_audit::run_continuity_audit;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::world_store::create_world_categories::create_world_category;
use storytelling_ai_canvas_lib::services::world_store::create_world_entries::create_world_entry;
use storytelling_ai_canvas_lib::services::world_store::edit_world_entries::update_world_entry;

/// Surface recurring details even without worldbuilding. A match alone is never a finding.
#[test]
fn direct_audit_compares_distant_descriptions_without_inventing_findings() {
    let parent = tempfile::tempdir().unwrap();
    let project = project_lifecycle::create_project(parent.path(), "Recurring detail").unwrap();
    let draft = "# Start\nThe copper medallion showed a hare.\n# Middle\nIt rained.\n# End\nThe copper medallion showed a swan.";
    project_lifecycle::save_document(&project.path, "story-main", "chapter-1", draft).unwrap();
    let reply = serde_json::json!({
        "workflow":"continuity_audit", "status":"success", "user_visible_text":"Reviewed.",
        "proposed_actions":[], "metadata":{}, "warnings":[], "errors":[]
    });
    let request = serde_json::from_value(serde_json::json!({
        "project_path":project.path,"story_id":"story-main","document_id":"chapter-1",
        "model_response":reply.to_string()
    }))
    .unwrap();
    let response = tauri::async_runtime::block_on(run_continuity_audit(request)).unwrap();
    let prepared = response.prepared_request;
    let prompt = &prepared.messages.last().unwrap().content;
    assert!(prompt
        .contains("The copper medallion showed a hare. / The copper medallion showed a swan."));
    assert!(response.issues.is_empty());
    assert_eq!(
        prepared.context_plan.estimated_input_tokens,
        storytelling_ai_canvas_lib::services::ai_harness::budget::estimate_messages(
            &prepared.messages
        )
        .unwrap()
    );
}

/// Check values against both loaded records, independent of their order in the reply.
/// A shorter number embedded in the actual count must not count as a second match.
#[test]
fn disputed_records_use_the_verified_draft_value_and_loaded_titles() {
    let parent = tempfile::tempdir().unwrap();
    let project =
        project_lifecycle::create_project(parent.path(), "Conflicting manifests").unwrap();
    let draft = "The cargo weighed 110 tons. The deck held twelve crates.";
    project_lifecycle::save_document(&project.path, "story-main", "chapter-1", draft).unwrap();
    let reply = serde_json::json!({
        "workflow":"continuity_audit", "status":"success", "user_visible_text":"Reviewed.",
        "proposed_actions":[{
            "action_type":"create_continuity_issue","severity":"High","message":"Both records disagree with the draft.",
            "conflicting_records":[{"title":"Invoice","value":"10 tons"},{"title":"entry_log","value":"110 tons"}],
            "evidence":[{"quote":"The cargo weighed 110 tons."}],
            "suggested_edit":{"original_text":"110 tons","replacement_text":"10 tons"}
        },{
            "action_type":"create_continuity_issue","severity":"High","current_fact":"twelve crates",
            "message":"The deck load conflicts with Invoice and Logbook.",
            "evidence":[{"quote":"The deck held twelve crates."}]
        },{
            "action_type":"create_continuity_issue","severity":"High","current_fact":"cargo",
            "message":"Invoice and Logbook both forbid this cargo.",
            "evidence":[{"quote":"The cargo weighed 110 tons."}]
        }], "metadata":{}, "warnings":[], "errors":[]
    });
    let request = serde_json::from_value(serde_json::json!({
        "project_path":project.path,"story_id":"story-main","document_id":"chapter-1",
        "model_response":reply.to_string(),
        "context_documents":[
            {"story_id":"world-entry","document_id":"entry_bill"},
            {"story_id":"world-entry","document_id":"entry_log"}
        ],
        "loaded_context_documents":[
            {"story_id":"world-entry","document_id":"entry_bill","title":"Invoice",
             "content":"Weight: 10 tons. The deck holds twelve crates.","word_count":8,"scene_count":0},
            {"story_id":"world-entry","document_id":"entry_log","title":"Logbook",
             "content":"Weight: 110 tons. The deck holds nine crates.","word_count":8,"scene_count":0}
        ]
    }))
    .unwrap();
    let result = tauri::async_runtime::block_on(run_continuity_audit(request)).unwrap();
    let issue = &result.issues[0];
    assert_eq!(issue.severity, "Warning");
    assert_eq!(
        issue.message,
        "The draft agrees with Logbook (110 tons) and differs from Invoice (10 tons)."
    );
    assert!(issue.suggested_edit.is_none());
    assert_eq!(result.coverage.unwrap().evidence[&issue.id].len(), 1);
    assert!(result.parsed_response.proposed_actions[0]["suggested_edit"].is_null());
    let prose = &result.issues[1];
    assert_eq!(prose.severity, "Warning");
    assert_eq!(
        prose.message,
        "The draft agrees with Invoice (twelve crates) and differs from Logbook (nine crates)."
    );
    // Merely naming two records is insufficient to infer a dispute about another fact.
    assert_eq!(result.issues[2].severity, "High");
}

/// A direct finding can cite both sides of a contradiction without offering an edit.
#[test]
fn direct_audit_locates_only_unique_manuscript_quotes_in_editor_units() {
    let parent = tempfile::tempdir().unwrap();
    let project = project_lifecycle::create_project(parent.path(), "Quoted evidence").unwrap();
    let draft = "🌊 Green lamp. Silence. Red lamp. Silence. aaa";
    project_lifecycle::save_document(&project.path, "story-main", "chapter-1", draft).unwrap();
    let reply = serde_json::json!({
        "workflow":"continuity_audit", "status":"success", "user_visible_text":"Conflict.",
        "proposed_actions":[
            {"action_type":"create_continuity_issue", "message":"Colors conflict.",
             "severity":"High", "evidence":[{"quote":"Red lamp."},{"quote":"Green lamp."},
             {"quote":"Green lamp."},{"quote":"Silence."},{"quote":"Invented."}]},
            {"action_type":"create_continuity_issue", "message":"Uncertain.",
             "severity":"Info", "evidence":[{"quote":"aa"},{"quote":"Silence."},{"quote":" "}]}
        ], "metadata":{}, "warnings":[], "errors":[]
    });
    let response = tauri::async_runtime::block_on(run_continuity_audit(ContinuityAuditRequest {
        project_path: project.path,
        story_id: Some("story-main".into()),
        document_id: Some("chapter-1".into()),
        model_response: Some(reply.to_string()),
        model_responses: vec![],
        loaded_document: None,
        loaded_context_documents: vec![],
        context_documents: vec![],
        max_passes: None,
    }))
    .unwrap();
    assert_eq!(response.issues.len(), 2);
    assert_eq!(response.issues[0].range.as_ref().unwrap().start, 3);
    assert!(response.issues[1].range.is_none());
    let coverage = response.coverage.unwrap();
    let spans = &coverage.evidence[&response.issues[0].id];
    assert_eq!(spans.iter().map(|s| (s.start, s.end)).collect::<Vec<_>>(), [(3, 14), (24, 33)]);
}

/// Checks that continuity audit first pass sends catalog without full world entry notes.
#[test]
fn continuity_audit_first_pass_sends_catalog_without_full_world_entry_notes() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Continuity Catalog")
        .expect("create project");
    let category = create_world_category(CreateWorldCategoryRequest {
        project_path: project.path.clone(),
        name: "Character".to_string(),
        plural_name: Some("Characters".to_string()),
        icon_key: "user".to_string(),
        accent_color: "#d8a76f".to_string(),
    })
    .expect("category")
    .category;
    let entry = create_world_entry(CreateWorldEntryRequest {
        project_path: project.path.clone(),
        category_id: category.id.clone(),
        name: "Bridge Keeper".to_string(),
        status: "draft".to_string(),
        summary: "Catalog summary only.".to_string(),
    })
    .expect("entry")
    .entry;
    update_world_entry(UpdateWorldEntryRequest {
        project_path: project.path.clone(),
        entry_id: entry.id.clone(),
        category_id: category.id,
        name: entry.name.clone(),
        aliases: Vec::new(),
        status: "draft".to_string(),
        summary: entry.summary,
        notes: "Private note: the keeper broke the rope before dawn.".to_string(),
        facts: Vec::new(),
    })
    .expect("notes");
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "The bridge keeper is mentioned but not checked yet.",
    )
    .expect("save document");

    let response = tauri::async_runtime::block_on(run_continuity_audit(
        ContinuityAuditRequest {
            project_path: project.path,
            story_id: Some("story-main".to_string()),
            document_id: Some("chapter-1".to_string()),
            model_response: Some(r#"{"workflow":"continuity_audit","status":"success","user_visible_text":"No loaded facts checked.","proposed_actions":[],"metadata":{},"warnings":[],"errors":[]}"#.to_string()),
            model_responses: Vec::new(),
            loaded_document: None,
            loaded_context_documents: Vec::new(),
            context_documents: Vec::new(),
            max_passes: None,
        },
    ))
    .expect("audit");

    let prompt = response
        .prepared_request
        .messages
        .iter()
        .map(|message| message.content.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(prompt.contains("world-entry:"));
    assert!(prompt.contains("Bridge Keeper"));
    assert!(prompt.contains("Catalog summary only."));
    assert!(!prompt.contains("keeper broke the rope"));
    assert!(response.prepared_request.context_candidates.is_empty());
}

/// Checks that continuity audit sends the complete active manuscript not only the opening
/// excerpt.
#[test]
fn continuity_audit_sends_the_complete_active_manuscript_not_only_the_opening_excerpt() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Continuity Full Document")
        .expect("create project");
    let middle = "Safe filler line without continuity signal.\n".repeat(140);
    let manuscript = format!(
        "Opening scene has no issue.\n{middle}FINAL CONTRADICTION: Yuzuki walks into noon sunlight at the very end."
    );
    project_lifecycle::save_document(&project.path, "story-main", "chapter-1", &manuscript)
        .expect("save document");

    let response = tauri::async_runtime::block_on(run_continuity_audit(
        ContinuityAuditRequest {
            project_path: project.path,
            story_id: Some("story-main".to_string()),
            document_id: Some("chapter-1".to_string()),
            model_response: Some(r#"{"workflow":"continuity_audit","status":"success","user_visible_text":"Prepared full audit.","proposed_actions":[],"metadata":{},"warnings":[],"errors":[]}"#.to_string()),
            model_responses: Vec::new(),
            loaded_document: None,
            loaded_context_documents: Vec::new(),
            context_documents: Vec::new(),
            max_passes: None,
        },
    ))
    .expect("audit");

    let prompt = response
        .prepared_request
        .messages
        .iter()
        .map(|message| message.content.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(manuscript.len() > 4_000);
    assert!(prompt.contains("Active manuscript text (complete document"));
    assert!(prompt.contains("Opening scene has no issue."));
    assert!(
        prompt.contains("FINAL CONTRADICTION: Yuzuki walks into noon sunlight at the very end.")
    );
    assert!(response.prepared_request.active_document.excerpt.contains("FINAL CONTRADICTION"));
}

/// Checks that continuity audit uses open loaded version for model requested world entry.
#[test]
fn continuity_audit_uses_open_loaded_version_for_model_requested_world_entry() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Continuity Open Context")
        .expect("create project");
    let category = create_world_category(CreateWorldCategoryRequest {
        project_path: project.path.clone(),
        name: "Character".to_string(),
        plural_name: Some("Characters".to_string()),
        icon_key: "user".to_string(),
        accent_color: "#d8a76f".to_string(),
    })
    .expect("category")
    .category;
    let entry = create_world_entry(CreateWorldEntryRequest {
        project_path: project.path.clone(),
        category_id: category.id.clone(),
        name: "Yuzuki Akiyama".to_string(),
        status: "draft".to_string(),
        summary: "Character catalog summary.".to_string(),
    })
    .expect("entry")
    .entry;
    update_world_entry(UpdateWorldEntryRequest {
        project_path: project.path.clone(),
        entry_id: entry.id.clone(),
        category_id: category.id,
        name: entry.name.clone(),
        aliases: Vec::new(),
        status: "draft".to_string(),
        summary: entry.summary,
        notes: "Saved notes say Yuzuki has red eyes.".to_string(),
        facts: Vec::new(),
    })
    .expect("notes");
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "Yuzuki has blue eyes in the current draft.",
    )
    .expect("save document");

    let requested_entry_id = entry.id.strip_prefix("entry_").unwrap_or(&entry.id);
    let first_response = format!(
        r#"<|tool_call>call:request_context_documents{{document_ids:[<|"|>world-entry:{}<|"|>]}}<tool_call|><|tool_response>"#,
        requested_entry_id
    );
    let final_response = format!(
        r#"{{"workflow":"continuity_audit","status":"success","user_visible_text":"Open entry checked.","proposed_actions":[{{"action_type":"create_continuity_issue","severity":"Info","message":"The open Yuzuki entry says blue eyes, matching the draft.","related_entry_ids":["{}"]}}],"metadata":{{}},"warnings":[],"errors":[]}}"#,
        entry.id
    );

    let open_entry_notes = format!(
        "Unsaved open entry says Yuzuki has blue eyes.\n{}FINAL OPEN ENTRY MARKER: blue eyes remain canon.",
        "Open entry filler.\n".repeat(260)
    );
    let response = tauri::async_runtime::block_on(run_continuity_audit(ContinuityAuditRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        model_response: None,
        model_responses: vec![first_response, final_response],
        loaded_document: None,
        loaded_context_documents: vec![AssistantLoadedDocument {
            story_id: "world-entry".to_string(),
            document_id: entry.id.clone(),
            title: "Yuzuki Akiyama".to_string(),
            content: open_entry_notes.clone(),
            word_count: 500,
            scene_count: 0,
        }],
        context_documents: Vec::new(),
        max_passes: None,
    }))
    .expect("audit");

    let prompt = response
        .prepared_request
        .messages
        .iter()
        .map(|message| message.content.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(prompt.contains("Unsaved open entry says Yuzuki has blue eyes."));
    assert!(open_entry_notes.len() > 4_000);
    assert!(prompt.contains("FINAL OPEN ENTRY MARKER: blue eyes remain canon."));
    assert!(prompt.contains("using open editor version"));
    assert!(!prompt.contains("Saved notes say Yuzuki has red eyes."));
    assert_eq!(response.retrieval_steps.len(), 1);
    assert_eq!(response.retrieval_steps[0].requested_documents[0].resolution, "added");
    assert_eq!(response.issues.len(), 1);
}

/// Checks that continuity audit continues when model requests bare world entry id.
#[test]
fn continuity_audit_continues_when_model_requests_bare_world_entry_id() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Continuity Bare Id").expect("create");
    let category = create_world_category(CreateWorldCategoryRequest {
        project_path: project.path.clone(),
        name: "Character".to_string(),
        plural_name: Some("Characters".to_string()),
        icon_key: "user".to_string(),
        accent_color: "#d8a76f".to_string(),
    })
    .expect("category")
    .category;
    let entry = create_world_entry(CreateWorldEntryRequest {
        project_path: project.path.clone(),
        category_id: category.id.clone(),
        name: "Yuzuki Akiyama".to_string(),
        status: "draft".to_string(),
        summary: "Character catalog summary.".to_string(),
    })
    .expect("entry")
    .entry;
    update_world_entry(UpdateWorldEntryRequest {
        project_path: project.path.clone(),
        entry_id: entry.id.clone(),
        category_id: category.id,
        name: entry.name.clone(),
        aliases: Vec::new(),
        status: "draft".to_string(),
        summary: entry.summary,
        notes: "Yuzuki is harmed by direct sunlight.".to_string(),
        facts: Vec::new(),
    })
    .expect("notes");
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "Yuzuki stands in noon sunlight.",
    )
    .expect("save document");

    let first_response = format!(
        r#"{{"workflow":"continuity_audit","status":"requesting_context","user_visible_text":"Requesting necessary worldbuilding documents.","proposed_actions":[{{"action_type":"request_context_documents","document_ids":["{}"],"metadata":{{}}}}],"metadata":{{}},"warnings":[],"errors":[]}}"#,
        entry.id
    );
    let final_response = r#"{"workflow":"continuity_audit","status":"success","user_visible_text":"One continuity issue found.","proposed_actions":[{"action_type":"create_continuity_issue","severity":"High","message":"Yuzuki stands in noon sunlight despite the loaded entry saying direct sunlight harms her."}],"metadata":{},"warnings":[],"errors":[]}"#.to_string();

    let response = tauri::async_runtime::block_on(run_continuity_audit(ContinuityAuditRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        model_response: None,
        model_responses: vec![first_response, final_response],
        loaded_document: None,
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
        max_passes: None,
    }))
    .expect("audit");

    assert_eq!(response.retrieval_steps.len(), 1);
    assert!(response.retrieval_steps[0].continued);
    assert_eq!(response.retrieval_steps[0].requested_documents[0].resolution, "added");
    assert_eq!(response.issues.len(), 1);
    assert_eq!(response.issues[0].severity, "High");
}

/// A summary cannot justify a new model call, even when a second fixture could invent an edit.
#[test]
fn continuity_summary_only_is_unverified_without_a_follow_up() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Continuity Repair").expect("create");
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "Yuzuki has no reflection and appears in daylight.",
    )
    .expect("save document");

    let summary_only = r#"{"workflow":"continuity_audit","status":"success","user_visible_text":"The manuscript contains several high-severity contradictions involving Yuzuki's abilities.","proposed_actions":[],"metadata":{},"warnings":[],"errors":[]}"#.to_string();
    let structured = r#"{"workflow":"continuity_audit","status":"success","user_visible_text":"1 continuity issue found.","proposed_actions":[{"action_type":"create_continuity_issue","severity":"High","message":"Yuzuki appears in daylight despite loaded vampire rules saying this is impossible.","related_entry_ids":["entry_yuzuki"],"suggested_action":"Move the scene to night or establish a canon exception.","suggested_edit":{"original_text":"appears in daylight","replacement_text":"appears after sunset","review_mode":"replace"}}],"metadata":{},"warnings":[],"errors":[]}"#.to_string();

    let response = tauri::async_runtime::block_on(run_continuity_audit(ContinuityAuditRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        model_response: None,
        model_responses: vec![summary_only, structured],
        loaded_document: None,
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
        max_passes: None,
    }))
    .expect("audit");

    let prompt = response
        .prepared_request
        .messages
        .iter()
        .map(|message| message.content.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(!prompt.contains("Correction required"));
    assert!(response.issues.is_empty());
    assert!(response.parsed_response.proposed_actions.is_empty());
    assert_eq!(response.parsed_response.status, "partial");
    assert_eq!(response.parsed_response.metadata["verification"], "unverified");
    assert!(response.parsed_response.user_visible_text.contains("Yuzuki"));
}

/// An unverified claim must never gain a synthetic severity, suggestion or standalone issue.
#[test]
fn continuity_summary_cannot_be_promoted_to_a_finding() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Continuity Invalid").expect("create");
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "Yuzuki appears in daylight.",
    )
    .expect("save document");

    let response = tauri::async_runtime::block_on(run_continuity_audit(
        ContinuityAuditRequest {
            project_path: project.path,
            story_id: Some("story-main".to_string()),
            document_id: Some("chapter-1".to_string()),
            model_response: Some(r#"{"workflow":"continuity_audit","status":"success","user_visible_text":"The manuscript contains several high-severity contradictions.","proposed_actions":[],"metadata":{},"warnings":[],"errors":[]}"#.to_string()),
            model_responses: Vec::new(),
            loaded_document: None,
            loaded_context_documents: Vec::new(),
            context_documents: Vec::new(),
            max_passes: Some(1),
        },
    ))
    .expect("reviewable summary");

    assert!(response.issues.is_empty());
    assert_eq!(response.parsed_response.status, "partial");
    assert!(response.parsed_response.warnings.iter().any(|warning| warning.contains("Unverified")));
}

/// Checks that continuity audit recovers gemma nested issue actions.
#[test]
fn continuity_audit_recovers_gemma_nested_issue_actions() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Continuity Gemma").expect("create");
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "Yuzuki stepped into the noon sun without pain. Her reflection shone clearly in the mirror.",
    )
    .expect("save document");

    let model_response = r#"```json
{
  "overview": "The manuscript contains several high-severity contradictions regarding Yuzuki's known traits.",
  "proposed_actions": [
    {
      "create_continuity_issue": {
        "severity": "High",
        "description": "Yuzuki is harmed by direct sunlight, yet the text states she stepped into the noon sun without pain.",
        "suggested_action": "Move the scene to night or establish a canon exception.",
        "suggested_edit": {
          "original_text": "Yuzuki stepped into the noon sun without pain.",
          "replacement_text": "Yuzuki stepped into the moonlight without pain."
        }
      }
    },
    {
      "create_continuity_issue": {
        "severity": "High",
        "description": "Yuzuki has no reflection, but the manuscript says her reflection shone clearly in the mirror.",
        "suggested_action": "Remove the reflection or mark this as an intentional exception.",
        "suggested_edit": {
          "original_text": "Her reflection shone clearly in the mirror.",
          "replacement_text": "No reflection answered her from the mirror."
        }
      }
    }
  ]
}
```"#;

    let response = tauri::async_runtime::block_on(run_continuity_audit(ContinuityAuditRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        model_response: Some(model_response.to_string()),
        model_responses: Vec::new(),
        loaded_document: None,
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
        max_passes: None,
    }))
    .expect("audit");

    assert_eq!(
        response.parsed_response.user_visible_text,
        "The manuscript contains several high-severity contradictions regarding Yuzuki's known traits."
    );
    assert_eq!(response.issues.len(), 2);
    assert_eq!(response.issues[0].severity, "High");
    assert!(response.issues[0].message.contains("direct sunlight"));
    // Recover the provider's location while keeping source-free edits review-only.
    assert!(response.issues[1].range.is_some());
    assert!(response.issues[1].suggested_edit.is_none());
    assert_eq!(response.issues[1].verification, "unverified");
}

/// Checks that continuity audit recovers nonstandard findings list.
#[test]
fn continuity_audit_recovers_nonstandard_findings_list() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Continuity Findings").expect("create");
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "Yuzuki stepped into direct sunlight and cast a perfect reflection.",
    )
    .expect("save document");

    let model_response = r#"{
  "overview": "Two continuity problems found.",
  "findings": [
    {
      "severity": "High",
      "issue": "Yuzuki survives direct sunlight despite the loaded profile saying sunlight is lethal.",
      "recommendation": "Move the scene to night or establish an explicit exception.",
      "edit": {
        "before": "Yuzuki stepped into direct sunlight",
        "after": "Yuzuki stepped into moonlight"
      }
    },
    {
      "severity": "Warning",
      "contradiction": "Yuzuki casts a reflection even though the vampire profile says she has none.",
      "suggestion": "Remove the reflection beat unless this is an intentional canon exception."
    }
  ]
}"#;

    let response = tauri::async_runtime::block_on(run_continuity_audit(ContinuityAuditRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        model_response: Some(model_response.to_string()),
        model_responses: Vec::new(),
        loaded_document: None,
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
        max_passes: None,
    }))
    .expect("audit");

    assert_eq!(response.issues.len(), 2);
    assert_eq!(response.issues[0].severity, "High");
    assert!(response.issues[0].message.contains("direct sunlight"));
    assert!(response.issues[0].range.is_some());
    assert!(response.issues[0].suggested_edit.is_none());
    assert_eq!(
        response.issues[1].suggested_action.as_deref(),
        Some("Remove the reflection beat unless this is an intentional canon exception.")
    );
}

/// Checks that continuity audit hides suggested edits that do not match manuscript text.
#[test]
fn continuity_audit_hides_suggested_edits_that_do_not_match_manuscript_text() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Continuity Invalid Edit")
        .expect("create");
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "Yuzuki appears in daylight.",
    )
    .expect("save document");

    let model_response = r#"{"workflow":"continuity_audit","status":"success","user_visible_text":"One issue found.","proposed_actions":[{"action_type":"create_continuity_issue","severity":"High","message":"Yuzuki appears in daylight despite sunlight being dangerous.","suggested_action":"Move the scene away from direct sun.","suggested_edit":{"original_text":"Yuzuki stands under the noon sun.","replacement_text":"Yuzuki waits after sunset.","review_mode":"replace"}}],"metadata":{},"warnings":[],"errors":[]}"#;

    let response = tauri::async_runtime::block_on(run_continuity_audit(ContinuityAuditRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        model_response: Some(model_response.to_string()),
        model_responses: Vec::new(),
        loaded_document: None,
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
        max_passes: None,
    }))
    .expect("audit");

    assert_eq!(response.issues.len(), 1);
    assert!(response.issues[0].suggested_edit.is_none());
    assert!(response.issues[0]
        .suggested_action
        .as_deref()
        .expect("suggested action")
        .contains("Suggested diff was hidden"));
    assert!(response
        .parsed_response
        .warnings
        .iter()
        .any(|warning| warning.contains("Removed invalid suggested edit")));
    assert!(response.parsed_response.proposed_actions[0].get("suggested_edit").is_none());
}

/// Checks that continuity audit reanchors suggested edit when range is wrong but text is
/// unique.
#[test]
fn continuity_audit_reanchors_suggested_edit_when_range_is_wrong_but_text_is_unique() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Continuity Reanchor").expect("create");
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "The curtains were closed. Yuzuki appears in daylight. Yuzuki cannot stand daylight.",
    )
    .expect("save document");

    let model_response = r#"{"workflow":"continuity_audit","status":"success","user_visible_text":"One issue found.","proposed_actions":[{"action_type":"create_continuity_issue","severity":"High","message":"Yuzuki appears in daylight despite sunlight being dangerous.","claim_kind":"internal_contradiction","evidence":[{"quote":"Yuzuki appears in daylight"},{"quote":"Yuzuki cannot stand daylight."}],"suggested_edit":{"range":{"start":0,"end":10},"original_text":"Yuzuki appears in daylight","replacement_text":"Yuzuki appears after sunset","review_mode":"replace"}}],"metadata":{},"warnings":[],"errors":[]}"#;

    let response = tauri::async_runtime::block_on(run_continuity_audit(ContinuityAuditRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        model_response: Some(model_response.to_string()),
        model_responses: Vec::new(),
        loaded_document: None,
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
        max_passes: None,
    }))
    .expect("audit");

    let edit = response.issues[0].suggested_edit.as_ref().expect("valid edit");
    assert_eq!(edit.original_text, "Yuzuki appears in daylight");
    assert_eq!(edit.replacement_text, "Yuzuki appears after sunset");
    assert_eq!(edit.range.as_ref().expect("range").start, 26);
    assert_eq!(response.issues[0].range, edit.range);
}

/// Checks that continuity audit requests corrected suggested diffs before returning findings.
#[test]
fn continuity_audit_requests_corrected_suggested_diffs_before_returning_findings() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Continuity Repair Diff").expect("create");
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "Yuzuki appears in daylight. Yuzuki cannot stand daylight.",
    )
    .expect("save document");

    let invalid_response = r#"{"workflow":"continuity_audit","status":"success","user_visible_text":"One issue found.","proposed_actions":[{"action_type":"create_continuity_issue","id":"issue_daylight","severity":"High","message":"Yuzuki appears in daylight despite sunlight being dangerous.","suggested_action":"Move the scene away from direct sun.","suggested_edit":{"original_text":"Yuzuki stands under the noon sun.","replacement_text":"Yuzuki waits after sunset.","review_mode":"replace"}}],"metadata":{},"warnings":[],"errors":[]}"#.to_string();
    let corrected_response = r#"{"workflow":"continuity_audit","status":"success","user_visible_text":"One issue found.","proposed_actions":[{"action_type":"create_continuity_issue","id":"issue_daylight","severity":"High","message":"Yuzuki appears in daylight despite sunlight being dangerous.","suggested_action":"Move the scene away from direct sun.","claim_kind":"internal_contradiction","evidence":[{"quote":"Yuzuki appears in daylight"},{"quote":"Yuzuki cannot stand daylight."}],"suggested_edit":{"original_text":"Yuzuki appears in daylight","replacement_text":"Yuzuki appears after sunset","review_mode":"replace"}}],"metadata":{},"warnings":[],"errors":[]}"#.to_string();

    let response = tauri::async_runtime::block_on(run_continuity_audit(ContinuityAuditRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        model_response: None,
        model_responses: vec![invalid_response, corrected_response],
        loaded_document: None,
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
        max_passes: None,
    }))
    .expect("audit");

    let edit = response.issues[0].suggested_edit.as_ref().expect("valid edit");
    assert_eq!(edit.original_text, "Yuzuki appears in daylight");
    assert_eq!(edit.replacement_text, "Yuzuki appears after sunset");
    assert!(response
        .parsed_response
        .warnings
        .iter()
        .any(|warning| warning.contains("corrected continuity suggested diffs")));
    let prompt = response.prepared_request.messages.last().expect("prompt").content.as_str();
    assert!(prompt.contains("Correction required"));
    assert!(prompt.contains("cannot all be safely applied"));
}

/// Checks that continuity audit hides overlapping suggested diffs when repair is unavailable.
#[test]
fn continuity_audit_hides_overlapping_suggested_diffs_when_repair_is_unavailable() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Continuity Overlap").expect("create");
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "Yuzuki appears in daylight and smiles. Yuzuki cannot stand daylight.",
    )
    .expect("save document");

    let model_response = r#"{"workflow":"continuity_audit","status":"success","user_visible_text":"Two issues found.","proposed_actions":[{"action_type":"create_continuity_issue","id":"issue_daylight","severity":"High","message":"The manuscript gives incompatible accounts of daylight.","claim_kind":"internal_contradiction","evidence":[{"quote":"Yuzuki appears in daylight"},{"quote":"Yuzuki cannot stand daylight."}],"suggested_edit":{"original_text":"Yuzuki appears in daylight","replacement_text":"Yuzuki appears after sunset"}},{"action_type":"create_continuity_issue","id":"issue_smile","severity":"Warning","message":"The beat should also include pain.","claim_kind":"internal_contradiction","evidence":[{"quote":"appears in daylight and smiles"},{"quote":"Yuzuki cannot stand daylight."}],"suggested_edit":{"original_text":"appears in daylight and smiles","replacement_text":"appears after sunset and winces"}}],"metadata":{},"warnings":[],"errors":[]}"#;

    let response = tauri::async_runtime::block_on(run_continuity_audit(ContinuityAuditRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        model_response: Some(model_response.to_string()),
        model_responses: Vec::new(),
        loaded_document: None,
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
        max_passes: None,
    }))
    .expect("audit");

    assert_eq!(response.issues.len(), 2);
    assert!(response.issues.iter().all(|issue| issue.suggested_edit.is_none()));
    assert!(response
        .parsed_response
        .warnings
        .iter()
        .any(|warning| warning.contains("conflicting suggested edit")));
    assert!(response
        .parsed_response
        .proposed_actions
        .iter()
        .all(|action| action.get("suggested_edit").is_none()));
}

/// Checks that continuity audit deduplicates repeated findings before display.
#[test]
fn continuity_audit_deduplicates_repeated_findings_before_display() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Continuity Dedupe").expect("create");
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "Yuzuki appears in daylight and smiles.",
    )
    .expect("save document");
    let model_response = r#"{"workflow":"continuity_audit","status":"success","user_visible_text":"Two duplicated issues found.","proposed_actions":[{"action_type":"create_continuity_issue","id":"issue_daylight_a","severity":"High","message":"Yuzuki appears in daylight despite sunlight being dangerous.","suggested_action":"Move the beat away from direct sun."},{"action_type":"create_continuity_issue","id":"issue_daylight_b","severity":"High","message":"Yuzuki appears in daylight despite sunlight being dangerous.","suggested_action":"Move the beat away from direct sun."}],"metadata":{},"warnings":[],"errors":[]}"#;

    let response = tauri::async_runtime::block_on(run_continuity_audit(ContinuityAuditRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        model_response: Some(model_response.to_string()),
        model_responses: Vec::new(),
        loaded_document: None,
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
        max_passes: None,
    }))
    .expect("audit");

    assert_eq!(response.issues.len(), 1);
    assert_eq!(response.issues[0].id, "issue_daylight_a");
    assert!(response
        .parsed_response
        .warnings
        .iter()
        .any(|warning| warning.contains("Merged duplicate continuity issue")));
    assert_eq!(response.parsed_response.proposed_actions.len(), 1);
}

/// Checks that continuity audit recovers nested issue details from descriptive workflow
/// response.
#[test]
fn continuity_audit_recovers_nested_issue_details_from_descriptive_workflow_response() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Continuity Live Shape").expect("create");
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "Yuzuki walked in noon sunlight and cast a clear reflection.",
    )
    .expect("save document");

    let model_response = r#"```json
{
  "workflow": "Continuity Audit initiated against Manuscript text using Loaded Facts.",
  "continuity_audit": [
    {
      "issue_id": "CI-001",
      "description": "Direct Contradiction: Yuzuki cast a clear reflection, contradicting the loaded fact that she has no reflection.",
      "severity": "High",
      "create_continuity_issue": {
        "issue_type": "Direct Contradiction",
        "source_text": "cast a clear reflection",
        "conflicting_fact": "Yuzuki has no reflection.",
        "resolution_suggestion": "Change the line so Yuzuki casts no reflection."
      }
    },
    {
      "issue_id": "CI-002",
      "description": "Missing consequence: Yuzuki walks in noon sunlight without any harm despite the loaded fact that direct sunlight hurts her.",
      "severity": "Medium",
      "create_continuity_issue": {
        "issue_type": "Missing Consequence",
        "source_text": "walked in noon sunlight",
        "resolution_suggestion": "Add pain, shielding, or move the scene out of direct sunlight."
      }
    }
  ]
}
```"#;

    let response = tauri::async_runtime::block_on(run_continuity_audit(ContinuityAuditRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        model_response: Some(model_response.to_string()),
        model_responses: Vec::new(),
        loaded_document: None,
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
        max_passes: None,
    }))
    .expect("audit");

    assert_eq!(response.issues.len(), 2);
    assert_eq!(response.issues[0].severity, "High");
    assert!(response.issues[0].message.contains("clear reflection"));
    assert_eq!(
        response.issues[0].suggested_action.as_deref(),
        Some("Change the line so Yuzuki casts no reflection.")
    );
    assert_eq!(response.issues[1].severity, "Warning");
}
