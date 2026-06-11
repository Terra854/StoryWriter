/**
 * Implements Routes behavior for the application shell layer. The file keeps related helpers
 * and declarations together so the workflow has a clear owner.
 */
import type { WorkspaceMode } from 'src/shared/types/uiState';

/**
 * Describes the App Route shape used by the Routes workflow.
 */
export interface AppRoute {
  id: string;
  label: string;
  mode?: WorkspaceMode;
}

/**
 * Stores the app Routes value used by the Routes workflow.
 */
export const appRoutes: AppRoute[] = [
  { id: 'home', label: 'Home' },
  { id: 'workspace.files', label: 'Files', mode: 'files' },
  { id: 'workspace.search', label: 'Search', mode: 'search' },
  { id: 'workspace.ai', label: 'AI assistant', mode: 'ai' },
  { id: 'workspace.history', label: 'Revisions', mode: 'history' },
  { id: 'workspace.timeline', label: 'Timeline', mode: 'timeline' },
  { id: 'workspace.continuity', label: 'Continuity', mode: 'continuity' },
  { id: 'workspace.settings', label: 'Settings', mode: 'settings' },
];
