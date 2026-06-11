/**
 * Defines shared TypeScript data contracts for Ui State. These contracts keep feature stores,
 * APIs, and components aligned.
 */
export type WorkspaceMode =
  | 'files'
  | 'search'
  | 'ai'
  | 'history'
  | 'timeline'
  | 'continuity'
  | 'settings';

/**
 * Describes the Ui Panel State shape used by the Ui State workflow.
 */
export interface UiPanelState {
  activeMode: WorkspaceMode;
  sidebarVisible: boolean;
  contextVisible: boolean;
  statusVisible: boolean;
  focusMode: boolean;
}
