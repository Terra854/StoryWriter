/**
 * Defines TypeScript contracts for Activity bar modes. These shapes mirror backend responses,
 * project files, or shared UI state used by the editor code.
 */
export type ActivityModeId = 'files' | 'search' | 'ai' | 'history';

/**
 * Describes the Activity Mode State shape used by the Activity bar modes workflow.
 */
export interface ActivityModeState {
  id: ActivityModeId;
  title: string;
  enabled: boolean;
  itemCount: number;
  emptyMessage: string;
}
