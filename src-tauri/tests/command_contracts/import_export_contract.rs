// Locks the Tauri command contract for Import Export and protects the payload shape consumed by
// the TypeScript frontend.
use std::fs;

use storytelling_ai_canvas_lib::cmd::import_export::{
    export_project_content, import_clean_project_content,
};
use storytelling_ai_canvas_lib::models::import_export::{
    ExportProjectContentRequest, ImportCleanProjectContentRequest,
};
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that import export commands return workspace and artifact summaries.
#[test]
fn import_export_commands_return_workspace_and_artifact_summaries() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Command Import Export").expect("create");
    project_lifecycle::save_document_with_title_without_revision(
        &project.path,
        "story-main",
        "chapter-1",
        "The exported chapter has text.",
        Some("Exported Chapter"),
    )
    .expect("save");

    let export_output = tempfile::tempdir().expect("export output");
    let exported = export_project_content(ExportProjectContentRequest {
        project_path: project.path.clone(),
        target_path: export_output.path().to_string_lossy().to_string(),
        include_manuscripts: true,
        include_world_entries: false,
        story_ids: Vec::new(),
        document_ids: Vec::new(),
        world_entry_ids: Vec::new(),
    })
    .expect("export command");
    assert_eq!(exported.exported_files.len(), 1);
    assert_eq!(exported.workspace.project_name, "Command Import Export");

    let import_source = tempfile::tempdir().expect("import source");
    let source_path = import_source.path().join("new-scene.md");
    fs::write(&source_path, "# New Scene\n\nImported command text.").expect("write source");
    let imported = import_clean_project_content(ImportCleanProjectContentRequest {
        project_path: project.path,
        source_paths: vec![source_path.to_string_lossy().to_string()],
        import_as: "manuscript".to_string(),
        target_story_id: Some("story-main".to_string()),
        world_category_id: None,
    })
    .expect("import command");

    assert_eq!(imported.imported_items.len(), 1);
    assert_eq!(imported.workspace.documents.len(), 2);
}
