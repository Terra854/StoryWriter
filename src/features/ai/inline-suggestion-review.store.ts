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
  return resolveInlineSuggestionReview(content, { ...suggestion, targetId });
}

/** Reject stale sets atomically. A unique move is a new diff and still needs approval. */
export function reviewInlineAcceptance(
  content: string,
  suggestion: InlineSuggestionReviewSuggestion,
  targetId: string,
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
  return { status: 'accepted' as const, content: applyInlineSuggestionReview(content, current) };
}
