/**
 * Tests Density and typography preferences behavior for the settings feature. The cases
 * describe the expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app settings frontend behavior for Density And Typography Preferences.
 */
import { readFileSync } from 'node:fs';
import { afterEach, expect, it } from 'vitest';

import {
  applySettingsValues,
  createSettingsDefaultValues,
} from '../../app/storywriter-ui/settings';

afterEach(() => {
  document.documentElement.removeAttribute('style');
});

/**
 * Covers the behavior where the app applies density preferences across workspace chrome.
 */
it('applies density preferences across workspace chrome', () => {
  applySettingsValues({
    ...createSettingsDefaultValues(),
    'appearance.density': 'spacious',
  });

  const style = document.documentElement.style;
  expect(style.getPropertyValue('--tab-h')).toBe('42px');
  expect(style.getPropertyValue('--status-h')).toBe('28px');
});

/**
 * Covers the behavior where the app applies manuscript typography preferences to editor variables.
 */
it('applies manuscript typography preferences to editor variables', () => {
  applySettingsValues({
    ...createSettingsDefaultValues(),
    'editor.proseFont': 'jetbrains',
    'editor.fontSize': 20,
    'editor.lineHeight': 1.9,
    'editor.measure': 72,
  });

  const style = document.documentElement.style;
  expect(style.getPropertyValue('--prose-font')).toContain('JetBrains Mono');
  expect(style.getPropertyValue('--manuscript-font-size')).toBe('20px');
  expect(style.getPropertyValue('--manuscript-line-height')).toBe('1.9');
  expect(style.getPropertyValue('--prose-measure')).toBe('72ch');
});

/**
 * Covers the behavior where the app uses the line measure variable for the active manuscript editor column.
 */
it('uses the line measure variable for the active manuscript editor column', () => {
  const css = readFileSync('src/app/theme.css', 'utf8');
  const realProseRule = css.match(/\.real-prose\s*\{[^}]+\}/)?.[0] || '';

  expect(realProseRule).toContain('var(--prose-measure');
  expect(realProseRule).not.toContain('max-width: none');
});

/**
 * Covers the behavior where the app wraps the formatting toolbar instead of forcing a horizontal scrollbar on narrow
 * windows.
 */
it('wraps the formatting toolbar instead of forcing a horizontal scrollbar on narrow windows', () => {
  const css = readFileSync('src/app/theme.css', 'utf8');
  const toolbarRowRule = css.match(/\.editor-format-toolbar-row\s*\{[^}]+\}/)?.[0] || '';
  const toolbarRule = css.match(/\.formatted-markdown-toolbar\s*\{[^}]+\}/)?.[0] || '';

  expect(toolbarRowRule).toContain('overflow-x: hidden');
  expect(toolbarRule).toContain('flex-wrap: wrap');
});
