// Implements revision tracking for Change attribution. Revision records preserve preview,
// restore, and attribution data around user-approved changes.
use crate::models::revision::ListRevisionsRequest;
use crate::models::revision_attribution::{
    RevisionAttributionRequest, RevisionAttributionResponse, RevisionSourceCount,
};

use super::revision_history::list_revisions;

/// Defines the SOURCES constant used by Change attribution.
const SOURCES: &[(&str, &str)] = &[
    ("manual", "You"),
    ("autosave", "Autosave"),
    ("ai_assisted", "AI"),
    ("restored", "Restore"),
    ("imported", "Import"),
    ("system", "System"),
];

/// Implements the summarize revision attribution operation for Change attribution.
pub fn summarize_revision_attribution(
    request: RevisionAttributionRequest,
) -> Result<RevisionAttributionResponse, String> {
    let revisions = list_revisions(ListRevisionsRequest {
        project_path: request.project_path,
        target_type: request.target_type,
        story_id: request.story_id,
        document_id: request.document_id,
        entry_id: request.entry_id,
    })?
    .revisions;
    let counts = SOURCES
        .iter()
        .map(|(source, label)| RevisionSourceCount {
            source: (*source).to_string(),
            label: (*label).to_string(),
            count: revisions.iter().filter(|revision| revision.source == *source).count(),
        })
        .collect::<Vec<_>>();
    let count_for = |source: &str| {
        counts.iter().find(|count| count.source == source).map(|count| count.count).unwrap_or(0)
    };
    let manual_count = count_for("manual");
    let ai_assisted_count = count_for("ai_assisted");
    let restored_count = count_for("restored");
    let imported_count = count_for("imported");
    let system_count = count_for("system");
    let latest_source = revisions.first().map(|revision| revision.source.clone());

    Ok(RevisionAttributionResponse {
        trust_summary: trust_summary(
            manual_count,
            count_for("autosave"),
            ai_assisted_count,
            restored_count,
            imported_count,
            system_count,
        ),
        revisions,
        counts,
        manual_count,
        ai_assisted_count,
        restored_count,
        imported_count,
        system_count,
        latest_source,
    })
}

/// Implements the trust summary operation for Change attribution.
fn trust_summary(
    manual_count: usize,
    autosave_count: usize,
    ai_assisted_count: usize,
    restored_count: usize,
    imported_count: usize,
    system_count: usize,
) -> String {
    let mut parts = Vec::new();
    if manual_count > 0 {
        parts.push(format!("{manual_count} manual"));
    }
    if autosave_count > 0 {
        parts.push(format!("{autosave_count} automatic"))
    }
    if ai_assisted_count > 0 {
        parts.push(format!("{ai_assisted_count} AI-assisted"));
    }
    if restored_count > 0 {
        parts.push(format!("{restored_count} restore"));
    }
    if imported_count > 0 {
        parts.push(format!("{imported_count} import"));
    }
    if system_count > 0 {
        parts.push(format!("{system_count} system"));
    }
    if parts.is_empty() {
        "No saved revisions yet.".to_string()
    } else {
        format!("Revision history includes {} change(s).", parts.join(", "))
    }
}
