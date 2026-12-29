// Exercises Assistant Chat service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::ai_harness_assistant_chat::{
    AssistantChatRequest, AssistantContextDocumentRequest, AssistantConversationTurn,
    AssistantLoadedDocument,
};
use storytelling_ai_canvas_lib::models::ai_harness_model_connection_profiles::{
    ModelProfileDraft, SaveModelProfileRequest,
};
use storytelling_ai_canvas_lib::models::context_pin_context_entries::SetContextEntryPinRequest;
use storytelling_ai_canvas_lib::models::document_store_create_chapters::CreateChapterRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_categories::CreateWorldCategoryRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_entries::CreateWorldEntryRequest;
use storytelling_ai_canvas_lib::models::world_store_edit_world_entries::UpdateWorldEntryRequest;
use storytelling_ai_canvas_lib::services::ai_harness::assistant_chat::ask_assistant_chat;
use storytelling_ai_canvas_lib::services::ai_harness::model_connection_profiles::save_model_profile;
use storytelling_ai_canvas_lib::services::context::pin_context_entries::set_context_entry_pin;
use storytelling_ai_canvas_lib::services::document_store::create_chapters::create_chapter;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::world_store::create_world_categories::create_world_category;
use storytelling_ai_canvas_lib::services::world_store::create_world_entries::create_world_entry;
use storytelling_ai_canvas_lib::services::world_store::edit_world_entries::update_world_entry;

/// Carries App Data Env Guard data across the Assistant chat service backend boundary.
struct AppDataEnvGuard {
    previous: Option<std::ffi::OsString>,
}

/// Manages the temporary app-data environment override used by service tests.
impl AppDataEnvGuard {
    /// Sets the app-data directory override and remembers the previous value.
    fn set(path: impl AsRef<std::path::Path>) -> Self {
        let previous = std::env::var_os("STORYWRITER_APP_DATA_DIR");
        std::env::set_var("STORYWRITER_APP_DATA_DIR", path.as_ref());
        Self { previous }
    }
}

/// Restores the app-data environment override after a service test exits.
impl Drop for AppDataEnvGuard {
    /// Restores or clears the prior app-data directory environment value.
    fn drop(&mut self) {
        if let Some(previous) = self.previous.as_ref() {
            std::env::set_var("STORYWRITER_APP_DATA_DIR", previous);
        } else {
            std::env::remove_var("STORYWRITER_APP_DATA_DIR");
        }
    }
}

/// Checks that assistant chat includes pinned and automatic context candidates.
#[test]
fn assistant_chat_includes_pinned_and_automatic_context_candidates() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Assistant Service").expect("create");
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
        name: "Vex".to_string(),
        status: "draft".to_string(),
        summary: "Gate witness.".to_string(),
    })
    .expect("vex");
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
        "Vex waits at the gate.",
    )
    .expect("save document");

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        selection_attachment: None,
        creative: None,
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "How should Vex sound?".to_string(),
        model_profile_id: None,
        sampling_mode: None,
        conversation_turns: Vec::new(),
        model_response: Some(r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"Keep Vex concise.","proposed_actions":[],"metadata":{"summary":"Answered"},"warnings":[],"errors":[]}"#.to_string()),
        model_responses: Vec::new(),
        loaded_document: None,
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    assert_eq!(response.assistant_message.text, "Keep Vex concise.");
    assert_eq!(
        response
            .prepared_request
            .context_candidates
            .iter()
            .map(|candidate| (candidate.title.as_str(), candidate.source.as_str()))
            .collect::<Vec<_>>(),
        vec![("Lyra", "pinned"), ("Vex", "automatic")]
    );
}

/// Checks that assistant chat reports active model profile context.
#[test]
fn assistant_chat_reports_active_model_profile_context() {
    let parent = tempfile::tempdir().expect("temp parent");
    let app_data = tempfile::tempdir().expect("app data");
    let _app_data_guard = AppDataEnvGuard::set(app_data.path());
    let project =
        project_lifecycle::create_project(parent.path(), "Assistant Profile").expect("create");
    let saved_profiles = save_model_profile(SaveModelProfileRequest {
        profile: ModelProfileDraft {
            id: None,
            name: "Local".to_string(),
            model_service_address: "http://localhost:1234/v1".to_string(),
            model_name: "local-model".to_string(),
            request_mode: "chat".to_string(),
            context_limit: 4096,
            api_key: None,
            temperature_defaults: Default::default(),
            decomposition_enabled: false,
            broad_rewrite_strategy: "full_document_markdown".to_string(),
            supports_json_response_format: true,
        },
        make_active: true,
    })
    .expect("save profile");
    let profile_id = saved_profiles.active_profile_id.expect("active profile id");

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        selection_attachment: None,
        creative: None,
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Which model is active?".to_string(),
        model_profile_id: Some(profile_id),
        sampling_mode: None,
        conversation_turns: Vec::new(),
        model_response: Some(r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"Local profile is active.","proposed_actions":[],"metadata":{},"warnings":[],"errors":[]}"#.to_string()),
        model_responses: Vec::new(),
        loaded_document: None,
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    assert_eq!(response.prepared_request.model_profile_name.as_deref(), Some("Local"));
    assert_eq!(response.prepared_request.model_name.as_deref(), Some("local-model"));
    assert_eq!(response.prepared_request.context_plan.limit, 4096);
}

/// Checks that assistant chat sends complete active document to model.
#[test]
fn assistant_chat_sends_complete_active_document_to_model() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Assistant Full Active").expect("create");
    let middle = "Quiet filler line without the answer.\n".repeat(150);
    let manuscript =
        format!("Opening line.\n{middle}FINAL ANSWER MARKER: Yuzuki enters after midnight.");
    project_lifecycle::save_document(&project.path, "story-main", "chapter-1", &manuscript)
        .expect("save active document");

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        selection_attachment: None,
        creative: None,
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "What happens at the end?".to_string(),
        model_profile_id: None,
        sampling_mode: None,
        conversation_turns: Vec::new(),
        model_response: Some(r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"The ending marker is visible.","proposed_actions":[],"metadata":{},"warnings":[],"errors":[]}"#.to_string()),
        model_responses: Vec::new(),
        loaded_document: None,
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let prompt = response
        .prepared_request
        .messages
        .iter()
        .map(|message| message.content.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(manuscript.len() > 4_000);
    assert!(prompt.contains("Opening line."));
    assert!(prompt.contains("FINAL ANSWER MARKER: Yuzuki enters after midnight."));
    assert!(response.prepared_request.active_document.excerpt.contains("FINAL ANSWER MARKER"));
}

/// Checks that assistant chat returns unique message ids per response.
#[test]
fn assistant_chat_returns_unique_message_ids_per_response() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Assistant Message Ids").expect("create");

    let first = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        selection_attachment: None,
        creative: None,
        project_path: project.path.clone(),
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "First question.".to_string(),
        model_profile_id: None,
        sampling_mode: None,
        conversation_turns: Vec::new(),
        model_response: Some(r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"First answer.","proposed_actions":[],"metadata":{},"warnings":[],"errors":[]}"#.to_string()),
        model_responses: Vec::new(),
        loaded_document: None,
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("first assistant response");
    let second = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        selection_attachment: None,
        creative: None,
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Second question.".to_string(),
        model_profile_id: None,
        sampling_mode: None,
        conversation_turns: Vec::new(),
        model_response: Some(r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"Second answer.","proposed_actions":[],"metadata":{},"warnings":[],"errors":[]}"#.to_string()),
        model_responses: Vec::new(),
        loaded_document: None,
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("second assistant response");

    assert_ne!(first.assistant_message.id, second.assistant_message.id);
    assert_ne!(first.conversation.messages[0].id, second.conversation.messages[0].id);
}

/// Checks that assistant chat includes bounded prior conversation turns for follow up
/// questions.
#[test]
fn assistant_chat_includes_bounded_prior_conversation_turns_for_follow_up_questions() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Assistant Follow Up").expect("create");
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "The active chapter mentions Yuzuki without explaining her.",
    )
    .expect("save document");
    let mut conversation_turns = (0..14)
        .map(|index| AssistantConversationTurn {
            role: "user".to_string(),
            text: format!("old archived turn {index:02}"),
        })
        .collect::<Vec<_>>();
    conversation_turns.push(AssistantConversationTurn {
        role: "user".to_string(),
        text: "Who is Yuzuki?".to_string(),
    });
    conversation_turns.push(AssistantConversationTurn {
        role: "assistant".to_string(),
        text: "Yuzuki is Yuzuki Akiyama, the vampire ballerina.".to_string(),
    });

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        selection_attachment: None,
        creative: None,
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Are there details of her?".to_string(),
        model_profile_id: None,
        sampling_mode: None,
        conversation_turns,
        model_response: Some(r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"Use the previous turn to resolve her as Yuzuki.","proposed_actions":[],"metadata":{},"warnings":[],"errors":[]}"#.to_string()),
        model_responses: Vec::new(),
        loaded_document: None,
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    assert_eq!(
        response.prepared_request.messages.len(),
        1 + 12 + 1,
        "system + bounded history + active question"
    );
    assert_eq!(response.prepared_request.messages[0].role, "system");
    let prompt = response
        .prepared_request
        .messages
        .iter()
        .map(|message| message.content.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(prompt.contains("Who is Yuzuki?"));
    assert!(prompt.contains("Yuzuki is Yuzuki Akiyama"));
    assert!(prompt.contains("Question:\nAre there details of her?"));
    assert!(!prompt.contains("old archived turn 00"));
    assert!(!prompt.contains("old archived turn 01"));
    assert_eq!(response.prepared_request.messages.last().unwrap().role, "user");
}

/// Checks that assistant chat sends complete context documents to model.
#[test]
fn assistant_chat_sends_complete_context_documents_to_model() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Assistant Full Context").expect("create");
    let category = create_world_category(CreateWorldCategoryRequest {
        project_path: project.path.clone(),
        name: "Character".to_string(),
        plural_name: Some("Characters".to_string()),
        icon_key: "user".to_string(),
        accent_color: "#d8a76f".to_string(),
    })
    .expect("category")
    .category;
    let pinned = create_world_entry(CreateWorldEntryRequest {
        project_path: project.path.clone(),
        category_id: category.id.clone(),
        name: "Yuzuki Akiyama".to_string(),
        status: "draft".to_string(),
        summary: "Metadata summary should not be the prompt body.".to_string(),
    })
    .expect("entry")
    .entry;
    let middle = "Pinned worldbuilding filler.\n".repeat(160);
    let pinned_notes =
        format!("Pinned notes opening.\n{middle}FINAL PINNED MARKER: Yuzuki hates noon bells.");
    update_world_entry(UpdateWorldEntryRequest {
        project_path: project.path.clone(),
        entry_id: pinned.id.clone(),
        category_id: category.id,
        name: pinned.name.clone(),
        aliases: Vec::new(),
        status: "draft".to_string(),
        summary: pinned.summary.clone(),
        notes: pinned_notes.clone(),
        facts: Vec::new(),
    })
    .expect("update pinned notes");
    set_context_entry_pin(SetContextEntryPinRequest {
        project_path: project.path.clone(),
        entry_id: pinned.id,
        pinned: true,
    })
    .expect("pin");
    project_lifecycle::save_document(&project.path, "story-main", "chapter-1", "Ask about Yuzuki.")
        .expect("save active document");

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        selection_attachment: None,
        creative: None,
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "What should I know about Yuzuki?".to_string(),
        model_profile_id: None,
        sampling_mode: None,
        conversation_turns: Vec::new(),
        model_response: Some(r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"The pinned document is visible.","proposed_actions":[],"metadata":{},"warnings":[],"errors":[]}"#.to_string()),
        model_responses: Vec::new(),
        loaded_document: None,
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let prompt = response
        .prepared_request
        .messages
        .iter()
        .map(|message| message.content.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(pinned_notes.len() > 4_000);
    assert!(prompt.contains("Pinned notes opening."));
    assert!(prompt.contains("FINAL PINNED MARKER: Yuzuki hates noon bells."));
    assert!(!prompt.contains("Metadata summary should not be the prompt body."));
}

/// Checks that assistant chat accepts world entry documents as active document.
#[test]
fn assistant_chat_accepts_world_entry_documents_as_active_document() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Assistant World Entry").expect("create");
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
        name: "Vampiric Ballerina".to_string(),
        status: "draft".to_string(),
        summary: "A dancer with a hidden hunger.".to_string(),
    })
    .expect("entry")
    .entry;
    update_world_entry(UpdateWorldEntryRequest {
        project_path: project.path.clone(),
        entry_id: entry.id.clone(),
        category_id: category.id,
        name: entry.name.clone(),
        aliases: Vec::new(),
        status: "draft".to_string(),
        summary: entry.summary,
        notes: "Moonlit dancer with a careful public mask.".to_string(),
        facts: Vec::new(),
    })
    .expect("notes");

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        selection_attachment: None,
        creative: None,
        project_path: project.path,
        story_id: Some("world-entry".to_string()),
        document_id: Some(entry.id),
        question: "What should this entry emphasize?".to_string(),
        model_profile_id: None,
        sampling_mode: None,
        conversation_turns: Vec::new(),
        model_response: Some(r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"Emphasize the contrast between poise and hunger.","proposed_actions":[],"metadata":{},"warnings":[],"errors":[]}"#.to_string()),
        model_responses: Vec::new(),
        loaded_document: None,
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    assert_eq!(response.prepared_request.active_document.story_id, "world-entry");
    assert_eq!(response.prepared_request.active_document.title, "Vampiric Ballerina");
    assert!(response
        .prepared_request
        .messages
        .iter()
        .any(|message| message.content.contains("Moonlit dancer with a careful public mask.")));
    assert_eq!(response.assistant_message.text, "Emphasize the contrast between poise and hunger.");
}

/// Checks that assistant chat uses loaded document snapshot before saved content.
#[test]
fn assistant_chat_uses_loaded_document_snapshot_before_saved_content() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Assistant Unsaved").expect("create");
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "Saved version only.",
    )
    .expect("save document");

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        selection_attachment: None,
        creative: None,
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Which version can you see?".to_string(),
        model_profile_id: None,
        sampling_mode: None,
        conversation_turns: Vec::new(),
        model_response: Some(r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"I can see the unsaved version.","proposed_actions":[],"metadata":{},"warnings":[],"errors":[]}"#.to_string()),
        model_responses: Vec::new(),
        loaded_document: Some(AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Unsaved Chapter Title".to_string(),
            content: "Unsaved editor version with new details.".to_string(),
            word_count: 6,
            scene_count: 0,
        }),
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let prompt = response
        .prepared_request
        .messages
        .iter()
        .map(|message| message.content.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(prompt.contains("Unsaved editor version with new details."));
    assert!(prompt.contains("Unsaved Chapter Title"));
    assert!(!prompt.contains("Saved version only."));
}

/// Checks that assistant chat uses loaded open version for pinned world entry context.
#[test]
fn assistant_chat_uses_loaded_open_version_for_pinned_world_entry_context() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Assistant Pinned Open").expect("create");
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
        category_id: category.id,
        name: "Lyra".to_string(),
        status: "draft".to_string(),
        summary: "Saved pinned summary only.".to_string(),
    })
    .expect("entry")
    .entry;
    set_context_entry_pin(SetContextEntryPinRequest {
        project_path: project.path.clone(),
        entry_id: entry.id.clone(),
        pinned: true,
    })
    .expect("pin");
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "Active chapter asks about pinned context.",
    )
    .expect("save document");

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        selection_attachment: None,
        creative: None,
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "What should I remember?".to_string(),
        model_profile_id: None,
        sampling_mode: None,
        conversation_turns: Vec::new(),
        model_response: Some(r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"Use the open pinned entry.","proposed_actions":[],"metadata":{},"warnings":[],"errors":[]}"#.to_string()),
        model_responses: Vec::new(),
        loaded_document: None,
        loaded_context_documents: vec![AssistantLoadedDocument {
            story_id: "world-entry".to_string(),
            document_id: entry.id,
            title: "Lyra".to_string(),
            content: "Unsaved pinned world-entry document details.".to_string(),
            word_count: 5,
            scene_count: 0,
        }],
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let prompt = response
        .prepared_request
        .messages
        .iter()
        .map(|message| message.content.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(prompt.contains("Unsaved pinned world-entry document details."));
    assert!(prompt.contains("using open editor version"));
    assert!(!prompt.contains("Saved pinned summary only."));
}

/// Checks that assistant chat uses loaded open version for requested context document.
#[test]
fn assistant_chat_uses_loaded_open_version_for_requested_context_document() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Assistant Requested Open")
        .expect("create");
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "Active chapter content.",
    )
    .expect("save active document");
    let requested = create_chapter(CreateChapterRequest {
        project_path: project.path.clone(),
        story_id: Some("story-main".to_string()),
        title: "Reference Chapter".to_string(),
        kind: "chapter".to_string(),
        status: "draft".to_string(),
    })
    .expect("create requested chapter")
    .document;
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        &requested.id,
        "Saved requested context only.",
    )
    .expect("save requested document");

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        selection_attachment: None,
        creative: None,
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Read the reference chapter too.".to_string(),
        model_profile_id: None,
        sampling_mode: None,
        conversation_turns: Vec::new(),
        model_response: Some(r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"Used requested context.","proposed_actions":[],"metadata":{},"warnings":[],"errors":[]}"#.to_string()),
        model_responses: Vec::new(),
        loaded_document: None,
        loaded_context_documents: vec![AssistantLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: requested.id.clone(),
            title: "Reference Chapter".to_string(),
            content: "Unsaved requested context document details.".to_string(),
            word_count: 5,
            scene_count: 0,
        }],
        context_documents: vec![AssistantContextDocumentRequest {
            story_id: "story-main".to_string(),
            document_id: requested.id,
            source: Some("requested".to_string()),
            reason: Some("Model requested this document for context".to_string()),
            priority: Some(6),
        }],
    }))
    .expect("assistant response");

    let prompt = response
        .prepared_request
        .messages
        .iter()
        .map(|message| message.content.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(prompt.contains("Unsaved requested context document details."));
    assert!(prompt.contains("Model requested this document for context"));
    assert!(!prompt.contains("Saved requested context only."));
    assert!(response
        .prepared_request
        .context_candidates
        .iter()
        .any(|candidate| candidate.item_type == "document" && candidate.source == "requested"));
}

/// Checks that assistant chat uses blank loaded open version for requested world entry.
#[test]
fn assistant_chat_uses_blank_loaded_open_version_for_requested_world_entry() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Assistant Blank Open").expect("create");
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
        name: "Yuzuki Akiyama".to_string(),
        status: "draft".to_string(),
        summary: "Saved summary says Yuzuki is a cat ballerina.".to_string(),
    })
    .expect("entry")
    .entry;
    update_world_entry(UpdateWorldEntryRequest {
        project_path: project.path.clone(),
        entry_id: entry.id.clone(),
        category_id: category.id,
        name: entry.name.clone(),
        aliases: Vec::new(),
        status: "draft".to_string(),
        summary: entry.summary,
        notes: "Saved notes say Yuzuki has elegant ballet details.".to_string(),
        facts: Vec::new(),
    })
    .expect("notes");
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "The chapter asks about Yuzuki.",
    )
    .expect("save active document");

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        selection_attachment: None,
        creative: None,
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "What do we know about Yuzuki?".to_string(),
        model_profile_id: None,
        sampling_mode: None,
        conversation_turns: Vec::new(),
        model_response: Some(r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"The open entry is blank.","proposed_actions":[],"metadata":{},"warnings":[],"errors":[]}"#.to_string()),
        model_responses: Vec::new(),
        loaded_document: None,
        loaded_context_documents: vec![AssistantLoadedDocument {
            story_id: "world-entry".to_string(),
            document_id: entry.id.clone(),
            title: "Yuzuki Akiyama".to_string(),
            content: String::new(),
            word_count: 0,
            scene_count: 0,
        }],
        context_documents: vec![AssistantContextDocumentRequest {
            story_id: "world-entry".to_string(),
            document_id: entry.id,
            source: Some("requested".to_string()),
            reason: Some("Need the opened Yuzuki entry".to_string()),
            priority: Some(4),
        }],
    }))
    .expect("assistant response");

    let prompt = response
        .prepared_request
        .messages
        .iter()
        .map(|message| message.content.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(prompt.contains("[Open editor version is blank.]"));
    assert!(prompt.contains("using open editor version"));
    assert!(!prompt.contains("Saved summary says Yuzuki is a cat ballerina."));
    assert!(!prompt.contains("Saved notes say Yuzuki has elegant ballet details."));
}

/// Checks that assistant chat allows model to request more documents across multiple passes.
#[test]
fn assistant_chat_allows_model_to_request_more_documents_across_multiple_passes() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Assistant Multi Step").expect("create");
    let category = create_world_category(CreateWorldCategoryRequest {
        project_path: project.path.clone(),
        name: "Character".to_string(),
        plural_name: Some("Characters".to_string()),
        icon_key: "user".to_string(),
        accent_color: "#d8a76f".to_string(),
    })
    .expect("category")
    .category;
    let yuzuki = create_world_entry(CreateWorldEntryRequest {
        project_path: project.path.clone(),
        category_id: category.id.clone(),
        name: "Yuzuki Akiyama".to_string(),
        status: "draft".to_string(),
        summary: "Pinned reference.".to_string(),
    })
    .expect("yuzuki")
    .entry;
    let sayuri = create_world_entry(CreateWorldEntryRequest {
        project_path: project.path.clone(),
        category_id: category.id.clone(),
        name: "Sayuri Kuroda".to_string(),
        status: "draft".to_string(),
        summary: String::new(),
    })
    .expect("sayuri")
    .entry;
    let aiko = create_world_entry(CreateWorldEntryRequest {
        project_path: project.path.clone(),
        category_id: category.id.clone(),
        name: "Aiko Takahashi".to_string(),
        status: "draft".to_string(),
        summary: String::new(),
    })
    .expect("aiko")
    .entry;
    set_context_entry_pin(SetContextEntryPinRequest {
        project_path: project.path.clone(),
        entry_id: yuzuki.id.clone(),
        pinned: true,
    })
    .expect("pin");
    update_world_entry(UpdateWorldEntryRequest {
        project_path: project.path.clone(),
        entry_id: sayuri.id.clone(),
        category_id: category.id.clone(),
        name: sayuri.name.clone(),
        aliases: Vec::new(),
        status: "draft".to_string(),
        summary: String::new(),
        notes: "Sayuri is the protective vampire guardian.".to_string(),
        facts: Vec::new(),
    })
    .expect("sayuri notes");
    update_world_entry(UpdateWorldEntryRequest {
        project_path: project.path.clone(),
        entry_id: aiko.id.clone(),
        category_id: category.id,
        name: aiko.name.clone(),
        aliases: Vec::new(),
        status: "draft".to_string(),
        summary: String::new(),
        notes: "Aiko is the rival choreographer with a silver fan.".to_string(),
        facts: Vec::new(),
    })
    .expect("aiko notes");
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "The active chapter does not identify either character.",
    )
    .expect("save active document");

    let first_response = format!(
        r#"{{"workflow":"assistant_chat","status":"success","user_visible_text":"I need Sayuri's entry first.","proposed_actions":[{{"action_type":"request_context_documents","document_paths":["world-entry/{}"],"reason":"Question asks about Sayuri."}}],"metadata":{{}},"warnings":[],"errors":[]}}"#,
        sayuri.id
    );
    let second_response = format!(
        r#"{{"workflow":"assistant_chat","status":"success","user_visible_text":"I need Aiko's entry too.","proposed_actions":[{{"action_type":"request_context_documents","documents":[{{"story_id":"world-entry","document_id":"{}","reason":"Question asks about Aiko."}}]}}],"metadata":{{}},"warnings":[],"errors":[]}}"#,
        aiko.id
    );
    let final_response = r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"Sayuri guards Yuzuki; Aiko is the rival choreographer.","proposed_actions":[],"metadata":{},"warnings":[],"errors":[]}"#.to_string();

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        selection_attachment: None,
        creative: None,
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Who are Sayuri and Aiko?".to_string(),
        model_profile_id: None,
        sampling_mode: None,
        conversation_turns: Vec::new(),
        model_response: None,
        model_responses: vec![first_response, second_response, final_response],
        loaded_document: None,
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let prompt = response
        .prepared_request
        .messages
        .iter()
        .map(|message| message.content.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(
        response.assistant_message.text,
        "Sayuri guards Yuzuki; Aiko is the rival choreographer."
    );
    assert!(prompt.contains("Available project documents:"));
    assert!(prompt.contains(&format!("world-entry/{}", sayuri.id)));
    assert!(prompt.contains(&format!("world-entry/{}", aiko.id)));
    assert!(prompt.contains("Sayuri is the protective vampire guardian."));
    assert!(prompt.contains("Aiko is the rival choreographer with a silver fan."));
    assert!(response.prepared_request.context_candidates.iter().any(|candidate| {
        candidate.title == "Yuzuki Akiyama"
            && candidate.source == "pinned"
            && candidate.inclusion == "guaranteed"
    }));
    assert!(response.prepared_request.context_candidates.iter().any(|candidate| {
        candidate.title == "Sayuri Kuroda" && candidate.source == "requested"
    }));
    assert!(response
        .prepared_request
        .context_candidates
        .iter()
        .any(|candidate| candidate.title == "Aiko Takahashi" && candidate.source == "requested"));
    assert!(response.prepared_request.document_catalog.iter().any(|document| {
        document.title == "Sayuri Kuroda"
            && document.story_id == "world-entry"
            && document.document_id == sayuri.id
    }));
}

/// Checks that assistant chat allows model to request story documents from catalog.
#[test]
fn assistant_chat_allows_model_to_request_story_documents_from_catalog() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Assistant Story Docs").expect("create");
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "The active chapter mentions a missing bridge and an unresolved omen.",
    )
    .expect("save active document");
    let bridge_chapter = create_chapter(CreateChapterRequest {
        project_path: project.path.clone(),
        story_id: Some("story-main".to_string()),
        title: "Bridge Memory".to_string(),
        kind: "chapter".to_string(),
        status: "draft".to_string(),
    })
    .expect("bridge chapter")
    .document;
    let omen_chapter = create_chapter(CreateChapterRequest {
        project_path: project.path.clone(),
        story_id: Some("story-main".to_string()),
        title: "Omen Ledger".to_string(),
        kind: "chapter".to_string(),
        status: "draft".to_string(),
    })
    .expect("omen chapter")
    .document;
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        &bridge_chapter.id,
        "The bridge memory says Mara burned the west rope before dawn.",
    )
    .expect("save bridge");
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        &omen_chapter.id,
        "The omen ledger says the seventh bell means a flood is coming.",
    )
    .expect("save omen");

    let first_response = format!(
        r#"{{"workflow":"assistant_chat","status":"success","user_visible_text":"I need the related story documents.","proposed_actions":[{{"action_type":"request_context_documents","document_id":"manuscript/story-main/{}","reason":"Bridge reference needed."}},{{"action_type":"request_context_documents","document_id":"manuscript/story-main/{}","reason":"Omen reference needed."}}],"metadata":{{}},"warnings":[],"errors":[]}}"#,
        bridge_chapter.id, omen_chapter.id
    );
    let final_response = r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"The bridge was sabotaged before dawn, and the seventh bell warns of a flood.","proposed_actions":[],"metadata":{},"warnings":[],"errors":[]}"#.to_string();

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        selection_attachment: None,
        creative: None,
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "What do the bridge and omen references mean?".to_string(),
        model_profile_id: None,
        sampling_mode: None,
        conversation_turns: Vec::new(),
        model_response: None,
        model_responses: vec![first_response, final_response],
        loaded_document: None,
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
    }))
    .expect("assistant response");

    let prompt = response
        .prepared_request
        .messages
        .iter()
        .map(|message| message.content.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(prompt.contains("story-main/"));
    assert!(prompt.contains("Bridge Memory"));
    assert!(prompt.contains("Omen Ledger"));
    assert!(prompt.contains("Mara burned the west rope before dawn."));
    assert!(prompt.contains("the seventh bell means a flood is coming."));
    assert_eq!(response.retrieval_steps.len(), 1);
    assert_eq!(response.retrieval_steps[0].requested_documents.len(), 2);
    assert!(response.retrieval_steps[0]
        .requested_documents
        .iter()
        .all(|document| document.document_type == "manuscript" && document.resolution == "added"));
    assert!(response
        .prepared_request
        .context_candidates
        .iter()
        .any(|candidate| candidate.title == "Bridge Memory" && candidate.source == "requested"));
    assert!(response
        .prepared_request
        .context_candidates
        .iter()
        .any(|candidate| candidate.title == "Omen Ledger" && candidate.source == "requested"));
}

/// Checks that assistant chat reads unopened pinned context document from disk.
#[test]
fn assistant_chat_reads_unopened_pinned_context_document_from_disk() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Assistant Pinned Disk").expect("create");
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        "chapter-1",
        "Active chapter content.",
    )
    .expect("save active document");
    let pinned = create_chapter(CreateChapterRequest {
        project_path: project.path.clone(),
        story_id: Some("story-main".to_string()),
        title: "Pinned Reference".to_string(),
        kind: "chapter".to_string(),
        status: "draft".to_string(),
    })
    .expect("create pinned chapter")
    .document;
    project_lifecycle::save_document(
        &project.path,
        "story-main",
        &pinned.id,
        "Saved pinned context from disk.",
    )
    .expect("save pinned document");

    let response = tauri::async_runtime::block_on(ask_assistant_chat(AssistantChatRequest {
        selection_attachment: None,
        creative: None,
        project_path: project.path,
        story_id: Some("story-main".to_string()),
        document_id: Some("chapter-1".to_string()),
        question: "Use pinned context.".to_string(),
        model_profile_id: None,
        sampling_mode: None,
        conversation_turns: Vec::new(),
        model_response: Some(r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"Used pinned document.","proposed_actions":[],"metadata":{},"warnings":[],"errors":[]}"#.to_string()),
        model_responses: Vec::new(),
        loaded_document: None,
        loaded_context_documents: Vec::new(),
        context_documents: vec![AssistantContextDocumentRequest {
            story_id: "story-main".to_string(),
            document_id: pinned.id,
            source: Some("pinned".to_string()),
            reason: Some("Pinned document".to_string()),
            priority: Some(0),
        }],
    }))
    .expect("assistant response");

    let prompt = response
        .prepared_request
        .messages
        .iter()
        .map(|message| message.content.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(prompt.contains("Saved pinned context from disk."));
    assert!(response.prepared_request.context_candidates.iter().any(|candidate| {
        candidate.item_type == "document"
            && candidate.source == "pinned"
            && candidate.inclusion == "guaranteed"
    }));
}
