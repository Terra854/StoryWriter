/**
 * Defines TypeScript contracts for Focus mode. These shapes mirror backend responses, project
 * files, or shared UI state used by the editor code.
 */
export interface FocusModeLayoutSnapshot {
  sidebarVisible: boolean;
  contextVisible: boolean;
  contextRevealMode: boolean;
  rightPanelMode: 'context' | 'assistant' | string;
}

/**
 * Describes the Focus Mode State shape used by the Focus mode workflow.
 */
export interface FocusModeState {
  enabled: boolean;
  projectOpen: boolean;
  sidebarVisible: boolean;
  contextVisible: boolean;
  contextRevealMode: boolean;
  editorAvailable: boolean;
  exitLabel: string;
  disabledReason?: string;
}

/**
 * Describes the Focus Mode Build Input shape used by the Focus mode workflow.
 */
export interface FocusModeBuildInput {
  enabled: boolean;
  projectOpen: boolean;
  activeDocument: boolean;
  layout: FocusModeLayoutSnapshot;
}
