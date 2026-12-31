/**
 * Owns client-side state transitions for Inline suggestion review. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import {
  applyInlineSuggestion,
  resolveInlineSuggestionForContent,
} from './selection-ai-actions.store';
import type {
  InlineSuggestionReviewState,
  InlineSuggestionReviewSuggestion,
} from './inline-suggestion-review.types';
import { revisionSplice } from '../revisions/revision-history.store';
import { joinedReview } from './replacement-joins';
import { validInsertion } from './inline-suggestion-review.cursor';
import { bindReviewOrigin, rebaseOccurrences } from './inline-suggestion-review.progress';
import {
  decisionGroup,
  remainingProposal,
  reviewJoins,
  sameJoin,
  subset,
} from './inline-suggestion-review.decisions';
export { bindCursorInsertion } from './inline-suggestion-review.cursor';

/**
 * Performs the resolve Inline Suggestion Review operation used by the Inline suggestion review
 * workflow.
 */
export function resolveInlineSuggestionReview(
  content: string,
  suggestion: InlineSuggestionReviewSuggestion | null,
): InlineSuggestionReviewSuggestion | null {
  if (!suggestion) return null;
  const exact = suggestion[revisionSplice];
  if (exact) {
    const hunk = suggestion.hunks[0];
    if (
      suggestion.workflow !== 'revision_history' ||
      content !== exact.before ||
      suggestion.hunks.length !== 1 ||
      !hunk ||
      hunk.status !== 'pending' ||
      content.slice(hunk.rangeStart, hunk.rangeEnd) !== hunk.originalText ||
      content.slice(0, hunk.rangeStart) + hunk.replacementText + content.slice(hunk.rangeEnd) !==
        exact.after
    )
      return null;
    return suggestion;
  }
  return resolveInlineSuggestionForContent(content, suggestion);
}

/**
 * Performs the apply Inline Suggestion Review operation used by the Inline suggestion review
 * workflow.
 */
export function applyInlineSuggestionReview(
  content: string,
  suggestion: InlineSuggestionReviewSuggestion,
): string {
  if (suggestion[revisionSplice])
    return resolveInlineSuggestionReview(content, suggestion)?.[revisionSplice]?.after ?? content;
  return applyInlineSuggestion(content, suggestion);
}

/**
 * Performs the build Inline Suggestion Review State operation used by the Inline suggestion
 * review workflow.
 */
export function buildInlineSuggestionReviewState(
  content: string,
  suggestion: InlineSuggestionReviewSuggestion | null,
): InlineSuggestionReviewState {
  const resolvedSuggestion = resolveInlineSuggestionReview(content, suggestion);
  return {
    suggestion,
    resolvedSuggestion,
    stale: Boolean(suggestion && !resolvedSuggestion),
  };
}

/** Bind a displayed diff to the session and tab that initiated the operation. */
export function stageInlineReview(
  content: string,
  suggestion: InlineSuggestionReviewSuggestion,
  targetId: string,
  cursor: number | null = null,
  generation?: number,
) {
  if (!targetId || !suggestion || (suggestion.targetId && suggestion.targetId !== targetId))
    return null;
  if (
    suggestion.workflow === 'continue' &&
    !validInsertion(content, suggestion, cursor, generation)
  )
    return null;
  const resolved = resolveInlineSuggestionReview(content, { ...suggestion, targetId });
  if (!resolved || resolved[revisionSplice]) return resolved;
  return { ...bindReviewOrigin(resolved, content), [joinedReview]: reviewJoins(content, resolved) };
}

/** Change one pending proposal only. Staging again rechecks all ranges, retains
 * evidence and audit bindings, and gives the author a fresh preview before applying. */
export function reviseInlineProposal(
  suggestion: InlineSuggestionReviewSuggestion,
  hunkId: string,
  replacement: string,
): InlineSuggestionReviewSuggestion | null {
  if (suggestion[revisionSplice] || !suggestion[joinedReview]) return null;
  const hunk = suggestion.hunks.find((item) => item.id === hunkId);
  if (
    !hunk ||
    !replacement.trim() ||
    replacement === hunk.originalText ||
    replacement === hunk.replacementText
  )
    return null;
  const hunks = suggestion.hunks.map((item) =>
    item.id === hunkId ? { ...item, replacementText: replacement } : item,
  );
  return {
    ...suggestion,
    hunks,
    replacementText: hunks.map((item) => item.replacementText).join('\n\n'),
    [joinedReview]: undefined,
  };
}

/** Reject stale sets atomically. A unique move is a new diff and still needs approval. */
export function reviewInlineAcceptance(
  content: string,
  suggestion: InlineSuggestionReviewSuggestion,
  targetId: string,
  acknowledged?: InlineSuggestionReviewSuggestion,
  hunkId?: string,
  cursor: number | null = null,
  generation?: number,
) {
  if (!targetId || suggestion?.targetId !== targetId) return { status: 'invalid' as const };
  const current = stageInlineReview(content, suggestion, targetId, cursor, generation);
  if (!current) return { status: 'invalid' as const };
  const chosen = decisionGroup(current, hunkId);
  if (!chosen.length) return { status: 'invalid' as const };
  const relocated = current.hunks.some((hunk, index) => {
    const previous = suggestion.hunks[index];
    return (
      !previous ||
      previous.id !== hunk.id ||
      previous.rangeStart !== hunk.rangeStart ||
      previous.rangeEnd !== hunk.rangeEnd
    );
  });
  if (relocated) return { status: 'relocated' as const, suggestion: current };
  if (!current[revisionSplice]) {
    const preview = current[joinedReview];
    const original = suggestion[joinedReview];
    if (
      !preview ||
      !original ||
      preview.length !== original.length ||
      preview.some((join, index) => !sameJoin(join, original[index]))
    )
      return { status: 'changed' as const, suggestion: current };
    // Only the explicit acknowledgement beside this exact preview can override a warning.
    const ids = new Set(chosen.map((h) => h.id));
    if (
      preview.some(
        (join) =>
          ids.has(join.id) &&
          (hunkId === undefined ? join : (join.individual ?? join)).warnings.length,
      ) &&
      acknowledged !== suggestion
    )
      return { status: 'warning' as const };
  }
  const next = applyInlineSuggestionReview(content, subset(current, chosen));
  const pending = remainingProposal(current, chosen, true);
  if (!pending) return { status: 'accepted' as const, content: next };
  const remaining = stageInlineReview(next, rebaseOccurrences(pending, next), targetId);
  if (!remaining) return { status: 'invalid' as const };
  return { status: 'accepted' as const, content: next, remaining };
}

/** Rejection never changes the manuscript. Restage any surviving edits against
 * the current text, without requiring the rejected target to remain present. */
export function reviewInlineRejection(
  content: string,
  suggestion: InlineSuggestionReviewSuggestion,
  targetId: string,
  hunkId?: string,
) {
  if (!targetId || targetId !== suggestion.targetId) return { status: 'invalid' as const };
  const chosen = decisionGroup(suggestion, hunkId);
  if (!chosen.length) return { status: 'invalid' as const };
  if (hunkId !== undefined && suggestion.hunks.length > 1) {
    // The editor can independently redraw relocated hunks before the shell gets
    // this click. Never let an old group action decide a newly independent edit.
    const current = stageInlineReview(content, suggestion, targetId);
    if (current) {
      const group = decisionGroup(current, hunkId);
      if (
        group.length !== chosen.length ||
        group.some((item, index) => item.id !== chosen[index].id)
      ) {
        return { status: 'changed' as const, suggestion: current };
      }
    }
  }
  const pending = remainingProposal(suggestion, chosen, false);
  if (!pending) return { status: 'rejected' as const, remaining: null };
  const remaining = stageInlineReview(content, pending, targetId);
  return remaining ? { status: 'rejected' as const, remaining } : { status: 'invalid' as const };
}
