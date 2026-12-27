// Validates Inline Continuity Warnings parser recovery for model responses that arrive in imperfect formats.
use storytelling_ai_canvas_lib::models::continuity_inline_warnings::InlineContinuityWarningsRequest;
use storytelling_ai_canvas_lib::models::continuity_issue::{ContinuityIssue, ContinuityIssueRange};
use storytelling_ai_canvas_lib::services::continuity::continuity_audit::parse_continuity_audit_response;
use storytelling_ai_canvas_lib::services::continuity::inline_warnings::project_inline_continuity_warnings;

/// Checks that recovered continuity issue can be projected to inline warning.
#[test]
fn recovered_continuity_issue_can_be_projected_to_inline_warning() {
    let parsed = parse_continuity_audit_response(
        r#"{"issues":[{"severity":"High","finding":"Lyra leaves despite the loaded entry.","suggested_action":"Mark the passage for review."}]}"#,
    )
    .expect("parsed");

    let action = &parsed.proposed_actions[0];
    let response = project_inline_continuity_warnings(InlineContinuityWarningsRequest {
        document_id: "chapter-1".to_string(),
        document_length: 48,
        issues: vec![ContinuityIssue {
            id: "issue-recovered".to_string(),
            document_id: "chapter-1".to_string(),
            range: Some(ContinuityIssueRange { start: 5, end: 16 }),
            severity: action["severity"].as_str().unwrap_or("Warning").to_string(),
            message: action["message"].as_str().unwrap_or_default().to_string(),
            related_entry_ids: Vec::new(),
            related_fact_ids: Vec::new(),
            suggested_action: action["suggested_action"].as_str().map(str::to_string),
            suggested_edit: None,
            status: "open".to_string(),
            ..Default::default()
        }],
    });

    assert_eq!(response.warnings.len(), 1);
    assert_eq!(response.warnings[0].severity, "High");
    assert_eq!(response.warnings[0].message, "Lyra leaves despite the loaded entry.");
}
