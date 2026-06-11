// Exercises Assistant Chat Staged Edits service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::ai_harness_assistant_chat::{
    AssistantChatRequest, AssistantLoadedDocument,
};
use storytelling_ai_canvas_lib::services::ai_harness::assistant_chat::ask_assistant_chat;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that assistant chat stages edit without applying it.
#[test]
fn assistant_chat_stages_edit_without_applying_it() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Assistant Staged Edit").expect("create");
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "Saved text should remain unchanged.",
    )
    .expect("save document");
    let content = "The bell rang quickly.";
    let original = "rang quickly";
    let start = content.find(original).expect("original text");
    let end = start + original.len();

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        project_path: project.path.clone(),
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Rewrite the bell action.".to_string(),
        model_profile_id: None,
        sampling_mode: None,
        conversation_turns: Vec::new(),
        model_response: Some(format!(
            r#"{{"workflow":"assistant_chat","status":"success","user_visible_text":"I staged a slower bell action.","proposed_actions":[{{"action_type":"stage_manuscript_text","target_range":{{"start":{start},"end":{end}}},"original_text":"{original}","replacement_text":"tolled once, slowly","review_mode":"replace"}}],"metadata":{{}},"warnings":[],"errors":[]}}"#
        )),
        model_responses: Vec::new(),
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Chapter 1".to_string(),
            content: content.to_string(),
            word_count: 4,
            scene_count: 0,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let staged = response
        .staged_edit
        .unwrap_or_else(|| panic!("staged edit: {:?}", response.parsed_response));
    assert_eq!(staged.title, "Assistant edit staged");
    assert_eq!(staged.range_start, start);
    assert_eq!(staged.range_end, end);
    assert_eq!(staged.original_text, original);
    assert_eq!(staged.replacement_text, "tolled once, slowly");

    let saved = project_lifecycle::read_document(
        std::path::Path::new(&project.path),
        "story-main",
        "chapter-1",
    )
    .expect("read saved document");
    assert_eq!(saved.content, "Saved text should remain unchanged.");
}

/// Checks that assistant chat drafting mode stages multiple non overlapping edits.
#[test]
fn assistant_chat_drafting_mode_stages_multiple_non_overlapping_edits() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Assistant Multi Edit").expect("create");
    let content = "The bell rang quickly.\nLyra ran through the gate.";

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Revise both beats.".to_string(),
        model_profile_id: None,
        sampling_mode: Some("drafting".to_string()),
        conversation_turns: Vec::new(),
        model_response: Some(r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"I staged both revisions.","proposed_actions":[{"action_type":"stage_manuscript_text","original_text":"The bell rang quickly.","replacement_text":"The bell tolled once, slow and low.","review_mode":"replace"},{"action_type":"stage_manuscript_text","original_text":"Lyra ran through the gate.","replacement_text":"Lyra crossed the gate without hurry.","review_mode":"replace"}],"metadata":{},"warnings":[],"errors":[]}"#.to_string()),
        model_responses: Vec::new(),
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Chapter 1".to_string(),
            content: content.to_string(),
            word_count: 9,
            scene_count: 0,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let staged = response
        .staged_edit
        .unwrap_or_else(|| panic!("staged edit: {:?}", response.parsed_response));
    assert_eq!(staged.title, "Assistant edits staged");
    assert_eq!(staged.hunks.len(), 2);
    assert_eq!(staged.hunks[0].range_start, 0);
    assert_eq!(staged.hunks[0].original_text, "The bell rang quickly.");
    assert_eq!(staged.hunks[1].original_text, "Lyra ran through the gate.");
    assert_eq!(
        staged.replacement_text,
        "The bell tolled once, slow and low.\n\nLyra crossed the gate without hurry."
    );
    assert!(response.parsed_response.errors.is_empty());
    assert!(!response
        .parsed_response
        .warnings
        .iter()
        .any(|warning| warning.contains("only the first safe edit")));
    let prompt = response.prepared_request.messages.last().expect("prompt").content.as_str();
    assert!(prompt.contains("Assistant mode:\ndrafting"));
    assert!(prompt.contains("Drafting mode is scoped to the full active document"));
    assert!(prompt.contains("multiple exact non-overlapping stage_manuscript_text actions"));
}

/// Checks that assistant chat reprompts prose only revamp into full document edit.
#[test]
fn assistant_chat_reprompts_prose_only_revamp_into_full_document_edit() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Assistant Revamp Edit").expect("create");
    let content = "Crimson Matinee opened with Yuzuki dancing alone.\nAiko and Sayuri watched from separate balconies.";
    let replacement = "Crimson Matinee opened with Yuzuki carrying two remembered hearts.\nShe moved with Aiko's bright defiance and Sayuri's careful tenderness, a fusion of the girls the theatre had once tried to split apart.";

    let prose_only_response = r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"This should become a fusion-focused rewrite.","proposed_actions":[],"metadata":{},"warnings":[],"errors":[]}"#.to_string();
    let corrected_response = format!(
        r#"{{"workflow":"assistant_chat","status":"success","user_visible_text":"I staged a full-document revamp around Yuzuki as Aiko and Sayuri's fusion.","proposed_actions":[{{"action_type":"stage_manuscript_text","original_text":{},"replacement_text":{},"review_mode":"replace"}}],"metadata":{{}},"warnings":[],"errors":[]}}"#,
        serde_json::to_string(content).expect("content json"),
        serde_json::to_string(replacement).expect("replacement json"),
    );

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Need to revamp the story as Yuzuki is now a fusion between the little lesbian couple Aiko and Sayuri, that means the couple should not exist as individual girls"
            .to_string(),
        model_profile_id: None,
        sampling_mode: Some("drafting".to_string()),
        conversation_turns: Vec::new(),
        model_response: None,
        model_responses: vec![prose_only_response, corrected_response],
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Crimson Matinee at Bell-Moon Theatre".to_string(),
            content: content.to_string(),
            word_count: 13,
            scene_count: 1,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let staged = response
        .staged_edit
        .unwrap_or_else(|| panic!("staged edit: {:?}", response.parsed_response));
    assert_eq!(staged.title, "Assistant edit staged");
    assert_eq!(staged.original_text.trim_end(), content.trim_end());
    assert_eq!(staged.replacement_text, replacement);
    assert_eq!(staged.range_start, 0);
    assert_eq!(staged.range_end, content.chars().count());
    assert!(response
        .parsed_response
        .warnings
        .iter()
        .any(|warning| warning.contains("prose-only edit response")));
    let prompt = response.prepared_request.messages.last().expect("prompt").content.as_str();
    assert!(prompt.contains("Correction required"));
    assert!(prompt.contains("complete revised active document as plain Markdown"));
    assert!(prompt.contains("no JSON envelope"));
    assert!(prompt.contains("Active document edit scope"));
    assert!(prompt.contains("Major rewrite coverage requirement"));
    assert!(prompt.contains("Do not return only representative examples"));
}

/// Checks that assistant chat accepts plain markdown document polish as full document diff.
#[test]
fn assistant_chat_accepts_plain_markdown_document_polish_as_full_document_diff() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Assistant Markdown Polish")
        .expect("create");
    let content = "# Chapter\n\nThe bell rang fast.\n\nThe child ran fast.";
    let replacement =
        "# Chapter\n\nThe bell rang with quick, bright urgency.\n\nThe child hurried after it.";

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Polish the text".to_string(),
        model_profile_id: None,
        sampling_mode: Some("drafting".to_string()),
        conversation_turns: Vec::new(),
        model_response: Some(replacement.to_string()),
        model_responses: Vec::new(),
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Chapter".to_string(),
            content: content.to_string(),
            word_count: 9,
            scene_count: 1,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let staged = response
        .staged_edit
        .unwrap_or_else(|| panic!("staged edit: {:?}", response.parsed_response));
    assert_eq!(staged.title, "Assistant edit staged");
    assert_eq!(staged.original_text, content);
    assert_eq!(staged.replacement_text, replacement);
    assert_eq!(staged.range_start, 0);
    assert_eq!(staged.range_end, content.chars().count());
    assert_eq!(
        response.assistant_message.text,
        "I staged a full-document edit. Review it in the editor."
    );
    let prompt = response.prepared_request.messages.last().expect("prompt").content.as_str();
    assert!(prompt.contains("Active document edit scope"));
    assert!(prompt.contains("Conservative polish requirements"));
    assert!(prompt.contains("Do not perform thesaurus substitution"));
    assert!(!prompt.contains("Major rewrite coverage requirement"));
}

/// Checks that assistant chat sanitizes polish that adds markdown emphasis.
#[test]
fn assistant_chat_sanitizes_polish_that_adds_markdown_emphasis() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Assistant Polish Cleanup")
        .expect("create");
    let content = "# Chapter\n\nI knew the singular I would remain.\n";
    let invalid_replacement = "# Chapter\n\nI knew the singular *I* would remain more clearly.\n";
    let sanitized_replacement = "# Chapter\n\nI knew the singular I would remain more clearly.\n";

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Polish the text".to_string(),
        model_profile_id: None,
        sampling_mode: Some("drafting".to_string()),
        conversation_turns: Vec::new(),
        model_response: None,
        model_responses: vec![invalid_replacement.to_string()],
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Chapter".to_string(),
            content: content.to_string(),
            word_count: 7,
            scene_count: 1,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let staged = response
        .staged_edit
        .unwrap_or_else(|| panic!("staged edit: {:?}", response.parsed_response));
    assert_eq!(staged.original_text.trim_end(), content.trim_end());
    assert_eq!(staged.replacement_text.trim_end(), sanitized_replacement.trim_end());
    assert!(!staged.replacement_text.contains("*I*"));
    assert!(!response
        .parsed_response
        .warnings
        .iter()
        .any(|warning| warning.contains("document Markdown edit repair")));
}

/// Checks that assistant chat repairs sparse long document polish.
#[test]
fn assistant_chat_repairs_sparse_long_document_polish() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Assistant Sparse Polish")
        .expect("create");
    let mut lines = (0..500)
        .map(|index| format!("This line {index} could be clearer in context."))
        .collect::<Vec<_>>();
    let content = format!("{}\n", lines.join("\n"));

    let mut sparse_lines = lines.clone();
    sparse_lines[0] = "This line 0 is clearer in context.".to_string();
    let sparse_replacement = format!("{}\n", sparse_lines.join("\n"));

    lines[0] = "This opening line is clearer in context.".to_string();
    lines[200] = "This middle line is clearer in context.".to_string();
    lines[400] = "This closing line is clearer in context.".to_string();
    let complete_replacement = format!("{}\n", lines.join("\n"));

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Polish the text".to_string(),
        model_profile_id: None,
        sampling_mode: Some("drafting".to_string()),
        conversation_turns: Vec::new(),
        model_response: None,
        model_responses: vec![sparse_replacement, complete_replacement.clone()],
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Chapter".to_string(),
            content: content.to_string(),
            word_count: 4_000,
            scene_count: 1,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let staged = response
        .staged_edit
        .unwrap_or_else(|| panic!("staged edit: {:?}", response.parsed_response));
    assert_eq!(staged.original_text.trim_end(), content.trim_end());
    assert_eq!(staged.replacement_text.trim_end(), complete_replacement.trim_end());
    assert!(response
        .parsed_response
        .warnings
        .iter()
        .any(|warning| warning.contains("document Markdown edit repair")));
}

/// Checks that assistant chat repairs truncated long document polish.
#[test]
fn assistant_chat_repairs_truncated_long_document_polish() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Assistant Truncated Polish")
        .expect("create");
    let lines = (0..500)
        .map(|index| format!("This line {index} carries a later story detail."))
        .collect::<Vec<_>>();
    let content = format!("{}\n", lines.join("\n"));

    let truncated_replacement = format!("{}\n", lines[..300].join("\n"));
    let mut complete_lines = lines.clone();
    complete_lines[0] = "This opening line carries a later story detail.".to_string();
    complete_lines[250] = "This middle line carries a later story detail.".to_string();
    complete_lines[499] = "This closing line carries a later story detail.".to_string();
    let complete_replacement = format!("{}\n", complete_lines.join("\n"));

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Polish the text".to_string(),
        model_profile_id: None,
        sampling_mode: Some("drafting".to_string()),
        conversation_turns: Vec::new(),
        model_response: None,
        model_responses: vec![truncated_replacement, complete_replacement.clone()],
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Chapter".to_string(),
            content: content.to_string(),
            word_count: 4_000,
            scene_count: 1,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let staged = response
        .staged_edit
        .unwrap_or_else(|| panic!("staged edit: {:?}", response.parsed_response));
    assert_eq!(staged.original_text.trim_end(), content.trim_end());
    assert_eq!(staged.replacement_text.trim_end(), complete_replacement.trim_end());
    assert!(response
        .parsed_response
        .warnings
        .iter()
        .any(|warning| warning.contains("document Markdown edit repair")));
}

/// Checks that assistant chat accepts plain markdown broad rewrite as full document diff.
#[test]
fn assistant_chat_accepts_plain_markdown_broad_rewrite_as_full_document_diff() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Assistant Markdown Revamp")
        .expect("create");
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "Saved disk text should not be used as the edit source.",
    )
    .expect("save document");
    let content = "# Crimson Matinee\n\nAiko waited in the wing.\nSayuri watched from the balcony.";
    let replacement = "# Crimson Matinee\n\nYuzuki waited in the wing with two remembered hearts.\nThe balcony stayed empty because Aiko and Sayuri were no longer separate girls.";

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question:
            "Need to revamp the story as Yuzuki is now the new premise for the whole chapter."
                .to_string(),
        model_profile_id: None,
        sampling_mode: Some("drafting".to_string()),
        conversation_turns: Vec::new(),
        model_response: Some(replacement.to_string()),
        model_responses: Vec::new(),
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Crimson Matinee".to_string(),
            content: content.to_string(),
            word_count: 11,
            scene_count: 1,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let staged = response
        .staged_edit
        .unwrap_or_else(|| panic!("staged edit: {:?}", response.parsed_response));
    assert_eq!(staged.title, "Assistant edit staged");
    assert_eq!(staged.original_text, content);
    assert_eq!(staged.replacement_text, replacement);
    assert_eq!(staged.range_start, 0);
    assert_eq!(staged.range_end, content.chars().count());
    assert_eq!(
        response.assistant_message.text,
        "I staged a full-document edit. Review it in the editor."
    );
    assert!(response.parsed_response.errors.is_empty());
    assert!(!response
        .parsed_response
        .warnings
        .iter()
        .any(|warning| warning.contains("strict assistant response schema")));
}

/// Checks that assistant chat uses local validation on default semantic broad rewrite path.
#[test]
fn assistant_chat_uses_local_validation_on_default_semantic_broad_rewrite_path() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Assistant Fast Revamp").expect("create");
    let content = "# Crimson Matinee\n\nAiko and Sayuri waited in the wing.";
    let replacement =
        "# Crimson Matinee\n\nYuzuki carried Aiko and Sayuri as remembered courage in the wing.";

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Need to revamp the story so Yuzuki is the new premise created from Aiko and Sayuri."
            .to_string(),
        model_profile_id: None,
        sampling_mode: Some("drafting".to_string()),
        conversation_turns: Vec::new(),
        model_response: None,
        model_responses: vec![
            r#"{"workflow":"assistant_rewrite_semantic_contract","status":"success","user_visible_text":"Semantic rewrite contract prepared.","proposed_actions":[],"metadata":{"requested_change":"Make Yuzuki the requested new premise created from source elements.","revision_brief":"Rewrite the manuscript around the new premise.","new_premise_requirements":["Yuzuki embodies the source elements"],"invalidated_old_facts":["Aiko and Sayuri no longer act independently"],"required_transformations":["Carry source traces into Yuzuki"],"scene_functions_to_preserve":["wing pressure"],"source_elements_requiring_trace":["Aiko","Sayuri"],"forbidden_reinterpretations":[],"shallow_failure_modes":[],"validation_checks":["Required source traces remain visible"]},"warnings":[],"errors":[]}"#.to_string(),
            replacement.to_string(),
        ],
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Crimson Matinee".to_string(),
            content: content.to_string(),
            word_count: 9,
            scene_count: 1,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let staged = response.staged_edit.expect("staged edit");
    assert_eq!(staged.replacement_text, replacement);
    assert!(response.parsed_response.metadata.get("semantic_contract").is_some());
    assert!(response.parsed_response.metadata.get("semantic_audit").is_none());
    assert!(response.parsed_response.metadata.get("prose_quality_audit").is_none());
}

/// Checks that assistant chat repairs broad rewrite that contradicts requested relationship.
#[test]
fn assistant_chat_repairs_broad_rewrite_that_contradicts_requested_relationship() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Assistant Relation Revamp")
        .expect("create");
    let content =
        "# Archive Night\n\nRowan and Ilya sealed the vault together before Meridian woke.";
    let invalid_replacement = "# Archive Night\n\nMeridian woke with Rowan and Ilya inside its memory, although Rowan and Ilya had never known each other.";
    let repaired_replacement = "# Archive Night\n\nMeridian woke with Rowan and Ilya's old married partnership braided through its memory, carrying the trust and vows that once let them seal the vault together.";

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question:
            "Need to revamp the story so Meridian is now formed from the married partners Rowan and Ilya, and the partners no longer exist as separate people."
                .to_string(),
        model_profile_id: None,
        sampling_mode: Some("drafting".to_string()),
        conversation_turns: Vec::new(),
        model_response: None,
        model_responses: vec![
            r#"{"workflow":"assistant_rewrite_semantic_contract","status":"success","user_visible_text":"Semantic rewrite contract prepared.","proposed_actions":[],"metadata":{"requested_change":"Make Meridian the revised premise formed from the source elements.","revision_brief":"Rewrite the manuscript around the transformed relationship.","new_premise_requirements":["Meridian carries the source elements"],"invalidated_old_facts":["Rowan and Ilya no longer act independently"],"required_transformations":["Internalize the source elements"],"scene_functions_to_preserve":["vault pressure"],"source_elements_requiring_trace":["Meridian"],"forbidden_reinterpretations":[],"shallow_failure_modes":[],"validation_checks":["Required source traces remain visible"]},"warnings":[],"errors":[]}"#.to_string(),
            invalid_replacement.to_string(),
            repaired_replacement.to_string(),
        ],
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Archive Night".to_string(),
            content: content.to_string(),
            word_count: 12,
            scene_count: 1,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let staged = response
        .staged_edit
        .unwrap_or_else(|| panic!("staged edit: {:?}", response.parsed_response));
    assert_eq!(staged.replacement_text, repaired_replacement);
    assert!(staged.replacement_text.contains("partnership"));
    assert!(response
        .parsed_response
        .warnings
        .iter()
        .any(|warning| warning.contains("relationship validation")));
    let prompt = response.prepared_request.messages.last().expect("prompt").content.as_str();
    assert!(prompt.contains("Relationship obligation validation failed"));
    assert!(prompt.contains("Rowan"));
    assert!(prompt.contains("Ilya"));
    assert!(prompt.contains("married"));
}

/// Checks that assistant chat repairs broad rewrite with shallow relationship trace.
#[test]
fn assistant_chat_repairs_broad_rewrite_with_shallow_relationship_trace() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Assistant Relation Trace")
        .expect("create");
    let content = "# Lantern House\n\nMira and Sol kept the lantern house through every storm.";
    let shallow_replacement =
        "# Lantern House\n\nAurora carried Mira and Sol as two remembered keepers of the lantern house.";
    let repaired_replacement = "# Lantern House\n\nAurora carried Mira and Sol's old love inside every ritual of the lantern house, remembering the way the couple had steadied each other through storms before becoming one keeper.";

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question:
            "Need to revamp the story so Aurora is now formed from the couple Mira and Sol, and the couple no longer exists as separate people."
                .to_string(),
        model_profile_id: None,
        sampling_mode: Some("drafting".to_string()),
        conversation_turns: Vec::new(),
        model_response: None,
        model_responses: vec![
            r#"{"workflow":"assistant_rewrite_semantic_contract","status":"success","user_visible_text":"Semantic rewrite contract prepared.","proposed_actions":[],"metadata":{"requested_change":"Make Aurora the revised premise formed from the source elements.","revision_brief":"Rewrite the manuscript around transformed source elements.","new_premise_requirements":["Aurora carries the source elements"],"invalidated_old_facts":["Mira and Sol no longer act independently"],"required_transformations":["Internalize the source elements"],"scene_functions_to_preserve":["lantern house duty"],"source_elements_requiring_trace":["Mira","Sol"],"relationship_obligations":["Mira + Sol: couple"],"forbidden_reinterpretations":[],"shallow_failure_modes":["Naming the source elements without preserving their relationship"],"validation_checks":["The couple relationship remains visible"]},"warnings":[],"errors":[]}"#.to_string(),
            shallow_replacement.to_string(),
            repaired_replacement.to_string(),
        ],
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Lantern House".to_string(),
            content: content.to_string(),
            word_count: 11,
            scene_count: 1,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let staged = response
        .staged_edit
        .unwrap_or_else(|| panic!("staged edit: {:?}", response.parsed_response));
    assert_eq!(staged.replacement_text, repaired_replacement);
    assert!(response
        .parsed_response
        .warnings
        .iter()
        .any(|warning| warning.contains("relationship trace validation")));
    let prompt = response.prepared_request.messages.last().expect("prompt").content.as_str();
    assert!(prompt.contains("Relationship trace validation failed"));
    assert!(prompt.contains("couple"));
}

/// Checks that assistant chat enforces source traces for non person source elements.
#[test]
fn assistant_chat_enforces_source_traces_for_non_person_source_elements() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Assistant Object Revamp")
        .expect("create");
    let content = "# Crossing\n\nThe Observatory lowered its signal over North Bridge before dawn.";
    let invalid_replacement = "# Crossing\n\nThe Signal Choir lowered its signal before dawn.";
    let repaired_replacement = "# Crossing\n\nThe Signal Choir carried The Observatory's old signal and North Bridge's dawn crossing in one voice.";

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question:
            "Need to revamp the story so the Signal Choir is made from The Observatory and North Bridge, and the old structures no longer exist independently."
                .to_string(),
        model_profile_id: None,
        sampling_mode: Some("drafting".to_string()),
        conversation_turns: Vec::new(),
        model_response: None,
        model_responses: vec![
            r#"{"workflow":"assistant_rewrite_semantic_contract","status":"success","user_visible_text":"Semantic rewrite contract prepared.","proposed_actions":[],"metadata":{"requested_change":"Make the Signal Choir the revised premise formed from source elements.","revision_brief":"Rewrite the manuscript around transformed source elements.","new_premise_requirements":["The new premise carries the source elements"],"invalidated_old_facts":["The old structures no longer act independently"],"required_transformations":["Internalize structural traces"],"scene_functions_to_preserve":["dawn signal pressure"],"source_elements_requiring_trace":[],"forbidden_reinterpretations":[],"shallow_failure_modes":[],"validation_checks":["Required source traces remain visible"]},"warnings":[],"errors":[]}"#.to_string(),
            invalid_replacement.to_string(),
            repaired_replacement.to_string(),
        ],
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Crossing".to_string(),
            content: content.to_string(),
            word_count: 10,
            scene_count: 1,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let staged = response
        .staged_edit
        .unwrap_or_else(|| panic!("staged edit: {:?}", response.parsed_response));
    assert_eq!(staged.replacement_text, repaired_replacement);
    assert!(staged.replacement_text.contains("The Observatory"));
    assert!(staged.replacement_text.contains("North Bridge"));
    assert!(response
        .parsed_response
        .warnings
        .iter()
        .any(|warning| warning.contains("source trace validation")));
}

/// Checks that assistant chat rejects scaffolded broad markdown before staging.
#[test]
fn assistant_chat_rejects_scaffolded_broad_markdown_before_staging() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Assistant Scaffolded Revamp")
        .expect("create");
    let content = "# Crimson Matinee\n\nAiko waited in the wing.\nSayuri watched from the balcony.";
    let scaffolded_replacement = r#"# Crimson Matinee

Yuzuki waited in the wing.

[END OF DRAFT]

The revised manuscript is ready for you to review.
[END OF RESPONSE]
---
[DRAFT]
# Crimson Matinee

Yuzuki waited in the wing again.

[PROPOSED ACTIONS]
{"action_type":"replace_manuscript_text"}

[END]

                    [Back to story list]"#;
    let clean_replacement =
        "# Crimson Matinee\n\nYuzuki waited in the wing with two remembered hearts.";

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Need to revamp the story as Yuzuki is now the new premise for the whole chapter."
            .to_string(),
        model_profile_id: None,
        sampling_mode: Some("drafting".to_string()),
        conversation_turns: Vec::new(),
        model_response: None,
        model_responses: vec![
            r#"{"workflow":"assistant_rewrite_semantic_contract","status":"success","user_visible_text":"Semantic rewrite contract prepared.","proposed_actions":[],"metadata":{"requested_change":"Make the requested new premise true throughout the chapter.","revision_brief":"Rewrite the active manuscript around the new premise.","new_premise_requirements":["Yuzuki is the active premise carrier"],"invalidated_old_facts":["Old separate active-document roles no longer drive scene logic"],"required_transformations":["Rebuild scene causality around the new premise"],"scene_functions_to_preserve":["wing/balcony spatial tension"],"shallow_failure_modes":["Returning response wrappers instead of a manuscript"],"validation_checks":["The revised text must be one clean manuscript"]},"warnings":[],"errors":[]}"#.to_string(),
            scaffolded_replacement.to_string(),
            clean_replacement.to_string(),
        ],
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Crimson Matinee".to_string(),
            content: content.to_string(),
            word_count: 11,
            scene_count: 1,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let staged = response.staged_edit.expect("staged edit");
    assert_eq!(staged.original_text, content);
    assert_eq!(staged.replacement_text, clean_replacement);
    assert!(!staged.replacement_text.contains("[DRAFT]"));
    assert!(!staged.replacement_text.contains("[PROPOSED ACTIONS]"));
    assert!(!staged.replacement_text.contains("[Back to story list]"));
    assert!(response
        .parsed_response
        .warnings
        .iter()
        .any(|warning| warning.contains("invalid output")));
    let prompt = response.prepared_request.messages.last().expect("prompt").content.as_str();
    assert!(prompt.contains("non-manuscript response scaffolding"));
    assert!(prompt.contains("no [DRAFT]/[END] markers"));
    assert!(prompt.contains("no proposed actions"));
}

/// Checks that assistant chat repairs broad rewrite that drops required source traces.
#[test]
fn assistant_chat_repairs_broad_rewrite_that_drops_required_source_traces() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Assistant Source Trace Revamp")
        .expect("create");
    let content = "# Chapter\n\nAiko and Sayuri waited in the wing.\nYuzuki danced alone.";
    let shallow_replacement = "# Chapter\n\nYuzuki danced alone with two unnamed halves.";
    let repaired_replacement =
        "# Chapter\n\nYuzuki danced with Aiko's bright courage and Sayuri's careful focus carried inside her, while neither girl remained as a separate actor in the wing.";

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Need to revamp the story so Yuzuki is the new premise created from Aiko and Sayuri, and they are no longer independent people."
            .to_string(),
        model_profile_id: None,
        sampling_mode: Some("drafting".to_string()),
        conversation_turns: Vec::new(),
        model_response: None,
        model_responses: vec![
            r#"{"workflow":"assistant_rewrite_semantic_contract","status":"success","user_visible_text":"Semantic rewrite contract prepared.","proposed_actions":[],"metadata":{"requested_change":"Make Yuzuki the requested new premise created from the source elements.","revision_brief":"Rewrite the manuscript around the source-element transformation.","new_premise_requirements":["Yuzuki embodies the source elements"],"invalidated_old_facts":["Aiko and Sayuri no longer act independently"],"required_transformations":["Carry source traces into Yuzuki without separate actors"],"scene_functions_to_preserve":["wing pressure"],"source_elements_requiring_trace":["Yuzuki"],"forbidden_reinterpretations":["Replacing Aiko and Sayuri with unnamed generic halves"],"shallow_failure_modes":["Dropping the source elements completely"],"validation_checks":["Aiko and Sayuri remain traceable without acting independently"]},"warnings":[],"errors":[]}"#.to_string(),
            shallow_replacement.to_string(),
            repaired_replacement.to_string(),
        ],
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Chapter".to_string(),
            content: content.to_string(),
            word_count: 11,
            scene_count: 1,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let staged = response.staged_edit.expect("staged edit");
    assert_eq!(staged.replacement_text, repaired_replacement);
    assert!(staged.replacement_text.contains("Aiko"));
    assert!(staged.replacement_text.contains("Sayuri"));
    assert!(response
        .parsed_response
        .warnings
        .iter()
        .any(|warning| warning.contains("source trace validation")));
    let prompt = response.prepared_request.messages.last().expect("prompt").content.as_str();
    assert!(prompt.contains("Source trace validation failed"));
    assert!(prompt.contains("Aiko"));
    assert!(prompt.contains("Sayuri"));
}

/// Checks that assistant chat repairs broad rewrite that compresses story functions.
#[test]
fn assistant_chat_repairs_broad_rewrite_that_compresses_story_functions() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Assistant Function Ledger Revamp")
            .expect("create");
    let content = r#"# River Gate

The warning bell rang before dawn, while the ferry lamps still trembled on the black water. Rowan stood at the toll arch with the old ledger under one arm and watched Ilya test the gate chains by touch. The city had slept through three false alarms that winter. This one made the river answer back.

"Tell me that is another broken pulley," Rowan said.

"It is not another broken pulley," Ilya said. "You told me not to lie before breakfast."

The joke should have helped. It did not. Beyond the bridge, a second bell answered from the south tower, then a third from the drowned chapel. Every signal named the same impossible thing: the river gate was opening from below.

Mara, the apprentice, arrived with her coat half-buttoned and ink on her cheek. "The council wants the gate sealed and the boats released."

"They cannot have both," Rowan said.

Ilya looked toward the water. "They know."

For a moment neither of them moved. The gate had been built by Rowan's family, repaired by Ilya's, and cursed by everyone who had ever paid a toll there. If it failed, the lower city would flood. If it held, the ferry crews trapped outside the wall would drown.

Rowan opened the ledger. Ilya set both hands on the chain wheel.

"Same as the lockhouse fire?" Rowan asked.

"Same as the lockhouse fire," Ilya said, and smiled without looking away from the river. "You read. I pull. We argue afterward."

They worked while the bells multiplied. Rowan called measurements, counterweights, names of boats, names of streets. Ilya turned the wheel until the chain cut through her gloves. Mara ran messages between them and the shouting council clerk. Once, when the wheel slipped, Rowan caught Ilya by the belt and both of them laughed in the sharp, breathless way people laugh when fear has no time to finish.

At sunrise, the river gate locked. The lower city stayed dry. Outside the wall, seven ferry lamps still burned.

Only then did Rowan notice that Ilya's hands were bleeding.

"You should have told me," Rowan said.

"You were busy being dramatic."

"I was saving the city."

"I was also saving the city. I was simply quieter."

Mara wrote that down, because someone had to keep the true record."#;
    let compressed_replacement = r#"# River Gate

Meridian remembered Rowan and Ilya when the warning bell rang before dawn. The old gate had once belonged to their separate hands, but now their shared will moved inside one guardian. Meridian sealed the river gate, saved the lower city, and kept the ferry lamps burning. The council later recorded that the crisis ended at sunrise."#;
    let repaired_replacement = r#"# River Gate

The warning bell rang before dawn, while the ferry lamps still trembled on the black water. Meridian stood at the toll arch with the old ledger tucked against its ribs and one hand already resting on the gate chains. It had Rowan's habit of counting every cost before moving and Ilya's habit of moving before fear could turn into law. The city had slept through three false alarms that winter. This one made the river answer back.

"Tell me that is another broken pulley," Mara said, arriving with her coat half-buttoned and ink on her cheek.

"It is not another broken pulley," Meridian said. The dry humor in its voice sounded like an old exchange remembered from two mouths at once. "And before breakfast, apparently, I still do not lie."

The joke should have helped. It did not. Beyond the bridge, a second bell answered from the south tower, then a third from the drowned chapel. Every signal named the same impossible thing: the river gate was opening from below.

Mara looked from the ledger to the chain wheel. "The council wants the gate sealed and the boats released."

"They cannot have both."

"They know."

For a moment Meridian did not move. The gate had been built by Rowan's family, repaired by Ilya's, and cursed by everyone who had ever paid a toll there. Both histories pressed through its fused memory with equal force. If the gate failed, the lower city would flood. If it held, the ferry crews trapped outside the wall would drown.

Meridian opened the ledger with Rowan's precision and set both hands on the chain wheel with Ilya's strength.

"Same as the lockhouse fire?" Mara asked, because she had heard the story often enough to know it mattered.

"Same as the lockhouse fire," Meridian said, and smiled without looking away from the river. "I read. I pull. I argue with myself afterward."

It worked while the bells multiplied. Meridian called measurements, counterweights, names of boats, names of streets. Then it hauled the wheel until the chain cut through its gloves. Mara ran messages between the toll arch and the shouting council clerk. Once, when the wheel slipped, Meridian caught itself against the stone and laughed in the sharp, breathless way Rowan and Ilya had once laughed together when fear had no time to finish.

At sunrise, the river gate locked. The lower city stayed dry. Outside the wall, seven ferry lamps still burned.

Only then did Mara notice that Meridian's hands were bleeding.

"You should have told me," she said.

"You were busy being dramatic."

"I was taking minutes."

"Then write that the city was saved by a very quiet argument."

Mara wrote that down, because someone had to keep the true record."#;

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question:
            "Need to revamp the story so Meridian is now formed from Rowan and Ilya, and those two no longer exist as separate people."
                .to_string(),
        model_profile_id: None,
        sampling_mode: Some("drafting".to_string()),
        conversation_turns: Vec::new(),
        model_response: None,
        model_responses: vec![
            r#"{"workflow":"assistant_rewrite_semantic_contract","status":"success","user_visible_text":"Semantic rewrite contract prepared.","proposed_actions":[],"metadata":{"requested_change":"Make Meridian the revised premise formed from the source elements.","revision_brief":"Rewrite the manuscript around Meridian while preserving the original crisis structure.","new_premise_requirements":["Meridian carries Rowan and Ilya"],"invalidated_old_facts":["Rowan and Ilya no longer act as separate people"],"required_transformations":["Internalize Rowan and Ilya into Meridian"],"scene_functions_to_preserve":["warning bell setup","river gate crisis","council pressure","ferry stakes","Mara witness/payoff","dialogue banter function"],"source_elements_requiring_trace":["Rowan","Ilya"],"forbidden_reinterpretations":["summarizing the crisis instead of dramatizing it"],"shallow_failure_modes":["A compressed summary that drops the gate work and final record beat"],"validation_checks":["The revised manuscript preserves the crisis and payoff"]},"warnings":[],"errors":[]}"#.to_string(),
            compressed_replacement.to_string(),
            repaired_replacement.to_string(),
        ],
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "River Gate".to_string(),
            content: content.to_string(),
            word_count: 0,
            scene_count: 1,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let staged = response
        .staged_edit
        .unwrap_or_else(|| panic!("staged edit: {:?}", response.parsed_response));
    assert_eq!(staged.replacement_text, repaired_replacement);
    assert!(response
        .parsed_response
        .warnings
        .iter()
        .any(|warning| warning.contains("local validation")));
    let prompt = response.prepared_request.messages.last().expect("prompt").content.as_str();
    assert!(prompt.contains("Original story function ledger"));
    assert!(prompt.contains("preservation floor"));
}

/// Checks that assistant chat repairs broad rewrite that fails static quality validation.
#[test]
fn assistant_chat_repairs_broad_rewrite_that_fails_static_quality_validation() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Assistant Static Quality")
        .expect("create");
    let content = "# Chapter\n\nAiko and Sayuri waited in the wing.\nYuzuki danced alone.";
    let malformed_replacement =
        "# Chapter\n\nYuzuki whispered, \"Aiko and Sayuri are still with me.\nThe theatre waited.";
    let repaired_replacement =
        "# Chapter\n\nYuzuki whispered, \"Aiko and Sayuri are still with me.\"\nThe theatre waited while their shared courage steadied her feet.";

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Need to revamp the story so Yuzuki is the new premise created from Aiko and Sayuri."
            .to_string(),
        model_profile_id: None,
        sampling_mode: Some("drafting".to_string()),
        conversation_turns: Vec::new(),
        model_response: None,
        model_responses: vec![
            r#"{"workflow":"assistant_rewrite_semantic_contract","status":"success","user_visible_text":"Semantic rewrite contract prepared.","proposed_actions":[],"metadata":{"requested_change":"Make Yuzuki the requested new premise created from source elements.","revision_brief":"Rewrite the manuscript around the new premise.","new_premise_requirements":["Yuzuki embodies the source elements"],"invalidated_old_facts":["Aiko and Sayuri no longer act independently"],"required_transformations":["Carry source traces into Yuzuki"],"scene_functions_to_preserve":["wing pressure"],"source_elements_requiring_trace":["Aiko","Sayuri"],"forbidden_reinterpretations":[],"shallow_failure_modes":[],"validation_checks":["Dialogue is mechanically sound"]},"warnings":[],"errors":[]}"#.to_string(),
            malformed_replacement.to_string(),
            repaired_replacement.to_string(),
        ],
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Chapter".to_string(),
            content: content.to_string(),
            word_count: 11,
            scene_count: 1,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let staged = response.staged_edit.expect("staged edit");
    assert_eq!(staged.replacement_text, repaired_replacement);
    assert!(response
        .parsed_response
        .warnings
        .iter()
        .any(|warning| warning.contains("local validation")));
    let prompt = response.prepared_request.messages.last().expect("prompt").content.as_str();
    assert!(prompt.contains("unbalanced dialogue quotation marks"));
}

/// Checks that assistant chat repairs broad rewrite with stale event reference.
#[test]
fn assistant_chat_repairs_broad_rewrite_with_stale_event_reference() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Assistant Stale Event Revamp")
        .expect("create");
    let content = "# Dawn Trial\n\nLena crossed the trial bridge under arrow fire. One arrow cut her palm, but she kept the oath-stone raised until the gate opened.\n\nAfterward, the wound healed under the morning bell.";
    let stale_replacement = "# Dawn Trial\n\nLena crossed the trial bridge in silence and raised the oath-stone until the gate opened.\n\nAfterward, she healed before the morning bell.";
    let repaired_replacement = "# Dawn Trial\n\nLena crossed the trial bridge beneath quiet arrow fire. One arrow cut her palm, but she kept the oath-stone raised until the gate opened without a shout.\n\nAfterward, the wound healed under the morning bell.";

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Need to revamp the story so the trial has a quieter tone across the chapter."
            .to_string(),
        model_profile_id: None,
        sampling_mode: Some("drafting".to_string()),
        conversation_turns: Vec::new(),
        model_response: None,
        model_responses: vec![
            r#"{"workflow":"assistant_rewrite_semantic_contract","status":"success","user_visible_text":"Semantic rewrite contract prepared.","proposed_actions":[],"metadata":{"requested_change":"Make the trial quieter in tone.","revision_brief":"Rewrite the manuscript with quieter tone while preserving event logic.","new_premise_requirements":["The tone is quieter"],"invalidated_old_facts":[],"required_transformations":["Reduce intensity without removing event support"],"scene_functions_to_preserve":["bridge trial","oath-stone gate opening","injury and healing consequence"],"source_elements_requiring_trace":[],"forbidden_reinterpretations":[],"shallow_failure_modes":["Referencing healing after removing the injury"],"validation_checks":["Event references remain supported"]},"warnings":[],"errors":[]}"#.to_string(),
            stale_replacement.to_string(),
            repaired_replacement.to_string(),
        ],
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Dawn Trial".to_string(),
            content: content.to_string(),
            word_count: 32,
            scene_count: 1,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let staged = response
        .staged_edit
        .unwrap_or_else(|| panic!("staged edit: {:?}", response.parsed_response));
    assert_eq!(staged.replacement_text, repaired_replacement);
    assert!(response
        .parsed_response
        .warnings
        .iter()
        .any(|warning| warning.contains("local validation")));
    let prompt = response.prepared_request.messages.last().expect("prompt").content.as_str();
    assert!(prompt.contains("healing or recovery"));
    assert!(prompt.contains("injury event"));
}

/// Checks that assistant chat stages broad rewrite with review required when local validation
/// still fails.
#[test]
fn assistant_chat_stages_broad_rewrite_with_review_required_when_local_validation_still_fails() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Assistant Review Required")
        .expect("create");
    let content = "# Dawn Trial\n\nLena crossed the trial bridge under arrow fire. One arrow cut her palm, but she kept the oath-stone raised until the gate opened.\n\nAfterward, the wound healed under the morning bell.";
    let stale_replacement = "# Dawn Trial\n\nLena crossed the trial bridge in silence and raised the oath-stone until the gate opened.\n\nAfterward, she healed before the morning bell.";

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Need to revamp the story so the trial has a quieter tone across the chapter."
            .to_string(),
        model_profile_id: None,
        sampling_mode: Some("drafting".to_string()),
        conversation_turns: Vec::new(),
        model_response: None,
        model_responses: vec![
            r#"{"workflow":"assistant_rewrite_semantic_contract","status":"success","user_visible_text":"Semantic rewrite contract prepared.","proposed_actions":[],"metadata":{"requested_change":"Make the trial quieter in tone.","revision_brief":"Rewrite the manuscript with quieter tone while preserving event logic.","new_premise_requirements":["The tone is quieter"],"invalidated_old_facts":[],"required_transformations":["Reduce intensity without removing event support"],"scene_functions_to_preserve":["bridge trial","oath-stone gate opening","injury and healing consequence"],"source_elements_requiring_trace":[],"forbidden_reinterpretations":[],"shallow_failure_modes":["Referencing healing after removing the injury"],"validation_checks":["Event references remain supported"]},"warnings":[],"errors":[]}"#.to_string(),
            stale_replacement.to_string(),
        ],
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Dawn Trial".to_string(),
            content: content.to_string(),
            word_count: 32,
            scene_count: 1,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let staged = response
        .staged_edit
        .unwrap_or_else(|| panic!("staged edit: {:?}", response.parsed_response));
    assert_eq!(staged.replacement_text, stale_replacement);
    assert_eq!(response.parsed_response.metadata["review_required"], serde_json::json!(true));
    assert!(response
        .parsed_response
        .metadata
        .get("validation_concerns")
        .and_then(|value| value.as_array())
        .is_some_and(|concerns| !concerns.is_empty()));
    assert!(response
        .parsed_response
        .warnings
        .iter()
        .any(|warning| warning.contains("staged for user review instead of blocking")));
    assert!(response
        .parsed_response
        .warnings
        .iter()
        .any(|warning| warning.contains("healing or recovery")));
}

/// Checks that assistant chat reprompts non schema response before staging edit.
#[test]
fn assistant_chat_reprompts_non_schema_response_before_staging_edit() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Assistant Strict Schema")
        .expect("create");
    let content = "The bell rang quickly.";
    let invalid_response = "I will make the bell slower without returning JSON.".to_string();
    let corrected_response = r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"I staged the slower bell beat.","proposed_actions":[{"action_type":"stage_manuscript_text","original_text":"The bell rang quickly.","replacement_text":"The bell tolled once, slow and low.","review_mode":"replace"}],"metadata":{},"warnings":[],"errors":[]}"#.to_string();

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Rewrite the bell beat.".to_string(),
        model_profile_id: None,
        sampling_mode: Some("drafting".to_string()),
        conversation_turns: Vec::new(),
        model_response: None,
        model_responses: vec![invalid_response, corrected_response],
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Chapter 1".to_string(),
            content: content.to_string(),
            word_count: 4,
            scene_count: 0,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let staged = response.staged_edit.expect("staged edit");
    assert_eq!(staged.replacement_text, "The bell tolled once, slow and low.");
    assert!(response
        .parsed_response
        .warnings
        .iter()
        .any(|warning| warning.contains("strict assistant response schema")));
}

/// Checks that assistant chat accepts markdown fenced schema response without reprompt.
#[test]
fn assistant_chat_accepts_markdown_fenced_schema_response_without_reprompt() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Assistant Fenced Schema")
        .expect("create");
    let content = "The bell rang quickly.";
    let fenced_response = r#"```json
{"workflow":"assistant_chat","status":"success","user_visible_text":"I staged the slower bell beat.","proposed_actions":[{"action_type":"stage_manuscript_text","original_text":"The bell rang quickly.","replacement_text":"The bell tolled once, slow and low.","review_mode":"replace"}],"metadata":{},"warnings":[],"errors":[]}
```"#;

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Rewrite the bell beat.".to_string(),
        model_profile_id: None,
        sampling_mode: Some("drafting".to_string()),
        conversation_turns: Vec::new(),
        model_response: Some(fenced_response.to_string()),
        model_responses: Vec::new(),
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Chapter 1".to_string(),
            content: content.to_string(),
            word_count: 4,
            scene_count: 0,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let staged = response.staged_edit.expect("staged edit");
    assert_eq!(staged.replacement_text, "The bell tolled once, slow and low.");
    assert!(!response
        .parsed_response
        .warnings
        .iter()
        .any(|warning| warning.contains("strict assistant response schema")));
}

/// Checks that assistant chat reprompts tiny revamp patch into broader coverage.
#[test]
fn assistant_chat_reprompts_tiny_revamp_patch_into_broader_coverage() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Assistant Broad Revamp").expect("create");
    let content = "Scene one keeps old Yuzuki alone.\nScene two keeps Aiko and Sayuri separate.\nScene three still treats the fusion as rumor.";

    let partial_response = r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"I staged one key passage.","proposed_actions":[{"action_type":"stage_manuscript_text","original_text":"old Yuzuki alone","replacement_text":"Yuzuki carrying Aiko and Sayuri together","review_mode":"replace"}],"metadata":{},"warnings":[],"errors":[]}"#.to_string();
    let broader_response = r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"I broadened the revamp across the chapter.","proposed_actions":[{"action_type":"stage_manuscript_text","original_text":"Scene one keeps old Yuzuki alone.","replacement_text":"Scene one frames Yuzuki as Aiko and Sayuri's shared future.","review_mode":"replace"},{"action_type":"stage_manuscript_text","original_text":"Scene two keeps Aiko and Sayuri separate.","replacement_text":"Scene two shows Aiko's courage and Sayuri's discipline moving together inside Yuzuki.","review_mode":"replace"},{"action_type":"stage_manuscript_text","original_text":"Scene three still treats the fusion as rumor.","replacement_text":"Scene three treats the fusion as the central truth everyone must respond to.","review_mode":"replace"}],"metadata":{},"warnings":[],"errors":[]}"#.to_string();

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Need to revamp the story around a new canon.".to_string(),
        model_profile_id: None,
        sampling_mode: Some("drafting".to_string()),
        conversation_turns: Vec::new(),
        model_response: None,
        model_responses: vec![partial_response, broader_response],
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Chapter 1".to_string(),
            content: content.to_string(),
            word_count: 18,
            scene_count: 3,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let staged = response.staged_edit.expect("staged edit");
    assert_eq!(staged.hunks.len(), 3);
    assert!(response
        .parsed_response
        .warnings
        .iter()
        .any(|warning| warning.contains("broader staged edit coverage")));
    let prompt = response.prepared_request.messages.last().expect("prompt").content.as_str();
    assert!(prompt.contains("complete revised active document as plain Markdown"));
    assert!(prompt.contains("covered only"));
}

/// Checks that assistant chat escalates repeated tiny revamp patch to full document
/// replacement.
#[test]
fn assistant_chat_escalates_repeated_tiny_revamp_patch_to_full_document_replacement() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Assistant Full Replacement Escalation")
            .expect("create");
    let content = "Scene one keeps old Yuzuki alone.\nScene two keeps Aiko and Sayuri separate.\nScene three still treats the fusion as rumor.\nScene four leaves the finale unchanged.";
    let replacement = "Scene one frames Yuzuki as Aiko and Sayuri's shared future.\nScene two lets Aiko's courage and Sayuri's discipline move together inside Yuzuki.\nScene three treats the fusion as the central truth everyone must respond to.\nScene four rewrites the finale around the fused identity.";

    let first_tiny_response = r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"I staged one key passage.","proposed_actions":[{"action_type":"stage_manuscript_text","original_text":"old Yuzuki alone","replacement_text":"Yuzuki carrying Aiko and Sayuri together","review_mode":"replace"}],"metadata":{},"warnings":[],"errors":[]}"#.to_string();
    let second_tiny_response = r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"I staged another key passage.","proposed_actions":[{"action_type":"stage_manuscript_text","original_text":"Aiko and Sayuri separate","replacement_text":"Aiko and Sayuri fused inside Yuzuki","review_mode":"replace"}],"metadata":{},"warnings":[],"errors":[]}"#.to_string();
    let full_response = format!(
        r#"{{"workflow":"assistant_chat","status":"success","user_visible_text":"I staged the full revamp.","proposed_actions":[{{"action_type":"stage_manuscript_text","original_text":{},"replacement_text":{},"review_mode":"replace"}}],"metadata":{{}},"warnings":[],"errors":[]}}"#,
        serde_json::to_string(content).expect("content json"),
        serde_json::to_string(replacement).expect("replacement json"),
    );

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Need to revamp the story around a new canon.".to_string(),
        model_profile_id: None,
        sampling_mode: Some("drafting".to_string()),
        conversation_turns: Vec::new(),
        model_response: None,
        model_responses: vec![first_tiny_response, second_tiny_response, full_response],
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Chapter 1".to_string(),
            content: content.to_string(),
            word_count: 25,
            scene_count: 4,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let staged = response.staged_edit.expect("staged edit");
    assert_eq!(staged.hunks.len(), 1);
    assert_eq!(staged.original_text, content);
    assert_eq!(staged.replacement_text, replacement);
    let prompt = response.prepared_request.messages.last().expect("prompt").content.as_str();
    assert!(prompt.contains("complete revised active document as plain Markdown"));
    assert!(prompt.contains("no JSON envelope"));
    assert!(response
        .parsed_response
        .warnings
        .iter()
        .any(|warning| warning.contains("broader staged edit coverage")));
}

/// Checks that assistant chat editing mode keeps multiple actions to one focused edit.
#[test]
fn assistant_chat_editing_mode_keeps_multiple_actions_to_one_focused_edit() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Assistant Focused Edit").expect("create");
    let content = "The bell rang quickly.\nLyra ran through the gate.";

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Revise this selected passage.".to_string(),
        model_profile_id: None,
        sampling_mode: Some("editing".to_string()),
        conversation_turns: Vec::new(),
        model_response: Some(r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"I staged both revisions.","proposed_actions":[{"action_type":"stage_manuscript_text","original_text":"The bell rang quickly.","replacement_text":"The bell tolled once, slow and low.","review_mode":"replace"},{"action_type":"stage_manuscript_text","original_text":"Lyra ran through the gate.","replacement_text":"Lyra crossed the gate without hurry.","review_mode":"replace"}],"metadata":{},"warnings":[],"errors":[]}"#.to_string()),
        model_responses: Vec::new(),
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Chapter 1".to_string(),
            content: content.to_string(),
            word_count: 9,
            scene_count: 0,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let staged = response.staged_edit.expect("staged edit");
    assert_eq!(staged.hunks.len(), 1);
    assert_eq!(staged.original_text, "The bell rang quickly.");
    assert!(response
        .parsed_response
        .warnings
        .iter()
        .any(|warning| warning.contains("only the first safe edit")));
    let prompt = response.prepared_request.messages.last().expect("prompt").content.as_str();
    assert!(prompt.contains("Assistant mode:\nediting"));
    assert!(prompt.contains("Return at most one stage_manuscript_text action"));
}

/// Checks that assistant chat drafting mode rejects overlapping staged edits.
#[test]
fn assistant_chat_drafting_mode_rejects_overlapping_staged_edits() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Assistant Overlap Edit").expect("create");
    let content = "The bell rang quickly.";

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Revise this twice.".to_string(),
        model_profile_id: None,
        sampling_mode: Some("drafting".to_string()),
        conversation_turns: Vec::new(),
        model_response: Some(r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"I staged overlapping revisions.","proposed_actions":[{"action_type":"stage_manuscript_text","original_text":"The bell rang quickly.","replacement_text":"The bell tolled once.","review_mode":"replace"},{"action_type":"stage_manuscript_text","original_text":"bell rang","replacement_text":"bronze bell tolled","review_mode":"replace"}],"metadata":{},"warnings":[],"errors":[]}"#.to_string()),
        model_responses: Vec::new(),
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Chapter 1".to_string(),
            content: content.to_string(),
            word_count: 4,
            scene_count: 0,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    assert!(response.staged_edit.is_none());
    assert_eq!(response.parsed_response.status, "error");
    assert!(response
        .parsed_response
        .errors
        .iter()
        .any(|error| error.contains("overlapping active-document ranges")));
}

/// Checks that assistant chat drafting mode stages valid edits when one hunk is invalid.
#[test]
fn assistant_chat_drafting_mode_stages_valid_edits_when_one_hunk_is_invalid() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Assistant Partial Multi Edit")
        .expect("create");
    let content = "The bell rang quickly.\nLyra ran through the gate.";

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Revamp the story with broad changes.".to_string(),
        model_profile_id: None,
        sampling_mode: Some("drafting".to_string()),
        conversation_turns: Vec::new(),
        model_response: Some(r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"I staged a broad revision.","proposed_actions":[{"action_type":"stage_manuscript_text","original_text":"The bell rang quickly.","replacement_text":"The bell tolled once, slow and low.","review_mode":"replace"},{"action_type":"stage_manuscript_text","original_text":"This passage is not in the document.","replacement_text":"This cannot be applied.","review_mode":"replace"},{"action_type":"stage_manuscript_text","original_text":"Lyra ran through the gate.","replacement_text":"Lyra crossed the gate without hurry.","review_mode":"replace"}],"metadata":{},"warnings":[],"errors":[]}"#.to_string()),
        model_responses: Vec::new(),
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Chapter 1".to_string(),
            content: content.to_string(),
            word_count: 9,
            scene_count: 0,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let staged = response.staged_edit.expect("staged edit");
    assert_eq!(staged.hunks.len(), 2);
    assert_eq!(staged.hunks[0].original_text, "The bell rang quickly.");
    assert_eq!(staged.hunks[1].original_text, "Lyra ran through the gate.");
    assert!(response.parsed_response.errors.is_empty());
    assert!(response
        .parsed_response
        .warnings
        .iter()
        .any(|warning| warning.contains("Skipped 1 invalid assistant edit")));
}

/// Checks that assistant chat finds unique original text when range is absent.
#[test]
fn assistant_chat_finds_unique_original_text_when_range_is_absent() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Assistant Original Text")
        .expect("create");
    let content = "Lyra opened the bronze gate.";

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Tighten the gate action.".to_string(),
        model_profile_id: None,
        sampling_mode: None,
        conversation_turns: Vec::new(),
        model_response: Some(r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"I staged the gate action.","proposed_actions":[{"action_type":"stage_manuscript_text","original_text":"opened the bronze gate","replacement_text":"unlatched the bronze gate","review_mode":"replace"}],"metadata":{},"warnings":[],"errors":[]}"#.to_string()),
        model_responses: Vec::new(),
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Chapter 1".to_string(),
            content: content.to_string(),
            word_count: 5,
            scene_count: 0,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let staged = response.staged_edit.expect("staged edit");
    assert_eq!(staged.range_start, 5);
    assert_eq!(staged.original_text, "opened the bronze gate");
    assert_eq!(staged.replacement_text, "unlatched the bronze gate");
}

/// Checks that assistant chat accepts common rewrite field aliases.
#[test]
fn assistant_chat_accepts_common_rewrite_field_aliases() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Assistant Rewrite Aliases")
        .expect("create");
    let content = "Old premise paragraph.";

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Revamp the story premise.".to_string(),
        model_profile_id: None,
        sampling_mode: Some("drafting".to_string()),
        conversation_turns: Vec::new(),
        model_response: Some(r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"I staged the replacement.","proposed_actions":[{"action_type":"stage_manuscript_text","current_text":"Old premise paragraph.","revised_text":"New premise paragraph.","review_mode":"replace"}],"metadata":{},"warnings":[],"errors":[]}"#.to_string()),
        model_responses: Vec::new(),
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Chapter 1".to_string(),
            content: content.to_string(),
            word_count: 3,
            scene_count: 0,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let staged = response.staged_edit.expect("staged edit");
    assert_eq!(staged.original_text, "Old premise paragraph.");
    assert_eq!(staged.replacement_text, "New premise paragraph.");
    assert!(response.parsed_response.errors.is_empty());
}

/// Checks that assistant chat rejects replacement misfiled as original text.
#[test]
fn assistant_chat_rejects_replacement_misfiled_as_original_text() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Assistant Misfiled Full Edit")
        .expect("create");
    let content = "# Chapter\n\nOld premise paragraph.\nOld ending paragraph.";
    let replacement = "# Chapter\n\nNew premise paragraph.\nNew ending paragraph.";

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Revamp the story premise.".to_string(),
        model_profile_id: None,
        sampling_mode: Some("drafting".to_string()),
        conversation_turns: Vec::new(),
        model_response: Some(format!(
            r#"{{"workflow":"assistant_chat","status":"success","user_visible_text":"I staged the full replacement.","proposed_actions":[{{"action_type":"stage_manuscript_text","target_range":{{"start":0,"end":12}},"original_text":{},"review_mode":"replace"}}],"metadata":{{}},"warnings":[],"errors":[]}}"#,
            serde_json::to_string(replacement).expect("replacement json")
        )),
        model_responses: Vec::new(),
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Chapter 1".to_string(),
            content: content.to_string(),
            word_count: 6,
            scene_count: 0,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    assert!(response.staged_edit.is_none());
    assert_eq!(response.parsed_response.status, "error");
    assert!(response
        .parsed_response
        .errors
        .iter()
        .any(|error| error.contains("did not include replacement_text")));
}

/// Checks that assistant chat falls back to unique original text when range mismatches.
#[test]
fn assistant_chat_falls_back_to_unique_original_text_when_range_mismatches() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Assistant Bad Range").expect("create");
    let content = "The bell rang quickly.";

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Rewrite the bell action.".to_string(),
        model_profile_id: None,
        sampling_mode: None,
        conversation_turns: Vec::new(),
        model_response: Some(r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"I staged a revision.","proposed_actions":[{"action_type":"stage_manuscript_text","target_range":{"start":1,"end":21},"original_text":"The bell rang quickly.","replacement_text":"The bell chimed rapidly.","review_mode":"replace"}],"metadata":{},"warnings":[],"errors":[]}"#.to_string()),
        model_responses: Vec::new(),
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Chapter 1".to_string(),
            content: content.to_string(),
            word_count: 4,
            scene_count: 0,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let staged = response.staged_edit.expect("staged edit");
    assert_eq!(staged.range_start, 0);
    assert_eq!(staged.range_end, content.chars().count());
    assert_eq!(staged.original_text, content);
    assert_eq!(staged.replacement_text, "The bell chimed rapidly.");
    assert!(response.parsed_response.errors.is_empty());
    let prompt = response.prepared_request.messages.last().expect("user prompt").content.as_str();
    assert!(prompt.contains("Active document title:\nChapter 1"));
    assert!(prompt.contains(
        "Active document text (edit ranges count only this text):\nThe bell rang quickly."
    ));
}

/// Checks that assistant chat requests corrected diff when staged edit target is invalid.
#[test]
fn assistant_chat_requests_corrected_diff_when_staged_edit_target_is_invalid() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Assistant Repair Edit").expect("create");
    let content = "The bell rang quickly.";

    let invalid_response = r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"I staged a revision.","proposed_actions":[{"action_type":"stage_manuscript_text","original_text":"The bell rang slowly.","replacement_text":"The bell tolled once.","review_mode":"replace"}],"metadata":{},"warnings":[],"errors":[]}"#.to_string();
    let corrected_response = r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"I corrected the staged revision.","proposed_actions":[{"action_type":"stage_manuscript_text","original_text":"The bell rang quickly.","replacement_text":"The bell tolled once.","review_mode":"replace"}],"metadata":{},"warnings":[],"errors":[]}"#.to_string();

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Rewrite the bell action.".to_string(),
        model_profile_id: None,
        sampling_mode: None,
        conversation_turns: Vec::new(),
        model_response: None,
        model_responses: vec![invalid_response, corrected_response],
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Chapter 1".to_string(),
            content: content.to_string(),
            word_count: 4,
            scene_count: 0,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let staged = response.staged_edit.expect("staged edit");
    assert_eq!(staged.original_text, "The bell rang quickly.");
    assert_eq!(staged.replacement_text, "The bell tolled once.");
    assert!(response
        .parsed_response
        .warnings
        .iter()
        .any(|warning| warning.contains("corrected staged edit")));
    let prompt = response.prepared_request.messages.last().expect("prompt").content.as_str();
    assert!(prompt.contains("Correction required"));
    assert!(prompt.contains("previous staged edit could not be safely applied"));
}

/// Checks that assistant chat rejects ambiguous chat edit without changing content.
#[test]
fn assistant_chat_rejects_ambiguous_chat_edit_without_changing_content() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Assistant Ambiguous Edit")
        .expect("create");

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Rewrite the repeated word.".to_string(),
        model_profile_id: None,
        sampling_mode: None,
        conversation_turns: Vec::new(),
        model_response: Some(r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"I tried to stage the edit.","proposed_actions":[{"action_type":"stage_manuscript_text","original_text":"bell","replacement_text":"chime","review_mode":"replace"}],"metadata":{},"warnings":[],"errors":[]}"#.to_string()),
        model_responses: Vec::new(),
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Chapter 1".to_string(),
            content: "The bell answered the bell.".to_string(),
            word_count: 5,
            scene_count: 0,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    assert!(response.staged_edit.is_none());
    assert_eq!(response.parsed_response.status, "error");
    assert!(response
        .parsed_response
        .errors
        .iter()
        .any(|error| error.contains("matched multiple places")));
}
