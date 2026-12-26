//! Regression coverage for the token allowances used by previews and final sends.
use storytelling_ai_canvas_lib::{
    models::{
        ai_harness_assistant_chat::AssistantModelMessage, context::OutputClass,
        context_pin_context_entries::ContextEntryCandidate,
    },
    services::ai_harness::budget::{estimate_messages, pack_candidates, plan_budget, trim_history},
};

/// Exercise both sides of every minimum at a window whose margin rounds up.
#[test]
fn exact_fit_and_shortfall_by_output_purpose() {
    for (class, minimum) in [
        (OutputClass::Probe, 64),
        (OutputClass::Chat, 256),
        (OutputClass::Selection, 512),
        (OutputClass::Analysis, 512),
        (OutputClass::Prose, 1024),
    ] {
        let input = 4096 - 205 - minimum;
        let exact = plan_budget(4096, input, class, Some(usize::MAX));
        assert_eq!(
            (exact.margin, exact.minimum, exact.granted, exact.shortfall),
            (205, minimum, minimum, 0)
        );
        let over = plan_budget(4096, input + 1, class, None);
        assert_eq!((over.granted, over.shortfall), (0, 1));
        let capped = plan_budget(4096, 1, class, Some(minimum - 1));
        assert_eq!((capped.granted, capped.shortfall), (0, 1));
    }
    assert_eq!(plan_budget(128, 1251, OutputClass::Chat, None).shortfall, 1443);
    assert_eq!(plan_budget(128, 1, OutputClass::Probe, None).shortfall, 1);
    assert!(plan_budget(4096, usize::MAX, OutputClass::Probe, None).require_fit().is_err());
    assert!(plan_budget(0, 1, OutputClass::Probe, None).require_fit().is_err());
}

/// Make a controlled candidate without requiring a real project or profile.
fn candidate(id: &str, source: &str, content: &str) -> ContextEntryCandidate {
    ContextEntryCandidate {
        item_type: "document".into(),
        id: id.into(),
        title: id.into(),
        content: content.into(),
        priority: if source == "pinned" { 0 } else { 5 },
        inclusion: if source == "pinned" { "guaranteed" } else { "selected" }.into(),
        source: source.into(),
        reason: "operator selection".into(),
    }
}

/// A required pin is never evicted, duplicated, or silently replaced by a stale saved version.
#[test]
fn pins_and_open_blank_are_preserved_and_overflow_is_visible() {
    let blank = candidate("blank", "pinned", "[Open editor version is blank.]");
    let huge = candidate("huge", "pinned", &"🦀".repeat(1200));
    let extra = candidate("optional", "automatic", "low priority");
    let (plan, selected) = pack_candidates(
        "doc",
        "assistant_chat",
        110,
        &[blank.clone(), blank.clone(), extra, huge.clone()],
        4096,
        OutputClass::Chat,
    );
    assert_eq!(selected, [blank, huge]);
    assert_eq!(plan.excluded.len(), 1);
    assert!(plan.excluded[0].reason.contains("budget"));
    let budget = plan.budget.unwrap();
    assert!(budget.shortfall > 0);
    assert!(budget.require_fit().unwrap_err().contains("budget_exceeded"));
}

/// Preserve both ends of a conversation while removing older turns for a repair.
#[test]
fn utf8_framing_history_and_repairs_are_recounted() {
    let message = |role: &str, content: &str| AssistantModelMessage {
        role: role.into(),
        content: content.into(),
    };
    let mut messages = vec![
        message("system", "Fixed"),
        message("user", &"past ".repeat(900)),
        message("assistant", "↻"),
        message("user", "🪶 now"),
    ];
    assert!(estimate_messages(&messages).unwrap() > 4500);
    assert_eq!(trim_history(&mut messages, 4096, OutputClass::Chat, Some(512)), 2);
    assert_eq!(
        messages.iter().map(|m| m.content.as_str()).collect::<Vec<_>>(),
        ["Fixed", "🪶 now"]
    );
    let short = estimate_messages(&messages).unwrap();
    assert!(short > "Fixed🪶 now".len());
    messages.last_mut().unwrap().content.push_str(&"修".repeat(1400));
    let repaired = estimate_messages(&messages).unwrap();
    assert_eq!(repaired - short, 4200);
    assert!(plan_budget(4096, repaired, OutputClass::Chat, Some(512)).require_fit().is_err());
}
