/**
 * Defines shared TypeScript data contracts for Ai Suggestion. These contracts keep feature
 * stores, APIs, and components aligned.
 */
export interface AiSuggestion {
  id: string;
  workflow: string;
  targetDocumentId: string;
  originalText: string;
  proposedText: string;
  status: 'staged' | 'accepted' | 'rejected';
}

/**
 * Describes the Proposed Action shape used by the Ai Suggestion workflow.
 */
export interface ProposedAction {
  id: string;
  actionType: string;
  targetId?: string | null;
  payload: unknown;
  status: 'proposed' | 'accepted' | 'rejected';
}
