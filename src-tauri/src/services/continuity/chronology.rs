//! Qualify temporal claims after both direct and section evidence has been bound.
use crate::models::continuity_issue::ContinuityIssue;
use regex::Regex;
use std::sync::LazyLock;

mod interpretation;

// A year must have a time cue. A serial number or a quantity is not a date.
static DATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:in|during|year|winter of|summer of|spring of|autumn of|fall of)\s+([1-9][0-9]{3})\b").unwrap()
});
static LIMIT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\bnever\s+(?:again\s+)?(\p{L}+)\b(?:[^.!?]*\bagain\b)?").unwrap()
});

/// Only compare unambiguous, explicitly dated actions. Preserve the finding for
/// human review even when the two dates appear compatible.
fn question(boundary: &str, event: &str) -> Option<String> {
    let claim = LIMIT.captures(boundary)?;
    if !claim[0]
        .to_lowercase()
        .split_whitespace()
        .any(|s| s.trim_matches(|c: char| !c.is_alphabetic()) == "again")
    {
        return None;
    }
    let verb = claim[1].to_lowercase();
    if !event.split(|c: char| !c.is_alphabetic()).any(|s| s.to_lowercase() == verb) {
        return None;
    }
    let year = |text: &str| {
        let mut dates = DATE.captures_iter(text);
        let first = dates.next()?[1].parse::<u16>().ok()?;
        dates.next().is_none().then_some(first)
    };
    match (year(boundary), year(event)) {
        (Some(start), Some(other)) if other < start => Some(format!(
            "Does the restriction begin in {start}? The cited event in {other} appears to precede it. Check the timeline before revising."
        )),
        (Some(start), Some(other)) if other > start => None,
        _ => Some("Does the cited event occur before or after the restriction begins? The quotations do not establish the order.".into()),
    }
}

/// A verified source location does not establish that the two accounts conflict.
/// Keep all anchors available for review, without actionable advice on a weak inference.
pub(super) fn review(issue: &mut ContinuityIssue) {
    if issue.claim_kind != "internal_contradiction"
        || issue.evidence.iter().any(|a| a.source.kind != "manuscript")
    {
        return;
    }
    let dated = match issue.evidence.as_slice() {
        _ if issue.verification != "verified" || issue.evidence.len() < 2 => Some(
            "Which two passages establish this conflict? The supplied quotations could not establish both sides.".into(),
        ),
        [a, b] => question(&a.quote, &b.quote).or_else(|| question(&b.quote, &a.quote)),
        _ => None,
    };
    let message = dated.or_else(|| {
        interpretation::question(&issue.evidence, issue.severity == "High").map(str::to_owned)
    });
    if let Some(message) = message {
        issue.message = message;
        issue.severity = "Info".into();
        issue.suggested_action = None;
        issue.suggested_edit = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Keep a real later violation even though its year differs from the sale.
    #[test]
    fn compare_event_years_instead_of_the_order_of_sentences() {
        let boundary = "In 1930 Jo sold her violin and never played it again.";
        for earlier in ["In 1920 Jo played.", "Jo remembered the winter of 1920 when she played."] {
            assert!(question(boundary, earlier).unwrap().contains("1920"));
        }
        assert!(question(boundary, "In 1940 Jo played.").is_none());
        assert!(question(boundary, "Jo played in the garden.").is_some());
        assert!(question(boundary, "In 1920 Jo bought it.").is_none());
        assert!(question("The door was red.", "The door was blue.").is_none());
    }
}
