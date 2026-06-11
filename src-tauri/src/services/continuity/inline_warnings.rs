// Implements continuity-review behavior for Inline warnings. Findings and suggested edits stay
// reviewable instead of mutating manuscript files directly.
use crate::models::continuity_inline_warnings::{
    InlineContinuityWarning, InlineContinuityWarningsRequest, InlineContinuityWarningsResponse,
};

/// Implements the project inline continuity warnings operation for Inline warnings.
pub fn project_inline_continuity_warnings(
    request: InlineContinuityWarningsRequest,
) -> InlineContinuityWarningsResponse {
    let mut warnings = Vec::new();
    let mut skipped_issue_ids = Vec::new();

    for issue in request.issues {
        let issue_id = issue.id.clone();
        let Some(range) = issue.range.clone() else {
            skipped_issue_ids.push(issue_id);
            continue;
        };

        if issue.document_id != request.document_id
            || !issue.status.eq_ignore_ascii_case("open")
            || range.start >= range.end
            || range.end > request.document_length
        {
            skipped_issue_ids.push(issue_id);
            continue;
        }

        warnings.push(InlineContinuityWarning {
            id: format!("inline-warning-{}", issue.id),
            issue_id: issue.id,
            document_id: issue.document_id,
            range,
            severity: issue.severity,
            message: issue.message,
            related_entry_ids: issue.related_entry_ids,
            related_fact_ids: issue.related_fact_ids,
            suggested_action: issue.suggested_action,
        });
    }

    warnings.sort_by(|left, right| {
        left.range
            .start
            .cmp(&right.range.start)
            .then_with(|| left.range.end.cmp(&right.range.end))
            .then_with(|| left.issue_id.cmp(&right.issue_id))
    });

    InlineContinuityWarningsResponse { warnings, skipped_issue_ids }
}
