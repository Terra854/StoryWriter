// Locks the Tauri command contract for Rename And Reorder Chapters and protects the payload
// shape consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::document_store_chapter_organization::{
    rename_chapter, reorder_chapters,
};
use storytelling_ai_canvas_lib::models::document_store_chapter_organization::{
    RenameChapterRequest, ReorderChaptersRequest,
};
use storytelling_ai_canvas_lib::models::document_store_create_chapters::CreateChapterRequest;
use storytelling_ai_canvas_lib::services::document_store::create_chapters::create_chapter;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that rename and reorder chapter commands return updated workspace.
#[test]
fn rename_and_reorder_chapter_commands_return_updated_workspace() {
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

    let renamed = rename_chapter(RenameChapterRequest {
        project_path: project.path.clone(),
        story_id: "story-main".to_string(),
        document_id: second.document.id.clone(),
        title: "Renamed Second".to_string(),
    })
    .expect("rename");

    assert_eq!(renamed.document.title, "Renamed Second");

    let reordered = reorder_chapters(ReorderChaptersRequest {
        project_path: project.path,
        story_id: "story-main".to_string(),
        ordered_document_ids: vec![second.document.id.clone(), "chapter-1".to_string()],
    })
    .expect("reorder");

    let story_documents: Vec<_> = reordered
        .workspace
        .documents
        .iter()
        .filter(|document| document.story_id == "story-main")
        .collect();
    assert_eq!(story_documents[0].id, second.document.id);
    assert_eq!(story_documents[1].id, "chapter-1");
}
