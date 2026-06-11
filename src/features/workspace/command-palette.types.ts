/**
 * Defines TypeScript contracts for Command palette. These shapes mirror backend responses,
 * project files, or shared UI state used by the workspace code.
 */
import type { WorkingMenuContext } from './working-menu-bar.types';

/**
 * Names the Command Palette Context contract so related code can share one typed shape.
 */
export type CommandPaletteContext = WorkingMenuContext;

/**
 * Describes the Command Palette Item shape used by the Command palette workflow.
 */
export interface CommandPaletteItem {
  id: string;
  group: string;
  title: string;
  action: string;
  shortcut?: string;
  keywords?: string;
  enabled: boolean;
  disabledReason?: string;
}

/**
 * Describes the Command Palette Result shape used by the Command palette workflow.
 */
export interface CommandPaletteResult {
  items: CommandPaletteItem[];
}
