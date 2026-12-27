// Exercises Inline Continuity Warnings service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::continuity_inline_warnings::InlineContinuityWarningsRequest;
use storytelling_ai_canvas_lib::models::continuity_issue::{ContinuityIssue, ContinuityIssueRange};
use storytelling_ai_canvas_lib::services::continuity::inline_warnings::project_inline_continuity_warnings;

/// Checks that inline warning projection sorts by range and rejects invalid targets.
#[test]
fn inline_warning_projection_sorts_by_range_and_rejects_invalid_targets() {
    let response = project_inline_continuity_warnings(InlineContinuityWarningsRequest {
        document_id: "chapter-1".to_string(),
        document_length: 40,
        issues: vec![
            issue("late", "chapter-1", Some((20, 26)), "open"),
            issue("other-doc", "chapter-2", Some((1, 4)), "open"),
            issue("too-long", "chapter-1", Some((30, 45)), "open"),
            issue("early", "chapter-1", Some((2, 8)), "open"),
        ],
    });

    assert_eq!(
        response.warnings.iter().map(|warning| warning.issue_id.as_str()).collect::<Vec<_>>(),
        vec!["early", "late"]
    );
    assert_eq!(response.skipped_issue_ids, vec!["other-doc", "too-long"]);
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
        severity: "High".to_string(),
        message: format!("{id} message"),
        related_entry_ids: Vec::new(),
        related_fact_ids: Vec::new(),
        suggested_action: None,
        suggested_edit: None,
        status: status.to_string(),
        ..Default::default()
    }
}
