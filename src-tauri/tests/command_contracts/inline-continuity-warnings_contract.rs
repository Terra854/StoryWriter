// Locks the Tauri command contract for Inline Continuity Warnings and protects the payload
// shape consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::continuity::get_continuity_warnings;
use storytelling_ai_canvas_lib::models::continuity_inline_warnings::InlineContinuityWarningsRequest;
use storytelling_ai_canvas_lib::models::continuity_issue::{ContinuityIssue, ContinuityIssueRange};

/// Checks that inline continuity warning command returns only ranged open issues.
#[test]
fn inline_continuity_warning_command_returns_only_ranged_open_issues() {
    let response = get_continuity_warnings(InlineContinuityWarningsRequest {
        document_id: "chapter-1".to_string(),
        document_length: 32,
        issues: vec![
            issue("issue-ranged", "chapter-1", Some((4, 11)), "open"),
            issue("issue-unranged", "chapter-1", None, "open"),
            issue("issue-resolved", "chapter-1", Some((12, 16)), "resolved"),
        ],
    })
    .expect("warnings response");

    assert_eq!(response.warnings.len(), 1);
    assert_eq!(response.warnings[0].issue_id, "issue-ranged");
    assert_eq!(response.warnings[0].range.start, 4);
    assert_eq!(response.skipped_issue_ids, vec!["issue-unranged", "issue-resolved"]);
}

/// Builds a continuity issue fixture with a ranged manuscript target.
fn issue(
    id: &str,
    document_id: &str,
    range: Option<(usize, usize)>,
    status: &str,
) -> ContinuityIssue {
    ContinuityIssue {
        id: id.to_string(),
        document_id: document_id.to_string(),
        range: range.map(|(start, end)| ContinuityIssueRange { start, end }),
        severity: "Warning".to_string(),
        message: "Continuity problem.".to_string(),
        related_entry_ids: vec!["entry_lyra".to_string()],
        related_fact_ids: Vec::new(),
        suggested_action: Some("Review the marked passage.".to_string()),
        suggested_edit: None,
        status: status.to_string(),
        ..Default::default()
    }
}
