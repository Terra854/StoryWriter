/**
 * Tests Keyboard shortcuts behavior for the workspace feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app workspace shell frontend behavior for Keyboard Shortcuts.
 */
import { expect, it } from 'vitest';

import {
  findKeyboardShortcutMatch,
  keyboardEventMatchesShortcut,
  listKeyboardShortcuts,
} from './keyboard-shortcuts.store';

/**
 * Stores the workspace Context value used by the Keyboard shortcuts workflow.
 */
const workspaceContext = {
  projectOpen: true,
  activeDocument: true,
  aiConfigured: true,
  unsavedChanges: true,
  alternateDocumentCount: 2,
  openDocumentCount: 2,
};

/**
 * Covers the behavior where the app matches platform-neutral shortcut events for common commands.
 */
it('matches platform-neutral shortcut events for common commands', () => {
  expect(
    keyboardEventMatchesShortcut(
      { key: 'K', ctrlKey: true, metaKey: false, altKey: false, shiftKey: false },
      'commandPalette',
      'windows',
    ),
  ).toBe(true);
  expect(
    keyboardEventMatchesShortcut(
      { key: 's', ctrlKey: true, metaKey: false, altKey: false, shiftKey: true },
      'saveAll',
      'linux',
    ),
  ).toBe(true);
  expect(
    keyboardEventMatchesShortcut(
      { key: 'Tab', ctrlKey: true, metaKey: false, altKey: false, shiftKey: true },
      'previousTab',
      'windows',
    ),
  ).toBe(true);
  expect(
    keyboardEventMatchesShortcut(
      { key: 'ISO_Left_Tab', ctrlKey: true, metaKey: false, altKey: false, shiftKey: true },
      'previousTab',
      'linux',
    ),
  ).toBe(true);
  expect(
    keyboardEventMatchesShortcut(
      {
        key: 'ISO_Left_Tab',
        code: 'Tab',
        ctrlKey: true,
        metaKey: false,
        altKey: false,
        shiftKey: false,
      },
      'previousTab',
      'linux',
    ),
  ).toBe(true);
  expect(
    keyboardEventMatchesShortcut(
      {
        key: 'ISO_Left_Tab',
        code: 'Tab',
        ctrlKey: true,
        metaKey: false,
        altKey: false,
        shiftKey: false,
      },
      'nextTab',
      'linux',
    ),
  ).toBe(false);
  expect(
    keyboardEventMatchesShortcut(
      { key: 'k', ctrlKey: false, metaKey: true, altKey: false, shiftKey: false },
      'commandPalette',
      'mac',
    ),
  ).toBe(true);
});

/**
 * Covers the behavior where the app returns the executable action and disabled reason for a displayed shortcut.
 */
it('returns the executable action and disabled reason for a displayed shortcut', () => {
  const match = findKeyboardShortcutMatch(
    new globalThis.KeyboardEvent('keydown', { key: 's', ctrlKey: true }),
    {
      context: {
        ...workspaceContext,
        activeDocument: false,
      },
      platform: 'windows',
    },
  );

  expect(match?.definition.action).toBe('save');
  expect(match?.enabled).toBe(false);
  expect(match?.disabledReason).toBe('Open a project document before using document commands.');
});

/**
 * Covers the behavior where the app keeps native text editing shortcuts out of the app-level registry.
 */
it('keeps native text editing shortcuts out of the app-level registry', () => {
  expect(
    findKeyboardShortcutMatch(
      new globalThis.KeyboardEvent('keydown', { key: 'b', ctrlKey: true }),
      {
        context: workspaceContext,
        platform: 'windows',
      },
    )?.definition.action,
  ).toBe('toggleSidebar');

  const input = document.createElement('textarea');
  const event = new globalThis.KeyboardEvent('keydown', { key: 'b', ctrlKey: true });
  Object.defineProperty(event, 'target', { value: input });

  expect(
    findKeyboardShortcutMatch(event, {
      context: workspaceContext,
      platform: 'windows',
    }),
  ).toBeNull();
});

/**
 * Covers the behavior where the app lists shortcuts with their current availability.
 */
it('lists shortcuts with their current availability', () => {
  const shortcuts = listKeyboardShortcuts({
    context: {
      ...workspaceContext,
      aiConfigured: false,
    },
    platform: 'linux',
  });

  expect(shortcuts.find((shortcut) => shortcut.id === 'commandPalette')).toMatchObject({
    shortcut: 'Ctrl+K',
    enabled: true,
  });
  expect(shortcuts.find((shortcut) => shortcut.id === 'aiContinue')).toMatchObject({
    shortcut: 'Ctrl+Enter',
    enabled: false,
    disabledReason: 'Configure and validate a model profile before running AI commands.',
  });
});
