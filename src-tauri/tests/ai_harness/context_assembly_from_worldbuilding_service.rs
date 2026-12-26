// Exercises Context Assembly From Worldbuilding service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::ai_harness_assistant_chat::{
    AssistantContextDocumentRequest, AssistantLoadedDocument,
};
use storytelling_ai_canvas_lib::models::ai_harness_context_assembly::ContextAssemblyRequest;
use storytelling_ai_canvas_lib::models::context_pin_context_entries::SetContextEntryPinRequest;
use storytelling_ai_canvas_lib::models::document_store_create_chapters::CreateChapterRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_categories::CreateWorldCategoryRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_entries::CreateWorldEntryRequest;
use storytelling_ai_canvas_lib::services::ai_harness::context_assembly::assemble_context_from_worldbuilding;
use storytelling_ai_canvas_lib::services::context::pin_context_entries::set_context_entry_pin;
use storytelling_ai_canvas_lib::services::document_store::create_chapters::create_chapter;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::world_store::create_world_categories::create_world_category;
use storytelling_ai_canvas_lib::services::world_store::create_world_entries::create_world_entry;

/// Checks that context assembly includes pinned entries and automatic mentions.
#[test]
fn context_assembly_includes_pinned_entries_and_automatic_mentions() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Context Assembly")
        .expect("create project");
    let category = create_world_category(CreateWorldCategoryRequest {
        project_path: project.path.clone(),
        name: "Character".to_string(),
        plural_name: Some("Characters".to_string()),
        icon_key: "user".to_string(),
        accent_color: "#d8a76f".to_string(),
    })
    .expect("category")
    .category;
    let lyra = create_world_entry(CreateWorldEntryRequest {
        project_path: project.path.clone(),
        category_id: category.id.clone(),
        name: "Lyra".to_string(),
        status: "draft".to_string(),
        summary: "Bell listener.".to_string(),
    })
    .expect("lyra")
    .entry;
    create_world_entry(CreateWorldEntryRequest {
        project_path: project.path.clone(),
        category_id: category.id,
        name: "Citadel".to_string(),
        status: "draft".to_string(),
        summary: "Broken spires.".to_string(),
    })
    .expect("citadel");
    set_context_entry_pin(SetContextEntryPinRequest {
        project_path: project.path.clone(),
        entry_id: lyra.id,
        pinned: true,
    })
    .expect("pin");
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "The Citadel bell rang once.",
    )
    .expect("save document");

    let response = assemble_context_from_worldbuilding(ContextAssemblyRequest {
        project_path: project.path,
        workflow: None,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: Some("What matters about the Citadel?".to_string()),
        loaded_document: None,
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
        context_limit: Some(32_768),
    })
    .expect("assemble context");

    assert_eq!(response.active_document.title, "Chapter 1");
    assert_eq!(
        response
            .context_candidates
            .iter()
            .map(|candidate| (
                candidate.title.as_str(),
                candidate.source.as_str(),
                candidate.inclusion.as_str()
            ))
            .collect::<Vec<_>>(),
        vec![("Lyra", "pinned", "guaranteed"), ("Citadel", "automatic", "selected")]
    );
    assert_eq!(response.context_plan.included.len(), 2);
    assert!(response.context_plan.excluded.is_empty());
}

/// Checks that context assembly uses open loaded versions for pinned and requested documents.
#[test]
fn context_assembly_uses_open_loaded_versions_for_pinned_and_requested_documents() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Context Open Versions")
        .expect("create project");
    let category = create_world_category(CreateWorldCategoryRequest {
        project_path: project.path.clone(),
        name: "Character".to_string(),
        plural_name: Some("Characters".to_string()),
        icon_key: "user".to_string(),
        accent_color: "#d8a76f".to_string(),
    })
    .expect("category")
    .category;
    let pinned_entry = create_world_entry(CreateWorldEntryRequest {
        project_path: project.path.clone(),
        category_id: category.id,
        name: "Lyra".to_string(),
        status: "draft".to_string(),
        summary: "Saved pinned world entry.".to_string(),
    })
    .expect("entry")
    .entry;
    set_context_entry_pin(SetContextEntryPinRequest {
        project_path: project.path.clone(),
        entry_id: pinned_entry.id.clone(),
        pinned: true,
    })
    .expect("pin");
    project_lifecycle::save_document(&project.path, "story-main", "chapter-1", "Active document.")
        .expect("save active");
    let requested = create_chapter(CreateChapterRequest {
        project_path: project.path.clone(),
        story_id: Some("story-main".to_string()),
        title: "Reference".to_string(),
        kind: "chapter".to_string(),
        status: "draft".to_string(),
    })
    .expect("create reference")
    .document;
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        &requested.id,
        "Saved requested document.",
    )
    .expect("save requested");

    let response = assemble_context_from_worldbuilding(ContextAssemblyRequest {
        project_path: project.path,
        workflow: None,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: Some("Use open context.".to_string()),
        loaded_document: None,
        loaded_context_documents: vec![
            AssistantLoadedDocument {
                story_id: "world-entry".to_string(),
                document_id: pinned_entry.id.clone(),
                title: "Lyra".to_string(),
                content: "Unsaved pinned world entry.".to_string(),
                word_count: 4,
                scene_count: 0,
            },
            AssistantLoadedDocument {
                story_id: "story-main".to_string(),
                document_id: requested.id.clone(),
                title: "Reference".to_string(),
                content: "Unsaved requested document.".to_string(),
                word_count: 3,
                scene_count: 0,
            },
        ],
        context_documents: vec![AssistantContextDocumentRequest {
            story_id: "story-main".to_string(),
            document_id: requested.id,
            source: Some("requested".to_string()),
            reason: Some("Model requested this document".to_string()),
            priority: Some(7),
        }],
        context_limit: Some(32_768),
    })
    .expect("assemble context");

    let joined_context = response
        .context_candidates
        .iter()
        .map(|candidate| candidate.content.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(joined_context.contains("Unsaved pinned world entry."));
    assert!(joined_context.contains("Unsaved requested document."));
    assert!(!joined_context.contains("Saved pinned world entry."));
    assert!(!joined_context.contains("Saved requested document."));
}

/// Checks that context assembly keeps included documents complete even when over budget.
#[test]
fn context_assembly_keeps_included_documents_complete_even_when_over_budget() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Context Budget").expect("create project");
    let category = create_world_category(CreateWorldCategoryRequest {
        project_path: project.path.clone(),
        name: "Location".to_string(),
        plural_name: Some("Locations".to_string()),
        icon_key: "map-pin".to_string(),
        accent_color: "#8bb8d8".to_string(),
    })
    .expect("category")
    .category;
    let pinned = create_world_entry(CreateWorldEntryRequest {
        project_path: project.path.clone(),
        category_id: category.id.clone(),
        name: "Home".to_string(),
        status: "draft".to_string(),
        summary: "Pinned context.".to_string(),
    })
    .expect("home")
    .entry;
    create_world_entry(CreateWorldEntryRequest {
        project_path: project.path.clone(),
        category_id: category.id,
        name: "Citadel".to_string(),
        status: "draft".to_string(),
        summary: "Automatic context that should not fit the tiny budget.".repeat(12),
    })
    .expect("citadel");
    set_context_entry_pin(SetContextEntryPinRequest {
        project_path: project.path.clone(),
        entry_id: pinned.id,
        pinned: true,
    })
    .expect("pin");
    project_lifecycle::save_document(&project.path, "story-main", "chapter-1", "Citadel.")
        .expect("save active");

    let response = assemble_context_from_worldbuilding(ContextAssemblyRequest {
        project_path: project.path,
        workflow: None,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: Some("Citadel?".to_string()),
        loaded_document: None,
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
        context_limit: Some(8),
    })
    .expect("assemble context");

    assert!(response.context_plan.included.iter().any(|item| item.title == "Home"));
    assert!(response.context_plan.excluded.iter().any(|item| item.title == "Citadel"));
    assert!(response.context_plan.budget.as_ref().unwrap().shortfall > 0);
    assert!(response.context_plan.truncated.is_empty());
    assert!(response.context_plan.estimated_input_tokens > response.context_plan.limit);
}
