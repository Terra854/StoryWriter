// Exercises Project Tree Navigation service behavior below the Tauri command layer.
use std::fs;

use storytelling_ai_canvas_lib::models::document_store_create_chapters::CreateChapterRequest;
use storytelling_ai_canvas_lib::models::document_store_project_tree_navigation::ProjectTreeNavigationRequest;
use storytelling_ai_canvas_lib::services::document_store::create_chapters::create_chapter;
use storytelling_ai_canvas_lib::services::document_store::project_tree_navigation::project_tree_navigation;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that project tree navigation groups documents and counts world entries.
#[test]
fn project_tree_navigation_groups_documents_and_counts_world_entries() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Tree Project").expect("create");
    create_chapter(CreateChapterRequest {
        project_path: project.path.clone(),
        story_id: None,
        title: "Chapter 2".to_string(),
        kind: "Chapter".to_string(),
        status: "Draft".to_string(),
    })
    .expect("create chapter");
    fs::write(std::path::Path::new(&project.path).join("world/entries/citadel.json"), "{}\n")
        .expect("world entry");

    let response =
        project_tree_navigation(ProjectTreeNavigationRequest { project_path: project.path })
            .expect("tree");

    assert_eq!(response.document_count, 2);
    assert_eq!(response.world_entry_count, 1);
    assert_eq!(response.stories[0].document_count, 2);
}
