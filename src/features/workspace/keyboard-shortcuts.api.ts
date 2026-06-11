/**
 * Wraps Tauri command calls for Keyboard shortcuts. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type { KeyboardShortcutViewModel } from './keyboard-shortcuts.types';

/**
 * Describes the Keyboard Shortcuts Response shape used by the Keyboard shortcuts workflow.
 */
export interface KeyboardShortcutsResponse {
  platform: string;
  shortcuts: KeyboardShortcutViewModel[];
}

/**
 * Performs the fetch Keyboard Shortcuts operation used by the Keyboard shortcuts workflow.
 */
export function fetchKeyboardShortcuts(platform?: string) {
  return invokeCommand<KeyboardShortcutsResponse>('keyboard_shortcuts_status', {
    request: { platform },
  });
}
