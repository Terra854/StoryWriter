//! Offline checks for explicit creative actions. The same synthetic provider tries to
//! stage a valid replacement in every mode so only routing can distinguish outcomes.
use serde_json::json;
use storytelling_ai_canvas_lib::{
    models::ai_harness_assistant_chat::AssistantChatRequest,
    services::{ai_harness::assistant_chat::ask_assistant_chat, project_store::project_lifecycle},
};

/// One reply only, so a repair or unsolicited second model pass would exhaust the fixture.
fn request(parent: &std::path::Path, action: &str) -> AssistantChatRequest {
    let project = project_lifecycle::create_project(parent, action).unwrap();
    project_lifecycle::save_document(&project.path, "story-main", "chapter-1", "The bell rang.")
        .unwrap();
    let reply = json!({
        "workflow":"assistant_chat","status":"success","user_visible_text":"Consider the cost.",
        "proposed_actions":[{"action_type":"stage_manuscript_text","target_range":{"start":9,"end":13},
            "original_text":"rang","replacement_text":"tolled","review_mode":"replace"}],
        "metadata":{"spoofed_fact":true,"alternatives":[
            {"title":"Wait","idea":"Stay inside","tradeoff":"Lose time","action":"apply"},
            {"title":"Leave","idea":"Take the road","tradeoff":"Risk exposure"}]},
        "warnings":[],"errors":[]
    });
    serde_json::from_value(json!({
        "project_path":project.path,"story_id":"story-main","document_id":"chapter-1",
        "question":"Rewrite the entire chapter to change the ending.",
        "sampling_mode":"drafting","creative":{"action":action,"focus":"plot",
            "reuse":{"label":"Option 1","text":"ONLY THIS EARLIER TEXT"}},
        "conversation_turns":[{"role":"user","text":"PRIVATE OLD TURN"}],
        "model_responses":[reply.to_string()]
    }))
    .unwrap()
}

/// Aggressive edit wording and a model-supplied action cannot override explicit read-only intent.
#[test]
fn advice_and_exploration_are_single_pass_and_provisional() {
    let parent = tempfile::tempdir().unwrap();
    for action in ["ask", "explore"] {
        let input = request(parent.path(), action);
        let response = tauri::async_runtime::block_on(ask_assistant_chat(input)).unwrap();
        assert!(response.staged_edit.is_none());
        assert!(response.decomposed_rewrite.is_none());
        assert!(response.retrieval_steps.is_empty());
        assert!(response.parsed_response.proposed_actions.is_empty());
        let metadata = response.parsed_response.metadata;
        assert!(metadata.get("spoofed_fact").is_none());
        if action == "explore" {
            assert_eq!(metadata["alternatives"][1]["title"], "Leave");
            assert!(metadata["alternatives"][0].get("action").is_none());
        } else {
            assert!(metadata.get("alternatives").is_none());
        }
        let prompt = serde_json::to_string(&response.prepared_request.messages).unwrap();
        assert!(prompt.contains("ONLY THIS EARLIER TEXT"));
        assert!(prompt.contains("causal consequences"));
        assert!(!prompt.contains("PRIVATE OLD TURN"));
    }
}

/// Revision remains subject to the same staged diff review as legacy editing.
#[test]
fn revision_without_edit_keyword_stages_for_review() {
    let parent = tempfile::tempdir().unwrap();
    let mut input = request(parent.path(), "revise");
    input.question = "A deeper bell sound.".into();
    let response = tauri::async_runtime::block_on(ask_assistant_chat(input)).unwrap();
    assert_eq!(response.staged_edit.unwrap().replacement_text, "tolled");
}

/// The byte cap must also apply to direct native callers and multibyte text.
#[test]
fn oversized_reuse_is_rejected_before_inference() {
    let parent = tempfile::tempdir().unwrap();
    let mut input = request(parent.path(), "ask");
    input.creative.as_mut().unwrap().reuse.as_mut().unwrap().text = "界".repeat(4001);
    let error = tauri::async_runtime::block_on(ask_assistant_chat(input)).unwrap_err();
    assert!(error.contains("shorter"));
}
