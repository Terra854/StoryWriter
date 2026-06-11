// Validates Context Assembly From Worldbuilding parser recovery for model responses that arrive in imperfect formats.
use storytelling_ai_canvas_lib::models::ai_harness_context_assembly::ContextAssemblyRequest;

/// Checks that context assembly request accepts missing optional fields.
#[test]
fn context_assembly_request_accepts_missing_optional_fields() {
    let request: ContextAssemblyRequest = serde_json::from_str(
        r#"{
            "project_path": "/tmp/story",
            "story_id": "story-main",
            "document_id": "chapter-1"
        }"#,
    )
    .expect("request");

    assert_eq!(request.project_path, "/tmp/story");
    assert_eq!(request.story_id.as_deref(), Some("story-main"));
    assert_eq!(request.document_id.as_deref(), Some("chapter-1"));
    assert!(request.question.is_none());
    assert!(request.loaded_context_documents.is_empty());
    assert!(request.context_documents.is_empty());
}
