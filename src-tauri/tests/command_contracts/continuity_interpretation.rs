//! Replay confident accusations against compatible and incompatible facts through both routes.
use super::{json, project_lifecycle, reply, review_with};

/// A genuine conflict should survive. Unsupported reasoning must not survive in either
/// the public issue or its reconstructed action, even when the provider offered a diff.
fn compare(root: &str, text: &str, earlier: &str, current: &str, high: bool) {
    project_lifecycle::save_document(root, "story-main", "chapter-1", text).unwrap();
    for sections in [false, true] {
        let action = json!({
            "action_type":"create_continuity_issue","claim_kind":"internal_contradiction",
            "message":"These accounts are impossible.","severity":"High","current_fact":current,
            "evidence":[{"section_id":"CURRENT","quote":current},
                {"section_id":if sections {"section-1"} else {"manuscript"},"quote":earlier}],
            "suggested_action":"Change this account.",
            "suggested_edit":{"original_text":current,"replacement_text":"A different account."}
        });
        let mut replies = vec![];
        if sections {
            replies.push(reply(json!([]), json!([earlier])));
        }
        replies.push(reply(json!([action]), json!([])));
        let (result, bodies) = review_with(root, "story-main", sections, replies);
        assert_eq!(bodies.len(), 1 + usize::from(sections));
        assert_eq!(result.issues.len(), 1, "{result:?}");
        let issue = &result.issues[0];
        assert_eq!(issue.verification, "verified", "{issue:?}");
        assert_eq!(issue.evidence.len(), 2);
        assert_eq!(
            issue.severity,
            if high { "High" } else { "Info" },
            "section route {sections}, {earlier} / {current}"
        );
        let wire = &result.parsed_response.proposed_actions[0];
        assert_eq!(wire["severity"], issue.severity);
        if !high {
            assert!(issue.message.contains('?'), "{issue:?}");
            assert!(issue.suggested_edit.is_none() && issue.suggested_action.is_none());
            assert!(wire.get("suggested_edit").is_none() && wire.get("suggested_action").is_none());
        }
    }
}

/// The earlier key location is the only material difference between the two drafts.
/// Neither a repeated closed state nor unlocking the gate implies entering the vault.
#[test]
fn review_each_object_separately_in_the_ferry_chapter() {
    let dir = tempfile::tempdir().unwrap();
    let project = project_lifecycle::create_project(dir.path(), "Ferry").unwrap();
    let restricted = "The vault would remain sealed until noon.";
    let use_key = "At nine that same morning, Mara took the same brass key from her pocket and used it to unlock the iron gate.";
    let closed = "The vault was still sealed.";
    let stored = "At dawn, Mara locked the brass key in the sealed vault.";
    let carried = "At dawn, Mara put the brass key in her pocket and sealed the empty vault.";
    let original = format!("The iron gate had only one key. It was made of brass. {stored} She had no duplicate. {restricted}\n\n***\n\n{use_key} {closed} A gull cried over the quay. The ferry was named Cormorant.");
    let corrected = original.replace(stored, carried) + " The deckhand waved.";
    compare(&project.path, &original, stored, use_key, true);
    compare(&project.path, &corrected, restricted, closed, false);
    compare(&project.path, &corrected, restricted, &format!("{use_key} {closed}"), false);
    compare(&project.path, &corrected, carried, use_key, false);
}

/// Chronology is determined by the events, not by citation order or confidence.
#[test]
fn time_boundaries_and_interpretation_on_both_routes() {
    let dir = tempfile::tempdir().unwrap();
    let project = project_lifecycle::create_project(dir.path(), "Time").unwrap();
    let first = "The archive would remain locked until noon.";
    for (earlier, current, high) in [
        (first, "At nine that morning, Mara unlocked the archive.", true),
        (first, "Mara unlocked the archive at 09:00.", true),
        (first, "Mara unlocked the archive before noon.", true),
        (first, "Mara unlocked the gate before noon.", false),
        (first, "At noon, Mara unlocked the archive.", false),
        (
            first,
            "At nine that morning she unlocked the gate. She opened the archive after lunch.",
            false,
        ),
        (
            "The door would remain shut until noon.",
            "At nine that morning, Jo unlocked the door.",
            false,
        ),
        (first, "At two that afternoon, Mara unlocked the archive.", false),
        (first, "At nine that morning, Mara unlocked the garden gate.", false),
        (first, "Mara unlocked the archive.", false),
        (first, "At nine that morning, Mara believed the archive was open.", false),
        (first, "At nine that morning, Mara remembered opening the archive yesterday.", false),
        ("At dawn Lin gave the compass to Jo.", "At nine Jo carried the compass.", false),
        ("Jo thought the signal lamp was green.", "The signal lamp was red.", false),
        (
            "The east door was locked until noon.",
            "At nine that morning she opened the west door.",
            false,
        ),
        ("The lamp was blue.", "The lamp was red.", true),
        ("Jo owns a compass.", "Jo owns a watch.", false),
        (
            "In 1930 Jo sold her only violin and never played it again.",
            "In 1940 Mo played the same violin.",
            false,
        ),
    ] {
        compare(&project.path, &format!("{earlier}\n\n***\n\n{current}"), earlier, current, high);
    }
}
