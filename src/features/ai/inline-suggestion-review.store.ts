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
import { inspectReplacements, joinedReview } from './replacement-joins';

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
) {
  if (!targetId || !suggestion || (suggestion.targetId && suggestion.targetId !== targetId))
    return null;
  const resolved = resolveInlineSuggestionReview(content, { ...suggestion, targetId });
  if (!resolved || resolved[revisionSplice]) return resolved;
  return { ...resolved, [joinedReview]: inspectReplacements(content, resolved) };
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
) {
  if (!targetId || suggestion?.targetId !== targetId) return { status: 'invalid' as const };
  const current = stageInlineReview(content, suggestion, targetId);
  if (!current) return { status: 'invalid' as const };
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
      preview.some((join, index) => {
        const old = original[index];
        return (
          join.id !== old.id ||
          join.before !== old.before ||
          join.after !== old.after ||
          join.replacement !== old.replacement
        );
      })
    )
      return { status: 'changed' as const, suggestion: current };
    // Only the explicit acknowledgement beside this exact preview can override a warning.
    if (preview.some((join) => join.warnings.length) && acknowledged !== suggestion)
      return { status: 'warning' as const };
  }
  return { status: 'accepted' as const, content: applyInlineSuggestionReview(content, current) };
}
