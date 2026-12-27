// Exercises AI Change Attribution service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::revision_attribution::RevisionAttributionRequest;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::revisions::change_attribution::summarize_revision_attribution;
use storytelling_ai_canvas_lib::services::revisions::revision_history::{
    manuscript_target, record_revision,
};

/// Checks that attribution service counts all known sources.
#[test]
fn attribution_service_counts_all_known_sources() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Attribution Service").expect("create");
    for (source, summary) in [
        ("manual", "Saved manuscript document"),
        ("autosave", "Automatic milestone"),
        ("ai_assisted", "Accepted AI edit"),
        ("restored", "Before restoring revision"),
        ("imported", "Imported markdown"),
        ("system", "System migration"),
    ] {
        record_revision(
            &project.path,
            manuscript_target("story-main", "chapter-1", "Chapter 1"),
            source,
            summary,
            "Snapshot",
        )
        .expect("revision");
    }

    let response = summarize_revision_attribution(RevisionAttributionRequest {
        project_path: project.path,
        target_type: "manuscript".to_string(),
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        entry_id: None,
    })
    .expect("summary");

    assert_eq!(response.manual_count, 1);
    assert_eq!(response.ai_assisted_count, 1);
    assert_eq!(response.restored_count, 1);
    assert_eq!(response.imported_count, 1);
    assert_eq!(response.system_count, 1);
    assert_eq!(response.counts.len(), 6);
    assert!(response.counts.iter().any(|count| count.source == "autosave" && count.count == 1));
}
