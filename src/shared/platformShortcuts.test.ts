/**
 * Tests Platform Shortcuts behavior for the shared frontend feature. The cases describe the
 * expected contract for future changes to preserve.
 */
import { expect, it } from 'vitest';

import { shortcutLabel } from './platformShortcuts';

/**
 * Covers the behavior where the app uses Windows command labels instead of macOS symbols.
 */
it('uses Windows command labels instead of macOS symbols', () => {
  expect(shortcutLabel('commandPalette', 'windows')).toBe('Ctrl+K');
  expect(shortcutLabel('settings', 'windows')).toBe('Ctrl+,');
  expect(shortcutLabel('quit', 'windows')).toBe('Alt+F4');
});

/**
 * Covers the behavior where the app uses Linux command labels instead of macOS symbols.
 */
it('uses Linux command labels instead of macOS symbols', () => {
  expect(shortcutLabel('commandPalette', 'linux')).toBe('Ctrl+K');
  expect(shortcutLabel('findProject', 'linux')).toBe('Ctrl+Shift+F');
  expect(shortcutLabel('quit', 'linux')).toBe('Ctrl+Q');
});

/**
 * Covers the behavior where the app preserves macOS labels on macOS.
 */
it('preserves macOS labels on macOS', () => {
  expect(shortcutLabel('commandPalette', 'mac')).toBe('⌘K');
  expect(shortcutLabel('settings', 'mac')).toBe('⌘,');
});
