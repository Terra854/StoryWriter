/**
 * Defines TypeScript contracts for Assistant chat staged edits. These shapes mirror backend
 * responses, project files, or shared UI state used by the ai code.
 */
import type { SelectionAiSuggestion } from './selection-ai-actions.types';

/**
 * Names the Assistant Chat Staged Edit contract so related code can share one typed shape.
 */
export type AssistantChatStagedEdit = SelectionAiSuggestion;
