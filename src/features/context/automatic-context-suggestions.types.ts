/**
 * Defines TypeScript contracts for Automatic context suggestions. These shapes mirror backend
 * responses, project files, or shared UI state used by the context code.
 */
import type {
  ProjectWorkspace,
  WorkspaceEntityLink,
  WorkspaceWorldEntry,
} from '../workspace/projectWorkspace.types';
import type { PinContextCandidate } from './pin-context-entries.types';

/**
 * Describes the Automatic Context Suggestions Input shape used by the Automatic context
 * suggestions workflow.
 */
export interface AutomaticContextSuggestionsInput {
  activeText: string;
  selectionText?: string;
  question?: string;
  ignoredEntryIds?: string[];
}

/**
 * Describes the Automatic Context Suggestion shape used by the Automatic context suggestions
 * workflow.
 */
export interface AutomaticContextSuggestion {
  candidate: PinContextCandidate;
  matched_labels: string[];
  mention_count: number;
}

/**
 * Describes the Automatic Context Suggestions Result shape used by the Automatic context
 * suggestions workflow.
 */
export interface AutomaticContextSuggestionsResult {
  suggestions: AutomaticContextSuggestion[];
  context_candidates: PinContextCandidate[];
  workspace: ProjectWorkspace;
}

/**
 * Describes the Automatic Context Suggestion Source shape used by the Automatic context
 * suggestions workflow.
 */
export interface AutomaticContextSuggestionSource {
  entries: WorkspaceWorldEntry[];
  links?: WorkspaceEntityLink[];
  activeText: string;
  selectionText?: string;
  question?: string;
  ignoredEntryIds?: string[];
}
