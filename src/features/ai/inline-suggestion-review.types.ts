/**
 * Defines TypeScript contracts for Inline suggestion review. These shapes mirror backend
 * responses, project files, or shared UI state used by the ai code.
 */
import type { SelectionAiSuggestion } from './selection-ai-actions.types';

/**
 * Names the Inline Suggestion Review Suggestion contract so related code can share one typed
 * shape.
 */
export type InlineSuggestionReviewSuggestion = SelectionAiSuggestion;

/**
 * Describes the Inline Suggestion Review Callbacks shape used by the Inline suggestion review
 * workflow.
 */
export interface InlineSuggestionReviewCallbacks {
  onAccept: (suggestionId: string, hunkId?: string) => void;
  onReject: (suggestionId: string, hunkId?: string) => void;
}

/**
 * Describes the Inline Suggestion Review State shape used by the Inline suggestion review
 * workflow.
 */
export interface InlineSuggestionReviewState {
  suggestion: InlineSuggestionReviewSuggestion | null;
  resolvedSuggestion: InlineSuggestionReviewSuggestion | null;
  stale: boolean;
}
