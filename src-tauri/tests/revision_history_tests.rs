// Exercises the Revision History backend feature through its command contracts and service tests.
use storytelling_ai_canvas_lib::cmd::revisions::{
    list_revisions, preview_revision, restore_revision,
};
use storytelling_ai_canvas_lib::models::document_store_edit_manuscript_text::EditManuscriptTextRequest;
use storytelling_ai_canvas_lib::models::revision::{
    ListRevisionsRequest, PreviewRevisionRequest, RestoreRevisionRequest,
};
use storytelling_ai_canvas_lib::models::world_store_create_world_categories::CreateWorldCategoryRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_entries::CreateWorldEntryRequest;
use storytelling_ai_canvas_lib::models::world_store_edit_world_entries::{
    ReadWorldEntryRequest, UpdateWorldEntryRequest,
};
use storytelling_ai_canvas_lib::services::document_store::edit_manuscript_text::edit_manuscript_text;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::world_store::create_world_categories::create_world_category;
use storytelling_ai_canvas_lib::services::world_store::create_world_entries::create_world_entry;
use storytelling_ai_canvas_lib::services::world_store::edit_world_entries::{
    read_world_entry, update_world_entry,
};

/// Checks that manuscript saves create previewable restorable revisions.
#[test]
fn manuscript_saves_create_previewable_restorable_revisions() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Revision Project").expect("create");

    project_lifecycle::save_document_with_title(
        &project.path,
        "story-main",
        "chapter-1",
        "First saved version.",
        Some("Opening"),
    )
    .expect("first save");
    project_lifecycle::save_document_with_title(
        &project.path,
        "story-main",
        "chapter-1",
        "Second saved version.",
        Some("Opening"),
    )
    .expect("second save");

    let revisions = list_revisions(ListRevisionsRequest {
        project_path: project.path.clone(),
        target_type: "manuscript".to_string(),
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        entry_id: None,
    })
    .expect("list revisions")
    .revisions;

    assert!(revisions.len() >= 2);
    assert_eq!(revisions[0].source, "manual");

    let preview = preview_revision(PreviewRevisionRequest {
        project_path: project.path.clone(),
        revision_id: revisions[0].id.clone(),
    })
    .expect("preview");
    assert_eq!(preview.content, "First saved version.");

    let restored = restore_revision(RestoreRevisionRequest {
        project_path: project.path.clone(),
        revision_id: revisions[0].id.clone(),
        expected_current_content: Some("Second saved version.".to_string()),
    })
    .expect("restore");

    let document =
        project_lifecycle::read_document(&project.path, "story-main", "chapter-1").expect("read");
    assert_eq!(document.content, "First saved version.");
    assert_eq!(restored.created_revision.expect("created restore revision").source, "restored");
}

/// Checks that restore rejects unsaved current manuscript content.
#[test]
fn restore_rejects_unsaved_current_manuscript_content() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Dirty Revision Project").expect("create");

    project_lifecycle::save_document_with_title(
        &project.path,
        "story-main",
        "chapter-1",
        "First saved version.",
        Some("Opening"),
    )
    .expect("first save");
    project_lifecycle::save_document_with_title(
        &project.path,
        "story-main",
        "chapter-1",
        "Second saved version.",
        Some("Opening"),
    )
    .expect("second save");
    let mut revisions = list_revisions(ListRevisionsRequest {
        project_path: project.path.clone(),
        target_type: "manuscript".to_string(),
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        entry_id: None,
    })
    .expect("list")
    .revisions;
    let revision = revisions.remove(0);

    let error = restore_revision(RestoreRevisionRequest {
        project_path: project.path,
        revision_id: revision.id,
        expected_current_content: Some("Unsaved editor draft.".to_string()),
    })
    .expect_err("dirty restore should fail");

    assert!(error.contains("unsaved changes"));
}

/// Checks that manuscript revision source can record accepted ai edits.
#[test]
fn manuscript_revision_source_can_record_accepted_ai_edits() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "AI Revision Project").expect("create");

    edit_manuscript_text(EditManuscriptTextRequest {
        project_path: project.path.clone(),
        story_id: "story-main".to_string(),
        document_id: "chapter-1".to_string(),
        title: Some("Opening".to_string()),
        content: "AI-assisted saved version.".to_string(),
        revision_source: Some("ai_assisted".to_string()),
        revision_summary: Some("Accepted AI edit".to_string()),
    })
    .expect("save ai edit");

    let revisions = list_revisions(ListRevisionsRequest {
        project_path: project.path,
        target_type: "manuscript".to_string(),
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        entry_id: None,
    })
    .expect("list revisions")
    .revisions;

    assert_eq!(revisions[0].source, "ai_assisted");
    assert_eq!(revisions[0].summary, "Accepted AI edit");
}

/// Checks that world entry notes have revision history.
#[test]
fn world_entry_notes_have_revision_history() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "World Revision Project").expect("create");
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
        name: "Yuzuki".to_string(),
        status: "draft".to_string(),
        summary: "".to_string(),
    })
    .expect("entry")
    .entry;

    update_world_entry(UpdateWorldEntryRequest {
        project_path: project.path.clone(),
        entry_id: entry.id.clone(),
        category_id: category.id.clone(),
        name: "Yuzuki".to_string(),
        aliases: vec![],
        status: "draft".to_string(),
        summary: "".to_string(),
        notes: "First notes.".to_string(),
        facts: vec![],
    })
    .expect("first save");
    update_world_entry(UpdateWorldEntryRequest {
        project_path: project.path.clone(),
        entry_id: entry.id.clone(),
        category_id: category.id,
        name: "Yuzuki".to_string(),
        aliases: vec![],
        status: "draft".to_string(),
        summary: "".to_string(),
        notes: "Second notes.".to_string(),
        facts: vec![],
    })
    .expect("second save");

    let mut revisions = list_revisions(ListRevisionsRequest {
        project_path: project.path.clone(),
        target_type: "world_entry".to_string(),
        story_id: None,
        document_id: None,
        entry_id: Some(entry.id.clone()),
    })
    .expect("list")
    .revisions;
    let revision = revisions.remove(0);
    let preview = preview_revision(PreviewRevisionRequest {
        project_path: project.path.clone(),
        revision_id: revision.id.clone(),
    })
    .expect("preview");
    assert_eq!(preview.content, "First notes.");

    restore_revision(RestoreRevisionRequest {
        project_path: project.path.clone(),
        revision_id: revision.id,
        expected_current_content: Some("Second notes.".to_string()),
    })
    .expect("restore");
    let restored =
        read_world_entry(ReadWorldEntryRequest { project_path: project.path, entry_id: entry.id })
            .expect("read");

    assert_eq!(restored.notes.trim_end(), "First notes.");
}
