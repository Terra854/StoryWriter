/**
 * Defines TypeScript contracts for Responsive workspace panels. These shapes mirror backend
 * responses, project files, or shared UI state used by the editor code.
 */
export type ResponsiveWorkspacePanelMode = 'wide' | 'medium' | 'compact';
/**
 * Names the Responsive Workspace Panel Preference contract so related code can share one typed
 * shape.
 */
export type ResponsiveWorkspacePanelPreference = 'sidebar' | 'context';

/**
 * Describes the Responsive Workspace Panels Input shape used by the Responsive workspace
 * panels workflow.
 */
export interface ResponsiveWorkspacePanelsInput {
  viewportWidth?: number;
  mode?: ResponsiveWorkspacePanelMode;
  projectOpen: boolean;
  focusMode: boolean;
  sidebarVisible: boolean;
  contextVisible: boolean;
  contextRevealMode: boolean;
  preferredPanel?: ResponsiveWorkspacePanelPreference;
}

/**
 * Describes the Responsive Workspace Panels State shape used by the Responsive workspace
 * panels workflow.
 */
export interface ResponsiveWorkspacePanelsState {
  mode: ResponsiveWorkspacePanelMode;
  allowBothPanels: boolean;
  sidebarVisible: boolean;
  contextVisible: boolean;
  contextRevealMode: boolean;
  rightPanelReachable: boolean;
  bodyClassName: string;
  disabledReason?: string;
}
