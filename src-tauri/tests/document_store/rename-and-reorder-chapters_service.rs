// Exercises Rename And Reorder Chapters service behavior below the Tauri command layer.
use std::fs;

use storytelling_ai_canvas_lib::models::document_store_chapter_organization::{
    RenameChapterRequest, ReorderChaptersRequest,
};
use storytelling_ai_canvas_lib::models::document_store_create_chapters::CreateChapterRequest;
use storytelling_ai_canvas_lib::models::manuscript_document::ManuscriptDocument;
use storytelling_ai_canvas_lib::services::document_store::chapter_organization::{
    rename_chapter, reorder_chapters,
};
use storytelling_ai_canvas_lib::services::document_store::create_chapters::create_chapter;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that rename chapter updates metadata without renaming content path.
#[test]
fn rename_chapter_updates_metadata_without_renaming_content_path() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Chapter Project")
        .expect("create project");

    let response = rename_chapter(RenameChapterRequest {
        project_path: project.path.clone(),
        story_id: "story-main".to_string(),
        document_id: "chapter-1".to_string(),
        title: "Opening Image".to_string(),
    })
    .expect("rename chapter");

    let metadata_path = format!("{}/stories/story-main/manuscript/chapter-1.json", project.path);
    let stored: ManuscriptDocument =
        serde_json::from_str(&fs::read_to_string(metadata_path).expect("metadata json"))
            .expect("metadata");

    assert_eq!(response.document.title, "Opening Image");
    assert_eq!(stored.title, "Opening Image");
    assert_eq!(stored.content_path, "stories/story-main/manuscript/chapter-1.md");
}

/// Checks that reorder chapters persists display order for every document.
#[test]
fn reorder_chapters_persists_display_order_for_every_document() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Chapter Project")
        .expect("create project");
    let second = create_chapter(CreateChapterRequest {
        project_path: project.path.clone(),
        story_id: Some("story-main".to_string()),
        title: "Second".to_string(),
        kind: "Chapter".to_string(),
        status: "Draft".to_string(),
    })
    .expect("second");
    let third = create_chapter(CreateChapterRequest {
        project_path: project.path.clone(),
        story_id: Some("story-main".to_string()),
        title: "Third".to_string(),
        kind: "Chapter".to_string(),
        status: "Draft".to_string(),
    })
    .expect("third");

    let response = reorder_chapters(ReorderChaptersRequest {
        project_path: project.path.clone(),
        story_id: "story-main".to_string(),
        ordered_document_ids: vec![
            third.document.id.clone(),
            "chapter-1".to_string(),
            second.document.id.clone(),
        ],
    })
    .expect("reorder chapters");

    assert_eq!(response.documents[0].display_order, 1);
    assert_eq!(response.documents[1].display_order, 2);
    assert_eq!(response.documents[2].display_order, 3);

    let workspace = project_lifecycle::read_workspace(project.path).expect("workspace");
    let story_documents: Vec<_> = workspace
        .documents
        .iter()
        .filter(|document| document.story_id == "story-main")
        .map(|document| document.id.as_str())
        .collect();

    assert_eq!(
        story_documents,
        vec![third.document.id.as_str(), "chapter-1", second.document.id.as_str()]
    );
}

/// Checks that reorder chapters rejects missing documents.
#[test]
fn reorder_chapters_rejects_missing_documents() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Chapter Project")
        .expect("create project");

    let error = reorder_chapters(ReorderChaptersRequest {
        project_path: project.path,
        story_id: "story-main".to_string(),
        ordered_document_ids: vec![],
    })
    .expect_err("missing document order should be rejected");

    assert!(error.contains("must include every document"));
}
