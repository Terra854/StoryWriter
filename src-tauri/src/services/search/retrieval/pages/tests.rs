//! Exercise the native rank boundary with synthetic, already-authorized fields and no model files.
use super::*;
use crate::models::story_memory::{ScenePolicy, SourceKey};
use std::cell::Cell;

/// Different scenes in one chapter deliberately share the same owner and field name.
fn scene(text: &str) -> RankedSource {
    RankedSource {
        saved_root: Some(Arc::new("local-fixture".into())),
        source: SourceKey {
            project_id: "fixture".into(),
            kind: "manuscript".into(),
            story_id: Some("story".into()),
            document_id: "chapter".into(),
        },
        field: "body".into(),
        title: "Opening".into(),
        story_name: None,
        aliases: vec![],
        text: text.into(),
    }
}

/// The ranked snapshot is scoped to the whole permission and chronology decision, even
/// when two policies happen to give access to identical excerpts right now.
#[test]
fn digest_covers_ordered_owners_text_intent_and_policy_but_not_page() {
    let fields = [scene("First."), scene("Other.")];
    let request = StoryMemoryRequest {
        query: "road".into(),
        temporal: Some(ScenePolicy {
            mode: "scene".into(),
            cutoff: Some(12),
            ..Default::default()
        }),
        ..Default::default()
    };
    let key =
        |s: &[RankedSource], q: &StoryMemoryRequest| snapshot(s, q, &[1.0], &|| Ok(())).unwrap();
    let original = key(&fields, &request);
    assert!(original.is_some());
    let mut page = request.clone();
    page.page = 9;
    page.page_size = 200;
    assert_eq!(original, key(&fields, &page));
    assert_ne!(original, snapshot(&fields, &request, &[0.5], &|| Ok(())).unwrap());
    for change in 0..7 {
        let mut altered = request.clone();
        match change {
            0 => altered.allowed_sources = Some(vec![fields[0].source.clone()]),
            1 => altered.filters.statuses.push("draft".into()),
            2 => altered.query = "street".into(),
            3 => altered.current_story_id = Some("story".into()),
            4 => altered.strict_scene = true,
            5 => altered.temporal.as_mut().unwrap().cutoff_order = Some(3),
            _ => altered.temporal.as_mut().unwrap().viewpoint_id = Some("witness".into()),
        }
        assert_ne!(original, key(&fields, &altered));
    }
    for change in 0..6 {
        let mut altered = fields.clone();
        match change {
            0 => altered.swap(0, 1),
            1 => altered[1].text = "Third.".into(),
            2 => altered[0].source.project_id = "replacement".into(),
            3 => altered[0].saved_root = Some(Arc::new("other-root".into())),
            4 => altered[1].field = "summary".into(),
            _ => altered[0].title = "Renamed".into(),
        }
        assert_ne!(original, key(&altered, &request));
    }
    let mut draft = fields;
    draft[1].saved_root = None;
    assert!(key(&draft, &request).is_none());
}

/// A cache hit must avoid passage segmentation and rescoring. Even the hit path can be
/// interrupted during full-field validation or before returning a numeric prefix.
#[test]
fn unchanged_pages_reuse_rankings_and_cancel_during_validation() {
    let text = "A blue river. ".repeat(6000);
    let fields = [scene(&text)];
    let request = StoryMemoryRequest { query: "water".into(), ..Default::default() };
    let checks = Cell::new(0);
    let run = |limit: usize| {
        checks.set(0);
        let check = || {
            checks.set(checks.get() + 1);
            if checks.get() == limit {
                Err("cancelled".into())
            } else {
                Ok(())
            }
        };
        semantic_page(&fields, &request, &|_| vec![1.0], &check, &mut SearchCoverage::default(), 40)
    };
    assert!(matches!(run(6),Err(e) if e=="cancelled"));
    let (first, total) = run(usize::MAX).unwrap();
    assert_eq!(total, 6000);
    assert!(checks.get() > 6000);
    let (warm, again) = run(usize::MAX).unwrap();
    assert_eq!(again, total);
    assert!(Arc::ptr_eq(&first, &warm));
    let last = checks.get();
    assert!(last < 50);
    assert!(matches!(run(last),Err(e) if e=="cancelled"));
}

/// Exercise the actual per-query and aggregate row limits in a store local to this test.
#[test]
fn ranking_boundaries_and_shorter_concurrent_prefixes() {
    let mut store = Rankings::default();
    let (mut one, _) = semantic_candidates(
        &[scene("A standalone example.")],
        &[1.0],
        None,
        usize::MAX,
        &|_| vec![1.0],
        &|| Ok(()),
        &mut SearchCoverage::default(),
        1,
        None,
    )
    .unwrap();
    let row = one.remove(0);
    let entry = |tag: u8, count: usize| Ranking {
        key: [tag; 32],
        rows: Arc::new(vec![row.clone(); count]),
        total: MAX_ROWS + 1,
        evaluated: MAX_ROWS + 1,
    };
    for i in 0..=MAX_QUERIES {
        store.insert(entry(i as u8, 1));
    }
    assert_eq!(store.0.len(), MAX_QUERIES);
    assert!(store.find(&[0; 32], 1).is_none());
    store.insert(entry(30, MAX_ROWS));
    assert_eq!(store.0.len(), 1);
    store.insert(entry(30, 32));
    assert!(store.find(&[30; 32], MAX_ROWS).is_some());
    assert!(store.find(&[30; 32], MAX_ROWS + 1).is_none());
    store.insert(entry(31, MAX_ROWS + 1));
    assert_eq!(store.0.len(), 1);
    assert!(store.find(&[31; 32], 1).is_none());
}
