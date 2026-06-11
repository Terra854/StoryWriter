// Locks the Tauri command contract for AI Change Attribution and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::revisions_change_attribution::summarize_revision_attribution;
use storytelling_ai_canvas_lib::models::revision_attribution::RevisionAttributionRequest;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::revisions::revision_history::{
    manuscript_target, record_revision,
};

/// Checks that attribution command distinguishes manual and ai assisted revisions.
#[test]
fn attribution_command_distinguishes_manual_and_ai_assisted_revisions() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Attribution Contract").expect("create");
    record_revision(
        &project.path,
        manuscript_target("story-main", "chapter-1", "Chapter 1"),
        "manual",
        "Saved manuscript document",
        "Manual draft",
    )
    .expect("manual revision");
    record_revision(
        &project.path,
        manuscript_target("story-main", "chapter-1", "Chapter 1"),
        "ai_assisted",
        "Accepted AI edit",
        "Before accepted AI edit",
    )
    .expect("ai revision");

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
    assert_eq!(response.latest_source.as_deref(), Some("ai_assisted"));
    assert!(response.trust_summary.contains("1 manual"));
    assert!(response.trust_summary.contains("1 AI-assisted"));
}
