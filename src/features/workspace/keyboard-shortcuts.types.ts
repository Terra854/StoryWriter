/**
 * Defines TypeScript contracts for Keyboard shortcuts. These shapes mirror backend responses,
 * project files, or shared UI state used by the workspace code.
 */
import type { ShortcutPlatform } from '../../shared/platformShortcuts';
import type { WorkingMenuContext } from './working-menu-bar.types';

/**
 * Names the Keyboard Shortcut Surface contract so related code can share one typed shape.
 */
export type KeyboardShortcutSurface = 'home' | 'workspace' | 'all';

/**
 * Describes the Keyboard Shortcut Definition shape used by the Keyboard shortcuts workflow.
 */
export interface KeyboardShortcutDefinition {
  id: string;
  commandId: string;
  action: string;
  labelId: string;
  title: string;
  surface: KeyboardShortcutSurface;
  allowInEditable?: boolean;
}

/**
 * Describes the Keyboard Shortcut View Model shape used by the Keyboard shortcuts workflow.
 */
export interface KeyboardShortcutViewModel extends KeyboardShortcutDefinition {
  shortcut: string;
  enabled: boolean;
  disabledReason?: string;
}

/**
 * Describes the Keyboard Shortcut Lookup Input shape used by the Keyboard shortcuts workflow.
 */
export interface KeyboardShortcutLookupInput {
  context: WorkingMenuContext;
  surface?: Exclude<KeyboardShortcutSurface, 'all'>;
  platform?: ShortcutPlatform;
}

/**
 * Describes the Keyboard Shortcut Match shape used by the Keyboard shortcuts workflow.
 */
export interface KeyboardShortcutMatch {
  definition: KeyboardShortcutDefinition;
  enabled: boolean;
  disabledReason?: string;
}
