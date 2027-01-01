/**
 * Defines TypeScript contracts for Working menu bar. These shapes mirror backend responses,
 * project files, or shared UI state used by the workspace code.
 */
export interface WorkingMenuContext {
  projectOpen: boolean;
  activeDocument: boolean;
  activeManuscript?: boolean;
  aiConfigured: boolean;
  /** Use the selected profile's specific missing prerequisite when available. */
  modelReason?: string;
  unsavedChanges: boolean;
  recentProjectCount?: number;
  alternateDocumentCount?: number;
  openDocumentCount?: number;
  worldCategoryCount?: number;
  activeWorldEntry?: boolean;
  activeWorldEntryPinned?: boolean;
  pinnedContextEntryCount?: number;
  outlineItemCount?: number;
}

/**
 * Describes the Working Menu Command Status shape used by the Working menu bar workflow.
 */
export interface WorkingMenuCommandStatus {
  menu: string;
  action: string;
  label: string;
  enabled: boolean;
  disabledReason?: string;
}

/**
 * Describes the Working Menu Bar Status shape used by the Working menu bar workflow.
 */
export interface WorkingMenuBarStatus {
  commands: WorkingMenuCommandStatus[];
}
