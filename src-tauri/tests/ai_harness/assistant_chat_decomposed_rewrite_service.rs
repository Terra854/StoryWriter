// Exercises Assistant Chat Decomposed Rewrite service behavior below the Tauri command layer.
use std::sync::{Arc, Mutex};

use storytelling_ai_canvas_lib::models::ai_harness_assistant_chat::{
    AssistantChatProgressEvent, AssistantChatRequest, AssistantLoadedDocument,
};
use storytelling_ai_canvas_lib::services::ai_harness::assistant_chat::{
    ask_assistant_chat, ask_assistant_chat_with_progress, AssistantProgressReporter,
};
use storytelling_ai_canvas_lib::services::ai_harness::document_sections::detect_document_sections;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that document sections group initial title with first body section.
#[test]
fn document_sections_group_initial_title_with_first_body_section() {
    let content = "# Chapter Title\n\n## Scene 1\n\nOpening body.\n\n## Scene 2\n\nSecond body.";
    let sections = detect_document_sections(content);

    assert_eq!(sections.len(), 2);
    assert_eq!(sections[0].range_start, 0);
    assert!(sections[0].text.contains("# Chapter Title"));
    assert!(sections[0].text.contains("## Scene 1"));
    assert!(!sections[0].text.contains("## Scene 2"));
    assert!(sections[1].text.contains("## Scene 2"));
}

/// Checks that assistant chat decomposes broad rewrite into section hunks.
#[test]
fn assistant_chat_decomposes_broad_rewrite_into_section_hunks() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Assistant Decomposed").expect("create");
    let content = "# Scene 1\nAiko waved from the wing.\n\n# Scene 2\nSayuri watched the stage.";
    let sections = detect_document_sections(content);
    assert_eq!(sections.len(), 2);

    let response = tauri::async_runtime::block_on(crate::chat_provider::chat(
        true,
        ask_assistant_chat,
        AssistantChatRequest {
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
                semantic_contract_response(),
                analysis_response(&["section-1", "section-2"]),
                plan_response(&["section-1", "section-2"]),
                blueprint_response(),
                section_response(
                    &sections[0].text,
                    "# Scene 1\nYuzuki carried Aiko's bright courage in every step.\n\n",
                ),
                blueprint_response(),
                section_response(
                    &sections[1].text,
                    "# Scene 2\nYuzuki watched the stage with Sayuri's careful focus.",
                ),
            ],
            loaded_document: Some(AssistantLoadedDocument {
                story_id: "story-main".to_string(),
                document_id: "chapter-1".to_string(),
                title: "Chapter 1".to_string(),
                content: content.to_string(),
                word_count: 13,
                scene_count: 2,
            }),
            loaded_context_documents: Vec::new(),
            context_documents: Vec::new(),
        },
    ))
    .expect("assistant response");

    let staged = response.staged_edit.expect("staged edit");
    assert_eq!(staged.title, "Assistant edits staged");
    assert_eq!(staged.hunks.len(), 2);
    assert_eq!(staged.hunks[0].original_text.trim_end(), sections[0].text.trim_end());
    assert!(staged.hunks[0].replacement_text.contains("Aiko's bright courage"));
    assert!(staged.hunks[1].replacement_text.contains("Sayuri's careful focus"));
    let trace = response.decomposed_rewrite.expect("rewrite trace");
    assert_eq!(trace.status, "success");
    assert_eq!(trace.planned_sections.len(), 2);
    assert_eq!(trace.section_traces.len(), 2);
    assert!(trace.phases.iter().any(|phase| phase.phase == "analyze"));
    assert!(trace.phases.iter().any(|phase| phase.phase == "plan"));
    assert!(trace.phases.iter().any(|phase| phase.phase == "assemble"));
    let section_prompt = response.prepared_request.messages[1].content.as_str();
    // The final request may summarize its neighbor, but only section 2 is editable.
    assert!(section_prompt.contains("Read-only neighbors (never rewrite)"));
    assert!(section_prompt.contains("Target section id:\nsection-2"));
    assert!(section_prompt.contains(&format!("Target section exact text:\n{}", sections[1].text)));
    assert!(!section_prompt.contains(content));
    assert!(section_prompt.contains("Section self-check before responding"));
}

/// Checks that assistant chat decomposed progress uses readable section labels.
#[test]
fn assistant_chat_decomposed_progress_uses_readable_section_labels() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Assistant Decomposed Progress")
        .expect("create");
    let content = "# Scene 1\nAiko waved from the wing.\n\n# Scene 2\nSayuri watched the stage.";
    let sections = detect_document_sections(content);
    let request = AssistantChatRequest {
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
            semantic_contract_response(),
            analysis_response(&["section-1", "section-2"]),
            plan_response(&["section-1", "section-2"]),
            blueprint_response(),
            section_response(
                &sections[0].text,
                "# Scene 1\nYuzuki carried Aiko's bright courage in every step.\n\n",
            ),
            blueprint_response(),
            section_response(
                &sections[1].text,
                "# Scene 2\nYuzuki watched the stage with Sayuri's careful focus.",
            ),
        ],
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Chapter 1".to_string(),
            content: content.to_string(),
            word_count: 13,
            scene_count: 2,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    };
    let events = Arc::new(Mutex::new(Vec::<AssistantChatProgressEvent>::new()));
    let event_sink = Arc::clone(&events);
    let reporter =
        AssistantProgressReporter::new(&request, "progress-test".to_string(), move |event| {
            event_sink.lock().expect("events").push(event);
        });

    let response = tauri::async_runtime::block_on(crate::chat_provider::chat(
        true,
        |r| ask_assistant_chat_with_progress(r, reporter),
        request,
    ))
    .expect("assistant response");

    assert!(response.staged_edit.is_some());
    let labels =
        events.lock().expect("events").iter().map(|event| event.label.clone()).collect::<Vec<_>>();
    assert!(labels.iter().any(|label| label.contains("Finding affected sections")));
    assert!(labels.iter().any(|label| label.contains("Planning section rewrites")));
    assert!(labels.iter().any(|label| label.contains("Rewriting section 1/2: Scene 1")));
    assert!(labels.iter().any(|label| label.contains("Rewriting section 2/2: Scene 2")));
}

/// Checks that assistant chat decomposed rewrite uses semantic contract when supplied.
#[test]
fn assistant_chat_decomposed_rewrite_uses_semantic_contract_when_supplied() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Assistant Decomposed Semantic")
        .expect("create");
    let content = "# Scene 1\nAiko waved from the wing.";
    let sections = detect_document_sections(content);

    let response = tauri::async_runtime::block_on(crate::chat_provider::chat(
        true,
        ask_assistant_chat,
        AssistantChatRequest {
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
                semantic_contract_response(),
                analysis_response(&["section-1"]),
                plan_response(&["section-1"]),
                blueprint_response(),
                section_response(
                    &sections[0].text,
                    "# Scene 1\nYuzuki carried the old wing gesture as memory.",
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
        },
    ))
    .expect("assistant response");

    let staged = response.staged_edit.expect("staged edit");
    assert_eq!(staged.hunks.len(), 1);
    let prompt = response.prepared_request.messages[1].content.as_str();
    assert!(prompt.contains("Semantic rewrite contract"));
    assert!(prompt.contains("Invalidated old facts"));
    let trace = response.decomposed_rewrite.expect("rewrite trace");
    assert!(trace
        .phases
        .iter()
        .any(|phase| phase.phase == "semantic_contract" && phase.status == "success"));
}

/// Checks that assistant chat uses plain markdown rewrite when decomposition not requested.
#[test]
fn assistant_chat_uses_plain_markdown_rewrite_when_decomposition_not_requested() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Assistant Markdown Default")
        .expect("create");
    let content = "# Scene 1\nAiko waved from the wing.";
    let replacement = "# Scene 1\nYuzuki carried two remembered lives into the wing.";

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        selection_attachment: None,
        creative: None,
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Need to revamp the story as Yuzuki is now the premise for the whole chapter."
            .to_string(),
        model_profile_id: None,
        sampling_mode: Some("drafting".to_string()),
        conversation_turns: Vec::new(),
        model_response: Some(replacement.to_string()),
        model_responses: Vec::new(),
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

    let staged = response.staged_edit.expect("staged edit");
    assert_eq!(staged.original_text, content);
    assert_eq!(staged.replacement_text, replacement);
    assert!(response.decomposed_rewrite.is_none());
}

/// Checks that assistant chat recovers plain markdown section output.
#[test]
fn assistant_chat_recovers_plain_markdown_section_output() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Assistant Plain Section")
        .expect("create");
    let content = "# Scene 1\nAiko waved from the wing.";
    let sections = detect_document_sections(content);
    let replacement = "# Scene 1\nYuzuki carried Aiko's bright courage in every step.";

    let response = tauri::async_runtime::block_on(crate::chat_provider::chat(
        true,
        ask_assistant_chat,
        AssistantChatRequest {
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
                semantic_contract_response(),
                analysis_response(&["section-1"]),
                plan_response(&["section-1"]),
                blueprint_response(),
                replacement.to_string(),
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
        },
    ))
    .expect("assistant response");

    let staged = response.staged_edit.expect("staged edit");
    assert_eq!(staged.hunks.len(), 1);
    assert_eq!(staged.hunks[0].original_text, sections[0].text);
    assert_eq!(staged.hunks[0].replacement_text, replacement);
    let trace = response.decomposed_rewrite.expect("rewrite trace");
    assert_eq!(trace.status, "success");
    assert!(trace.warnings.iter().any(|warning| warning.contains("Recovered prose-only response")));
}

/// Checks that assistant chat uses generic blueprint before section prose.
#[test]
fn assistant_chat_uses_generic_blueprint_before_section_prose() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Assistant Blueprint").expect("create");
    let content = "# Scene 1\nAiko warned Yuzuki from the wing.";
    let sections = detect_document_sections(content);

    let response = tauri::async_runtime::block_on(crate::chat_provider::chat(
        true,
        ask_assistant_chat,
        AssistantChatRequest {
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
                semantic_contract_response(),
                analysis_response(&["section-1"]),
                plan_response(&["section-1"]),
                blueprint_response(),
                section_response(&sections[0].text, "# Scene 1\nYuzuki paused before the wing."),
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
        },
    ))
    .expect("assistant response");

    let staged = response.staged_edit.expect("staged edit");
    assert_eq!(staged.hunks.len(), 1);
    assert!(staged.hunks[0].replacement_text.contains("Yuzuki paused"));
    let prompt = response.prepared_request.messages[1].content.as_str();
    assert!(prompt.contains("Validated section rewrite blueprint"));
    assert!(prompt.contains("Remove scene functions: old warning exchange"));
    let trace = response.decomposed_rewrite.expect("rewrite trace");
    assert!(trace
        .phases
        .iter()
        .any(|phase| phase.phase == "blueprint" && phase.status == "success"));
}

/// Checks that assistant chat repairs invalid section target before assembly.
#[test]
fn assistant_chat_repairs_invalid_section_target_before_assembly() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Assistant Decomposed Repair")
        .expect("create");
    let content = "# Scene 1\nAiko waved from the wing.";
    let sections = detect_document_sections(content);

    let response = tauri::async_runtime::block_on(crate::chat_provider::chat(
        true,
        ask_assistant_chat,
        AssistantChatRequest {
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
                semantic_contract_response(),
                analysis_response(&["section-1"]),
                plan_response(&["section-1"]),
                blueprint_response(),
                section_response_without_replacement(&sections[0].text),
                section_response(
                    &sections[0].text,
                    "# Scene 1\nYuzuki carried Aiko's wave as memory.",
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
        },
    ))
    .expect("assistant response");

    let staged = response.staged_edit.expect("staged edit");
    assert_eq!(staged.hunks.len(), 1);
    assert_eq!(staged.hunks[0].original_text, sections[0].text);
    let trace = response.decomposed_rewrite.expect("rewrite trace");
    assert_eq!(trace.section_traces[0].attempts, 2);
    assert_eq!(trace.section_traces[0].status, "success");
}

/// Checks that assistant chat fails closed when decomposed sections remain invalid.
#[test]
fn assistant_chat_fails_closed_when_decomposed_sections_remain_invalid() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Assistant Decomposed Failure")
        .expect("create");
    let content = "# Scene 1\nAiko waved from the wing.";

    let response = tauri::async_runtime::block_on(crate::chat_provider::chat(
        true,
        ask_assistant_chat,
        AssistantChatRequest {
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
                semantic_contract_response(),
                analysis_response(&["section-1"]),
                plan_response(&["section-1"]),
                blueprint_response(),
                section_response_without_replacement(content),
                section_response_without_replacement(content),
                section_response_without_replacement(content),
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
        },
    ))
    .expect("assistant response");

    assert!(response.staged_edit.is_none());
    assert_eq!(response.parsed_response.status, "error");
    let trace = response.decomposed_rewrite.expect("rewrite trace");
    assert_eq!(trace.status, "error");
    assert_eq!(trace.section_traces[0].status, "error");
}

/// Checks that assistant chat repairs malformed section json instead of recovering it as prose.
#[test]
fn assistant_chat_repairs_malformed_section_json_instead_of_recovering_it_as_prose() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Assistant Malformed Repair")
        .expect("create");
    let content = "# Scene 1\nAiko waved from the wing.";
    let sections = detect_document_sections(content);
    let malformed_json = r##"```json
{"workflow":"assistant_rewrite_validate","status":"success","stage_manuscript_text":"# Scene 1\nAiko stood beside Yuzuki."}
```"##;

    let response = tauri::async_runtime::block_on(crate::chat_provider::chat(
        true,
        ask_assistant_chat,
        AssistantChatRequest {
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
                semantic_contract_response(),
                analysis_response(&["section-1"]),
                plan_response(&["section-1"]),
                blueprint_response(),
                malformed_json.to_string(),
                section_response(
                    &sections[0].text,
                    "# Scene 1\nYuzuki remembered Aiko's courage without seeing her in the wing.",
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
        },
    ))
    .expect("assistant response");

    let staged = response.staged_edit.expect("staged edit");
    assert_eq!(staged.hunks.len(), 1);
    assert!(!staged.hunks[0].replacement_text.contains("assistant_rewrite_validate"));
    assert!(!staged.hunks[0].replacement_text.contains("stage_manuscript_text"));
    let trace = response.decomposed_rewrite.expect("rewrite trace");
    assert_eq!(trace.section_traces[0].attempts, 2);
    assert_eq!(trace.section_traces[0].status, "success");
}

/// Checks that assistant chat anchors section rewrite to known section when original text
/// drifts.
#[test]
fn assistant_chat_anchors_section_rewrite_to_known_section_when_original_text_drifts() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Assistant Section Anchor")
        .expect("create");
    let content = "# Scene 1\nAiko waved from the wing.";

    let response = tauri::async_runtime::block_on(crate::chat_provider::chat(
        true,
        ask_assistant_chat,
        AssistantChatRequest {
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
                semantic_contract_response(),
                analysis_response(&["section-1"]),
                plan_response(&["section-1"]),
                blueprint_response(),
                section_response(
                    "# Scene 1\nAiko waved from the wing",
                    "# Scene 1\nYuzuki carried Aiko's courage into the wing.",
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
        },
    ))
    .expect("assistant response");

    let staged = response.staged_edit.expect("staged edit");
    assert_eq!(staged.hunks.len(), 1);
    assert_eq!(staged.hunks[0].original_text, content);
    assert!(staged.hunks[0].replacement_text.contains("Yuzuki carried"));
}

/// Builds a mock analysis response payload returned by the model fixture.
fn analysis_response(section_ids: &[&str]) -> String {
    format!(
        r#"{{"workflow":"assistant_rewrite_analysis","status":"success","user_visible_text":"Analysis complete.","proposed_actions":[],"metadata":{{"affected_section_ids":{}}},"warnings":[],"errors":[]}}"#,
        serde_json::to_string(section_ids).expect("section ids")
    )
}

/// Builds a mock semantic contract response payload returned by the model fixture.
fn semantic_contract_response() -> String {
    r#"{"workflow":"assistant_rewrite_semantic_contract","status":"success","user_visible_text":"Semantic rewrite contract prepared.","proposed_actions":[],"metadata":{"requested_change":"Make the new premise true throughout the rewrite.","revision_brief":"Rebuild scene logic around the requested premise.","new_premise_requirements":["The new premise drives the scene"],"invalidated_old_facts":["Old separate scene roles no longer drive action"],"required_transformations":["Reassign compatible scene function to valid revised story logic"],"scene_functions_to_preserve":["wing gesture as scene pressure"],"shallow_failure_modes":["Only renaming a scene actor"],"validation_checks":["No incompatible old role remains as current scene logic"]},"warnings":[],"errors":[]}"#.to_string()
}

/// Builds a mock plan response payload returned by the model fixture.
fn plan_response(section_ids: &[&str]) -> String {
    let sections = section_ids
        .iter()
        .map(|section_id| {
            serde_json::json!({
                "section_id": section_id,
                "reason": "Premise rewrite affects this section."
            })
        })
        .collect::<Vec<_>>();
    format!(
        r#"{{"workflow":"assistant_rewrite_plan","status":"success","user_visible_text":"Plan complete.","proposed_actions":[],"metadata":{{"sections":{}}},"warnings":[],"errors":[]}}"#,
        serde_json::to_string(&sections).expect("sections")
    )
}

/// Builds a mock section response payload returned by the model fixture.
fn section_response(original_text: &str, replacement_text: &str) -> String {
    format!(
        r#"{{"workflow":"assistant_chat","status":"success","user_visible_text":"Section rewrite staged.","proposed_actions":[{{"action_type":"stage_manuscript_text","original_text":{},"replacement_text":{},"review_mode":"replace"}}],"metadata":{{}},"warnings":[],"errors":[]}}"#,
        serde_json::to_string(original_text).expect("original text"),
        serde_json::to_string(replacement_text).expect("replacement text")
    )
}

/// Builds a mock section response without replacement payload returned by the model fixture.
fn section_response_without_replacement(original_text: &str) -> String {
    format!(
        r#"{{"workflow":"assistant_chat","status":"success","user_visible_text":"Section rewrite staged.","proposed_actions":[{{"action_type":"stage_manuscript_text","original_text":{},"review_mode":"replace"}}],"metadata":{{}},"warnings":[],"errors":[]}}"#,
        serde_json::to_string(original_text).expect("original text")
    )
}

/// Builds a mock blueprint response payload returned by the model fixture.
fn blueprint_response() -> String {
    r#"{"workflow":"assistant_rewrite_blueprint","status":"success","user_visible_text":"Blueprint complete.","proposed_actions":[],"metadata":{"scene_functions_to_remove":["old warning exchange"],"scene_functions_to_reassign":["physical pause to a valid scene actor"],"scene_functions_to_summarize":["old warning as consequence only"],"scene_functions_to_rebuild":["scene beat around valid action"],"revision_strategy":"Use scene logic that satisfies the revised premise."},"warnings":[],"errors":[]}"#.to_string()
}
