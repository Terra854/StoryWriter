//! Match completed source sections independently of review freshness. Only digests enter
//! the project ledger. No receipt attempts to replace an author's later chapter edits.
use super::{key, Receipts, Review};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// Separate same-source heading and prose evidence from exact content in this destination.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Identity {
    exact: String,
    label: String,
    prose: String,
    equivalent: String,
}

impl Identity {
    /// Hash the original proposal, before title overrides, merges or custom ordering.
    pub(super) fn new(
        target: &[&str],
        source: &str,
        title: &str,
        body: &str,
        summary: &str,
    ) -> Self {
        let scope = key(target);
        let source = key(&[&scope, source]);
        let label = key(&[&source, title]);
        let prose = key(&[&source, body]);
        let equivalent = key(&[&scope, title, body, summary]);
        let exact = key(&[&source, &equivalent]);
        Self { exact, label, prose, equivalent }
    }
}

/// Exact legacy receipts remain authoritative. New evidence can identify moved sections
/// without treating a file-wide edit or an inserted heading as permission to duplicate.
pub(super) fn classify(review: &mut Review, history: &Receipts, split: bool) {
    let mut prior = HashSet::new();
    let mut labels = HashSet::new();
    let mut bodies = HashSet::new();
    let mut equivalent = HashSet::new();
    let mut old = HashSet::new();
    let mut legacy = false;
    for receipt in history.0.values() {
        old.insert(receipt.equivalent.as_str());
        if let Some(id) = &receipt.identity {
            prior.insert(&id.exact);
            labels.insert(&id.label);
            bodies.insert(&id.prose);
            equivalent.insert(&id.equivalent);
        } else {
            legacy = true;
        }
    }
    let mut counts = HashMap::new();
    for row in &review.items {
        *counts.entry(row.identity.exact.clone()).or_insert(0) += 1;
    }
    let mut seen = HashSet::new();
    let mut seen_versions = HashSet::new();
    for row in &mut review.items {
        let id = &row.identity;
        let first_section = seen.insert(id.equivalent.clone());
        let first_version = seen_versions.insert(row.equivalent.clone());
        let repeated = !first_section || !first_version;
        let old_match = history.0.contains_key(&row.receipt);
        let matches = prior.contains(&id.exact);
        // Identical sections in a changed source cannot be assigned to a particular
        // saved occurrence with confidence. Require explicit selection for every copy.
        let ambiguous = matches && counts[&id.exact] > 1;
        row.committed = old_match || (matches && !ambiguous);
        row.changed = !row.committed
            && !matches
            && (labels.contains(&id.label)
                || (!row.body.trim().is_empty() && bodies.contains(&id.prose)));
        row.duplicate = row.committed
            || ambiguous
            || row.changed
            || repeated
            || old.contains(row.equivalent.as_str())
            || equivalent.contains(&id.equivalent);
        if split && legacy && !row.duplicate {
            // Old ledgers cannot prove that this section is new after a source edit.
            row.duplicate = true;
            row.warnings.push("Older import history cannot identify this section. Check the existing chapters before including it.".into());
        }
    }
}
