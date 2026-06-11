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

/**
 * Performs the resolve Inline Suggestion Review operation used by the Inline suggestion review
 * workflow.
 */
export function resolveInlineSuggestionReview(
  content: string,
  suggestion: InlineSuggestionReviewSuggestion | null,
): InlineSuggestionReviewSuggestion | null {
  if (!suggestion) return null;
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
