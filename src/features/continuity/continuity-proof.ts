/** Distinguish exact manuscript locations from the independent evidence needed to act. */
import type { ContinuityIssue } from './continuity-audit.types';

/** Only the affected manuscript can supply inline locations. Record offsets belong to other files. */
export function manuscriptLocations(issue: ContinuityIssue) {
  return (issue.evidence ?? []).filter(
    ({ source, field, quote, start, end }) =>
      source.kind === 'manuscript' &&
      source.document_id === issue.document_id &&
      !!issue.story_id &&
      source.story_id === issue.story_id &&
      field === 'body' &&
      start >= 0 &&
      end - start === quote.length &&
      !!quote.trim(),
  );
}

/** Recheck the proof shape before preview, acceptance and decisions. Current versions
 * are validated separately at the native boundary, including every open overlay. */
export function hasContinuityProof(issue: ContinuityIssue) {
  if (issue.verification !== 'verified' || !issue.evidence?.length) return false;
  const target = manuscriptLocations(issue).find(
    (a) => a.start === issue.range?.start && a.end === issue.range.end,
  );
  if (
    !target ||
    (issue.current_fact != null &&
      (!issue.current_fact.trim() || !target.quote.includes(issue.current_fact))) ||
    issue.evidence.some(
      (a) =>
        a.source.project_id !== target.source.project_id ||
        a.start < 0 ||
        !a.quote.trim() ||
        a.end - a.start !== a.quote.length,
    )
  )
    return false;
  const edit = issue.suggested_edit;
  if (edit) {
    const range = edit.range;
    if (
      !range ||
      range.end <= range.start ||
      range.start < target.start ||
      range.end > target.end ||
      target.quote.slice(range.start - target.start, range.end - target.start) !==
        edit.original_text
    )
      return false;
  }
  if (issue.claim_kind === 'record_conflict') {
    const records = issue.evidence.filter(
      (a) =>
        (a.source.kind === 'world_entry' || a.source.kind === 'world_fact') && !!a.field.trim(),
    );
    return (
      !!records.length &&
      (issue.related_entry_ids ?? []).every((id) =>
        records.some((a) => a.source.document_id === id),
      ) &&
      (issue.related_fact_ids ?? []).every((id) =>
        records.some((a) => a.source.kind === 'world_fact' && a.field === id),
      )
    );
  }
  return (
    issue.claim_kind === 'internal_contradiction' &&
    !issue.related_entry_ids?.length &&
    !issue.related_fact_ids?.length &&
    issue.evidence.every((a) => a.source.kind === 'manuscript' && a.field === 'body') &&
    issue.evidence.some(
      (a) =>
        a.quote !== target.quote &&
        (a.source.story_id !== target.source.story_id ||
          a.source.document_id !== target.source.document_id ||
          a.end <= target.start ||
          target.end <= a.start),
    )
  );
}
