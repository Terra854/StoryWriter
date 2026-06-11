/**
 * Defines TypeScript contracts for Empty states. These shapes mirror backend responses,
 * project files, or shared UI state used by the workspace code.
 */
export type WorkspaceEmptyStateSurface =
  | 'stories'
  | 'storyDocuments'
  | 'worldCategories'
  | 'worldEntries'
  | 'search'
  | 'revisions'
  | 'context'
  | 'assistant';

/**
 * Describes the Workspace Empty State shape used by the Empty states workflow.
 */
export interface WorkspaceEmptyState {
  surface: WorkspaceEmptyStateSurface;
  title: string;
  message: string;
  actionLabel?: string;
}

/**
 * Describes the Workspace Empty State Context shape used by the Empty states workflow.
 */
export interface WorkspaceEmptyStateContext {
  storyCount: number;
  documentCount: number;
  worldCategoryCount: number;
  worldEntryCount: number;
  revisionCount: number;
  modelProfileCount: number;
  activeDocument: boolean;
}
