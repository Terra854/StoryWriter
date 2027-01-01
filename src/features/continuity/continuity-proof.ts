/** Distinguish exact manuscript locations from the independent evidence needed to act. */
import type { ContinuityIssue } from './continuity-audit.types';

/** A plan records a question for review. Never copy a proposed fix as the author's intent. */
export function continuityReviewNote(issue: Pick<ContinuityIssue, 'message'>) {
  return 'Model interpretation for review — ' + issue.message;
}

/** Older imports conflated an exact quote with a confirmed conflict and copied its
 * severity. Explain that history without rewriting a saved note or the author's priority. */
export function reviewProvenance(item: { origin: string; provenance: string }) {
  if (
    item.origin === 'continuity' &&
    /^Verified continuity finding · (High|Warning|Info)$/.test(item.provenance)
  ) {
    return 'Earlier model interpretation · Check the passages and task priority before revising.';
  }
  return item.provenance;
}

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

/** Check passage identity and citation structure, never whether a contradiction is real.
 * Native checks also validate current versions, including every open overlay. */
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

/** Extract only the changed words. The presence of an entire new phrase in a
 * separate quotation is a minimum requirement, not a truth judgment. */
export function supportingAccounts(issue: ContinuityIssue) {
  const edit = issue.suggested_edit;
  if (!edit || !hasContinuityProof(issue)) return [];
  const words = (text: string) => text.toLowerCase().match(/[\p{L}\p{M}\p{N}]+|[^\s]/gu) ?? [];
  const original = words(edit.original_text),
    next = words(edit.replacement_text);
  let start = 0,
    tail = 0;
  while (start < original.length && original[start] === next[start]) start++;
  while (
    start + tail < Math.min(original.length, next.length) &&
    original[original.length - 1 - tail] === next[next.length - 1 - tail]
  )
    tail++;
  const phrase = next.slice(start, next.length - tail).join(' ');
  if (!/[\p{L}\p{N}]/u.test(phrase)) return [];
  return (issue.evidence ?? []).flatMap((anchor, index) => {
    const own =
      anchor.source.document_id === issue.document_id && anchor.source.story_id === issue.story_id;
    if (own && anchor.start < issue.range!.end && anchor.end > issue.range!.start) return [];
    return (' ' + words(anchor.quote).join(' ') + ' ').includes(' ' + phrase + ' ')
      ? [index + 1]
      : [];
  });
}
