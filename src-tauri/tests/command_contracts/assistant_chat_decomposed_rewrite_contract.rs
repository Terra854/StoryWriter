// Locks the Tauri command contract for Assistant Chat Decomposed Rewrite and protects the
// payload shape consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::ai_harness_assistant_chat::ask_assistant_chat;
use storytelling_ai_canvas_lib::models::ai_harness_assistant_chat::{
    AssistantChatRequest, AssistantLoadedDocument,
};
use storytelling_ai_canvas_lib::services::ai_harness::document_sections::detect_document_sections;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that assistant chat command returns decomposed rewrite trace and staged edit.
#[test]
fn assistant_chat_command_returns_decomposed_rewrite_trace_and_staged_edit() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Assistant Decomposed Contract")
        .expect("create");
    let content = "# Scene 1\nAiko waved from the wing.";
    let section = detect_document_sections(content).remove(0);

    let response = tauri::async_runtime::block_on(crate::chat_provider::chat(true, ask_assistant_chat, AssistantChatRequest {
        selection_attachment: None,
        creative: None,
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Need to revamp the story as Yuzuki is now a fusion between Aiko and Sayuri."
            .to_string(),
        model_profile_id: None,
        sampling_mode: Some("drafting".to_string()),
        conversation_turns: Vec::new(),
        model_response: None,
        model_responses: vec![
            r#"{"workflow":"assistant_rewrite_semantic_contract","status":"success","user_visible_text":"Semantic rewrite contract prepared.","proposed_actions":[],"metadata":{"requested_change":"Make the new premise true throughout the rewrite.","revision_brief":"Rebuild scene logic around the requested premise.","new_premise_requirements":["The new premise drives the scene"],"invalidated_old_facts":["Old separate scene roles no longer drive action"],"required_transformations":["Reassign compatible scene function to valid revised story logic"],"scene_functions_to_preserve":["wing gesture as scene pressure"],"shallow_failure_modes":["Only renaming a scene actor"],"validation_checks":["No incompatible old role remains as current scene logic"]},"warnings":[],"errors":[]}"#.to_string(),
            r#"{"workflow":"assistant_rewrite_analysis","status":"success","user_visible_text":"Analysis complete.","proposed_actions":[],"metadata":{"affected_section_ids":["section-1"]},"warnings":[],"errors":[]}"#.to_string(),
            r#"{"workflow":"assistant_rewrite_plan","status":"success","user_visible_text":"Plan complete.","proposed_actions":[],"metadata":{"sections":[{"section_id":"section-1","reason":"Premise rewrite affects this section."}]},"warnings":[],"errors":[]}"#.to_string(),
            r#"{"workflow":"assistant_rewrite_blueprint","status":"success","user_visible_text":"Blueprint complete.","proposed_actions":[],"metadata":{"scene_functions_to_remove":["old warning exchange"],"scene_functions_to_reassign":["physical pause to a valid scene actor"],"scene_functions_to_summarize":["old warning as consequence only"],"scene_functions_to_rebuild":["scene beat around valid action"],"revision_strategy":"Use scene logic that satisfies the revised premise."},"warnings":[],"errors":[]}"#.to_string(),
            format!(
                r#"{{"workflow":"assistant_chat","status":"success","user_visible_text":"Section rewrite staged.","proposed_actions":[{{"action_type":"stage_manuscript_text","original_text":{},"replacement_text":{},"review_mode":"replace"}}],"metadata":{{}},"warnings":[],"errors":[]}}"#,
                serde_json::to_string(&section.text).expect("section text"),
                serde_json::to_string("# Scene 1\nYuzuki carried Aiko's old wave as memory.")
                    .expect("replacement text")
            ),
        ],
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Chapter 1".to_string(),
            content: content.to_string(),
            word_count: 7,
            scene_count: 1,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    assert_eq!(response.prepared_request.workflow, "assistant_decomposed_rewrite");
    assert!(response.staged_edit.is_some());
    let trace = response.decomposed_rewrite.expect("rewrite trace");
    assert_eq!(trace.status, "success");
    assert_eq!(trace.planned_sections[0].section_id, "section-1");
    assert!(trace.phases.iter().any(|phase| phase.phase == "rewrite_sections"));
}
