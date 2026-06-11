/**
 * Implements Shortcut Registry behavior for the application shell layer. The file keeps
 * related helpers and declarations together so the workflow has a clear owner.
 */
import { keyboardShortcutDefinitions } from '../features/workspace/keyboard-shortcuts.store';
import { shortcutLabel } from '../shared/platformShortcuts';

/**
 * Describes the Shortcut Registration shape used by the Shortcut Registry workflow.
 */
export interface ShortcutRegistration {
  commandId: string;
  keys: string;
  action?: string;
}

/**
 * Stores the shortcut Registry value used by the Shortcut Registry workflow.
 */
export const shortcutRegistry: ShortcutRegistration[] = keyboardShortcutDefinitions.map(
  (definition) => ({
    commandId: definition.commandId,
    action: definition.action,
    keys: shortcutLabel(definition.labelId),
  }),
);
