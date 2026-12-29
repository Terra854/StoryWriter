//! Exercise ordered search through real saved chapters and a deterministic local encoder.
use super::memory::{semantic_search, validate_story_evidence};
use crate::models::search_result::{StoryMemoryRequest, ValidateStoryEvidenceRequest};
use crate::services::{
    document_store::{scene_history::review, scenes::Chapter},
    project_store::project_lifecycle::{create_project, save_document},
};
use serde_json::json;
use std::path::Path;

/// Two matching scenes flank an ineligible flash-forward. Neither its existence nor its
/// size should affect scoring, but both later offsets must refer to the original file.
#[test]
fn ordered_semantic_pages_preserve_offsets_without_scoring_future_text() {
    let parent = tempfile::tempdir().unwrap();
    let project = create_project(parent.path(), "Archive").unwrap();
    let body = "🌊 First ferry.\r\n\r\n***\r\n\r\nHidden ferry.\r\n\r\n***\r\n\r\nSecond ferry.";
    save_document(&project.path, "story-main", "chapter-1", body).unwrap();
    let root = Path::new(&project.path);
    for (index, order) in [1, 9, 2].into_iter().enumerate() {
        let version = Chapter::load(root, "story-main", "chapter-1").unwrap().version();
        let change = json!({"project":project.id,"story":"story-main","guards":[{"id":"chapter-1","version":version}],
            "action":{"kind":"plan","index":index,"plan":{"year":5,"time_order":order}}});
        let preview = review(root, &change, None).unwrap();
        review(root, &change, preview["token"].as_str()).unwrap();
    }
    let mut request: StoryMemoryRequest = serde_json::from_value(json!({
        "project_path":project.path,"query":"boat","page_size":1,"strict_scene":true,"semantic":true,
        "temporal":{"mode":"scene","cutoff":5,"cutoff_order":2},
        "filters":{"story_ids":["story-main"],"content_types":[],"statuses":[],"category_ids":[]}
    })).unwrap();
    let encode = |text: &str| {
        assert!(!text.contains("Hidden"));
        vec![1.0, 0.0]
    };
    let mut seen = Vec::new();
    for page in [1, 2] {
        request.page = page;
        let result = semantic_search(&request, &|| Ok(()), &encode).unwrap();
        assert_eq!(result.total, 2);
        let hit = &result.results[0];
        assert!(!serde_json::to_string(hit).unwrap().contains("Hidden"));
        let offset = body.find(&hit.anchor.quote).unwrap();
        assert_eq!(hit.anchor.start, body[..offset].encode_utf16().count());
        seen.push(hit.anchor.clone());
    }
    assert_ne!(seen[0].start, seen[1].start);
    let check = validate_story_evidence(ValidateStoryEvidenceRequest {
        project_path: project.path.clone(),
        anchors: seen,
        ..Default::default()
    })
    .unwrap();
    assert!(check.results.iter().all(|r| r.status == "current"));
    request.temporal.as_mut().unwrap().cutoff_order = Some(1);
    request.page = 1;
    let narrower = semantic_search(&request, &|| Ok(()), &encode).unwrap();
    assert_eq!(narrower.total, 1);
    assert!(narrower.results[0].snippet.contains("First"));
}
