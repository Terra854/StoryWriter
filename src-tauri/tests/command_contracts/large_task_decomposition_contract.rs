// Locks the Tauri command contract for Large Task Decomposition and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::continuity::{
    create_planned_revision_from_continuity_issue, update_continuity_issue_state,
};
use storytelling_ai_canvas_lib::cmd::continuity_audit::run_continuity_audit;
use storytelling_ai_canvas_lib::models::ai_harness_model_connection_profiles::{
    ModelProfileDraft, SaveModelProfileRequest,
};
use storytelling_ai_canvas_lib::models::continuity_audit::ContinuityAuditRequest;
use storytelling_ai_canvas_lib::models::continuity_issue_state::{
    PlannedRevisionFromContinuityIssueRequest, UpdateContinuityIssueStateRequest,
};
use storytelling_ai_canvas_lib::models::model_profile::TemperatureDefaults;
use storytelling_ai_canvas_lib::services::ai_harness::model_connection_profiles::save_model_profile_in;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that decomposed continuity audit reports route trace and persists issue state.
#[test]
fn decomposed_continuity_audit_reports_route_trace_and_persists_issue_state() {
    let parent = tempfile::tempdir().expect("temp parent");
    let app_data = tempfile::tempdir().expect("temp app data");
    std::env::set_var("STORYWRITER_APP_DATA_DIR", app_data.path());
    save_model_profile_in(
        app_data.path(),
        SaveModelProfileRequest { profile: profile_draft(true), make_active: true },
    )
    .expect("save profile");

    let project = project_lifecycle::create_project(parent.path(), "Large Continuity")
        .expect("create project");
    let manuscript = format!(
        "# Scene 1\n\nLyra leaves the Citadel.\n\n# Scene 2\n\n{}Lyra leaves again.",
        "Filler paragraph.\n\n".repeat(240)
    );
    project_lifecycle::save_document(&project.path, "story-main", "chapter-1", &manuscript)
        .expect("save document");
    let model_response = r#"{"workflow":"continuity_audit","status":"success","user_visible_text":"Found one issue.","proposed_actions":[{"action_type":"create_continuity_issue","severity":"High","message":"Lyra leaves despite canon saying she never leaves.","suggested_action":"Rewrite the departure.","suggested_edit":{"original_text":"Lyra leaves the Citadel.","replacement_text":"Lyra remains inside the Citadel.","review_mode":"replace"}}],"metadata":{},"warnings":[],"errors":[]}"#;

    let response = tauri::async_runtime::block_on(run_continuity_audit(ContinuityAuditRequest {
        project_path: project.path.clone(),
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

    let rerun = tauri::async_runtime::block_on(run_continuity_audit(ContinuityAuditRequest {
        project_path: project.path.clone(),
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        model_response: Some(model_response.to_string()),
        model_responses: Vec::new(),
        loaded_document: None,
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
        max_passes: None,
    }))
    .expect("rerun");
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
    std::env::remove_var("STORYWRITER_APP_DATA_DIR");
}

/// Builds a profile draft fixture used by this test module.
fn profile_draft(decomposition_enabled: bool) -> ModelProfileDraft {
    ModelProfileDraft {
        id: Some("profile-local".to_string()),
        name: "Local".to_string(),
        model_service_address: "http://localhost:8001".to_string(),
        model_name: "local-model".to_string(),
        request_mode: "openai_compatible".to_string(),
        context_limit: 32_768,
        api_key: None,
        temperature_defaults: TemperatureDefaults::default(),
        decomposition_enabled,
        broad_rewrite_strategy: "full_document_markdown".to_string(),
        supports_json_response_format: true,
    }
}
