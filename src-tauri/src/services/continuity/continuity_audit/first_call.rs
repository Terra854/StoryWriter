//! Use the dispatch renderers and route planner for disclosure. No model, new catalog
//! reads or follow-up requests are available while the author reviews the first call.
use super::*;

/// The initial prompt for each possible route. A section planning error does not
/// invalidate a fitting direct request, and must never hide its rendered cost.
pub(crate) struct Preview {
    pub direct: ContinuityPreparedRequest,
    pub automatic: Result<Option<(usize, ContinuityPreparedRequest)>, String>,
}

/// Include the direct renderer's comparison hints whenever the window has spare capacity.
pub(super) fn direct(
    document: &ProjectDocumentContent,
    profile: &ModelProfile,
    chapters: &str,
    catalog: &[ContinuityWorldbuildingCatalogItem],
    candidates: &[ContextEntryCandidate],
) -> Result<ContinuityPreparedRequest, String> {
    let (plan, selected) = build_context_plan(document, candidates, profile.context_limit);
    build_prepared_request(
        document,
        catalog.to_vec(),
        plan,
        selected,
        chapters,
        Some(profile),
        None,
    )
}

/// The initial call has an empty ledger. Later targets use the same bounds to add earlier
/// citations and read-only neighbors. All retries stay on the same local excerpt.
pub(super) fn section_context<'a>(
    sections: &[DocumentSection],
    index: usize,
    window: usize,
    memory: &'a SceneMemory,
) -> (String, String, Ledger<'a>) {
    let (prior, next) = read_only_overlap(sections, index, (window / 128).min(96));
    let ledger = memory.relevant(&sections[index], (window / 12).min(2048));
    (prior, next, ledger)
}

/// Keep the target ID, neighboring prose, ledger and optional repair in exactly one wrapper.
pub(super) fn section_instruction(
    target: &DocumentSection,
    prior: &str,
    next: &str,
    ledger: &Ledger<'_>,
    retry: bool,
) -> String {
    let repair = if retry { SECTION_REPAIR } else { "" };
    format!(
        "{SECTION_INSTRUCTION}\nCurrent target id: {}. Read-only overlap before: {prior}\nRead-only overlap after: {next}\nEarlier manuscript evidence, read only:\n{}\n{repair}",
        target.id, ledger.render()
    )
}

/// The active document and the permitted catalog have already been frozen by disclosure.
/// Section one starts with an empty ledger but may borrow a bounded part of section two.
pub(crate) fn preview(
    request: &ContinuityAuditRequest,
    profile: &ModelProfile,
    entries: &[WorldEntry],
    candidates: &[ContextEntryCandidate],
) -> Result<Preview, String> {
    let document = loaded_document_content(
        request,
        request.loaded_document.as_ref().ok_or("target_required")?,
    )?;
    let catalog = build_worldbuilding_catalog(entries, &[], false);
    let chapters = chapter_catalog(request);
    let direct = direct(&document, profile, &chapters, &catalog, candidates)?;
    let budget = direct.context_plan.budget.as_ref().ok_or("budget_unknown")?;
    let automatic = (|| {
        if document.content.trim().is_empty()
            || !crate::services::ai_harness::large_task_routing::profile_uses_large_task_decomposition(profile)
        {
            return Ok(None);
        }
        let sections =
            targets_for_budget(&document, profile, &chapters, &catalog, candidates, budget)?;
        let Some(target) = sections.first() else { return Ok(None) };
        let window = profile.context_limit;
        let memory = SceneMemory::default();
        let (prior, next, ledger) = section_context(&sections, 0, window, &memory);
        let instruction = section_instruction(target, &prior, &next, &ledger, false);
        let local = ProjectDocumentContent { content: target.text.clone(), ..document };
        let (plan, selected) = build_context_plan(&local, candidates, window);
        let first = build_prepared_request(
            &local,
            catalog,
            plan,
            selected,
            &chapters,
            Some(profile),
            Some(&instruction),
        )?;
        Ok(Some((sections.len(), first)))
    })();
    Ok(Preview { direct, automatic })
}
