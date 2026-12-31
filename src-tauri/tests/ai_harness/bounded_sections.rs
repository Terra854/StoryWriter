//! Section boundaries, editor offsets, and exact coverage of broad rewrites.
use storytelling_ai_canvas_lib::{
    models::context::OutputClass,
    services::ai_harness::{
        budget::plan_budget,
        document_sections::{bounded_sections, check_coverage, read_only_overlap},
        large_task_routing::{route_by_budget, LargeTaskRouteMode},
    },
};

/// A smaller prose allowance can preserve direct processing. Never bypass a hard cap by splitting.
#[test]
fn only_split_when_permitted_and_possible() {
    let fit = plan_budget(4096, 2000, OutputClass::Prose, Some(8000));
    assert_eq!(route_by_budget(&fit, false).unwrap(), LargeTaskRouteMode::Direct);
    let overflow = plan_budget(4096, 3500, OutputClass::Prose, None);
    assert!(route_by_budget(&overflow, false).is_err());
    assert_eq!(route_by_budget(&overflow, true).unwrap(), LargeTaskRouteMode::Decomposed);
    assert!(route_by_budget(&plan_budget(4096, 100, OutputClass::Prose, Some(500)), true).is_err());
    assert!(route_by_budget(&plan_budget(128, 1, OutputClass::Prose, None), true).is_err());
}

/// Include all separators and retain offsets in the editor's UTF-16 units for astral characters.
#[test]
fn oversized_scenes_partition_without_loss_or_overlapping_targets() {
    let content = format!("# One\n🪶 a\r\n\r\n# Two\n{}\n\n# Three\n雨", "🦀文É".repeat(100));
    let sections = bounded_sections(&content, 64).unwrap();
    assert!(sections.len() > 3);
    assert!(sections.iter().all(|s| s.text.len() <= 64));
    assert_eq!(sections.iter().map(|s| s.text.as_str()).collect::<String>(), content);
    for (i, target) in sections.iter().enumerate() {
        let prefix = content.chars().take(target.range_start).collect::<String>();
        assert_eq!(prefix.encode_utf16().count(), target.utf16_start);
        assert_eq!(target.utf16_end - target.utf16_start, target.text.encode_utf16().count());
        let (before, after) = read_only_overlap(&sections, i, 16);
        assert!(before.len() <= 16 && after.len() <= 16);
        assert!(prefix.ends_with(&before));
        if i > 0 {
            assert_eq!(sections[i - 1].range_end, target.range_start);
        }
    }
    assert!(bounded_sections("🪶", 3).is_err());
}

/// A byte limit between CR and LF must leave the editor's one logical line break intact.
#[test]
fn a_section_never_ends_inside_crlf() {
    let sections = bounded_sections("abcd\r\nef", 5).unwrap();
    assert_eq!(sections[0].text, "abcd");
    assert_eq!(sections[1].text, "\r\nef");
}

/// A missing middle target or duplicate result cannot be presented as a complete rewrite.
#[test]
fn require_one_ordered_result_per_target() {
    let sections = bounded_sections("# A\na\n\n# B\nb\n\n# C\nc", 128).unwrap();
    let ids: Vec<&str> = sections.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids.len(), 3);
    assert!(check_coverage(&sections, ids.iter().copied()).is_ok());
    for actual in [vec![ids[0], ids[2]], vec![ids[0], ids[0], ids[2]], vec![ids[1], ids[0], ids[2]]]
    {
        assert!(check_coverage(&sections, actual).unwrap_err().contains("incomplete_coverage"));
    }
}

/// A heading is still target text. Only its metadata preview may repeat in each local request.
#[test]
fn oversized_heading_does_not_replicate_the_entire_document_as_metadata() {
    let content = format!("# {}\nFirst passage.\n# Last\nSecond passage.", "雨🪶".repeat(512));
    let sections = bounded_sections(&content, 64).unwrap();
    assert!(sections.len() > 40);
    assert!(sections.iter().all(|s| s.title.len() <= 64));
    assert_eq!(sections.iter().map(|s| s.text.as_str()).collect::<String>(), content);
}
