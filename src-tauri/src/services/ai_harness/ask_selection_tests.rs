//! Synthetic raw drafts exercise the exact projection used by both preview and dispatch.
use super::*;
use crate::services::project_store::project_lifecycle::{create_project, read_workspace};

const BODY: &str = "Bell rang.\r\n***\r\n🔔 Bell rang. She turned.\r\n***\r\nThe seal is violet.";

/// Place the selected repeated sentence in the second scene after a surrogate pair and CRLF.
fn fixture() -> (ProjectWorkspace, Value) {
    let tmp = tempfile::tempdir().unwrap();
    let project = create_project(tmp.path(), "Ask about selection").unwrap();
    let workspace = read_workspace(&project.path).unwrap();
    let start = BODY[..BODY.rfind("Bell").unwrap()].encode_utf16().count();
    let request = json!({
        "story_id":"story-main","document_id":"chapter-1","question":"How does this sound?",
        "loaded_document":{"story_id":"story-main","document_id":"chapter-1","content":BODY,
            "title":"Draft","word_count":300,"scene_count":3},
        "selection_attachment":{"project_id":workspace.project_id,"story_id":"story-main",
            "document_id":"chapter-1","generation":7,"start":start,"end":start+10,"text":"Bell rang."},
        "conversation_turns":[{"role":"user","text":"hidden discussion"}],
        "loaded_context_documents":[{"content":"unrelated draft"}],
        "creative":{"action":"revise","focus":"plot","reuse":{"label":"Idea","text":"hidden idea"}}
    });
    (workspace, request)
}

/// Never make an omitted scope broader than the exact text under review.
#[test]
fn projected_document_has_no_history_no_reuse_and_no_other_scene() {
    let (ws, mut request) = fixture();
    let approved = freeze(&ws, &Scope::default(), &mut request, "story-main", "chapter-1").unwrap();
    assert!(
        approved.blockers.is_empty() && approved.catalog.is_empty() && approved.world.is_empty()
    );
    assert_eq!(approved.evidence.selection.unwrap().excerpt, "Bell rang.");
    assert_eq!(request["loaded_document"]["content"], "Bell rang.");
    assert_eq!(request["loaded_document"]["word_count"], 2);
    assert_eq!(request["creative"]["action"], "ask");
    assert_eq!(request["question"], "How does this sound?");
    for private in ["hidden", "unrelated", "violet", "She turned"] {
        assert!(!request.to_string().contains(private));
    }
}

/// A duplicated phrase never redirects the excerpt. Cross-scene selections need a new decision.
#[test]
fn scene_or_chapter_requires_an_explicit_choice() {
    let (ws, request) = fixture();
    for (mode, allowed) in [("scene", "🔔 Bell rang. She turned."), ("chapter", BODY)] {
        let mut input = request.clone();
        input["selection_attachment"]["scope"] = json!(mode);
        let projected =
            freeze(&ws, &Scope::default(), &mut input, "story-main", "chapter-1").unwrap();
        assert_eq!(projected.evidence.selection.unwrap().excerpt, allowed);
        assert_eq!(input["loaded_document"]["content"], allowed);
    }
    let mut crossing = request.clone();
    crossing["selection_attachment"]["start"] = json!(0);
    crossing["selection_attachment"]["text"] = json!(&BODY[..BODY.rfind("Bell").unwrap() + 10]);
    crossing["selection_attachment"]["scope"] = json!("scene");
    let projected =
        freeze(&ws, &Scope::default(), &mut crossing, "story-main", "chapter-1").unwrap();
    assert!(projected.evidence.selection.unwrap().needs_choice);
    assert!(!projected.blockers.is_empty());
    assert!(!crossing.to_string().contains("violet"));
}

/// Replacing even one selected character, changing owner or splitting an emoji fails closed.
#[test]
fn rejects_stale_ranges_wrong_owner_invalid_boundaries_and_excluded_pins() {
    let (ws, request) = fixture();
    for field in ["project_id", "story_id", "document_id", "text"] {
        let mut input = request.clone();
        input["selection_attachment"][field] = json!("elsewhere");
        assert!(freeze(&ws, &Scope::default(), &mut input, "story-main", "chapter-1").is_err());
    }
    let mut changed = request.clone();
    changed["loaded_document"]["content"] = json!("Bell rang.");
    assert!(freeze(&ws, &Scope::default(), &mut changed, "story-main", "chapter-1").is_err());
    let mut split = request.clone();
    let middle = BODY[..BODY.find('🔔').unwrap()].encode_utf16().count() + 1;
    split["selection_attachment"]["start"] = json!(middle);
    assert!(freeze(&ws, &Scope::default(), &mut split, "story-main", "chapter-1").is_err());
    let mut pinned = request.clone();
    pinned["context_documents"] =
        json!([{"source":"pinned","story_id":"world-entry","document_id":"other"}]);
    assert!(!freeze(&ws, &Scope::default(), &mut pinned, "story-main", "chapter-1")
        .unwrap()
        .blockers
        .is_empty());
}
