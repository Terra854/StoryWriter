//! Withdraw one approved claim in the version-checked transaction used for fact review.
use super::{ReviewWorldFactRequest, WorldFact};

/// A stale or missing source is a reason to review a claim, never a reason to force
/// it to stay active. Keep the citation, annotations and unknown properties intact.
pub(super) fn apply(
    request: &ReviewWorldFactRequest,
    facts: &mut [WorldFact],
) -> Result<(), String> {
    if request.predicate.is_some()
        || request.value.is_some()
        || request.source.is_some()
        || request.provenance.is_some()
        || request.valid_from.is_some()
        || request.valid_to.is_some()
        || request.valid_from_order.is_some()
        || request.valid_to_order.is_some()
    {
        return Err("Withdraw a claim separately from editing it.".into());
    }
    let id = request
        .fact_id
        .as_deref()
        .filter(|id| !id.trim().is_empty())
        .ok_or("Select a fact to withdraw.")?;
    let mut matches = facts.iter_mut().filter(|f| f.id == id);
    let fact = matches.next().ok_or("The fact to withdraw is missing.")?;
    if matches.next().is_some()
        || fact.entry_id != request.entry_id
        || !matches!(fact.status.as_str(), "accepted" | "canon")
    {
        return Err("Select a unique, approved fact to withdraw.".into());
    }
    fact.status = "deprecated".into();
    Ok(())
}
