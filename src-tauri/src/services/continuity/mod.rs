// Implements continuity-review behavior for Mod. Findings and suggested edits stay reviewable
// instead of mutating manuscript files directly.
pub mod continuity_audit;
/// Groups continuity issue state backend code under the Mod module.
pub mod continuity_issue_state;
/// Groups inline warnings backend code under the Mod module.
pub mod inline_warnings;
mod finding_evidence;
mod chronology;
mod record_disputes;
mod section_evidence;

#[cfg(test)]
mod evidence_tests;
