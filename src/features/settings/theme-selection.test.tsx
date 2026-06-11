/**
 * Tests Theme selection behavior for the settings feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app settings frontend behavior for Theme Selection.
 */
import { afterEach, expect, it } from 'vitest';

import {
  applySettingsValues,
  createSettingsDefaultValues,
} from '../../app/storywriter-ui/settings';

afterEach(() => {
  document.documentElement.removeAttribute('style');
});

/**
 * Covers the behavior where the app applies theme and accent preferences to app chrome variables.
 */
it('applies theme and accent preferences to app chrome variables', () => {
  applySettingsValues({
    ...createSettingsDefaultValues(),
    'appearance.theme': 'light',
    'appearance.accent': '#7aa9d6',
  });

  const style = document.documentElement.style;
  expect(style.getPropertyValue('--accent')).toBe('#7aa9d6');
  expect(style.getPropertyValue('--chrome-0')).toBe('#fafaf7');
  expect(style.getPropertyValue('--paper-bg')).toBe('#fff8e8');
});

/**
 * Covers the behavior where the app uses system theme without losing safe app colors.
 */
it('uses system theme without losing safe app colors', () => {
  applySettingsValues({
    ...createSettingsDefaultValues(),
    'appearance.theme': 'system',
  });

  expect(document.documentElement.style.getPropertyValue('--chrome-0')).toBeTruthy();
  expect(document.documentElement.style.getPropertyValue('--text-hi')).toBeTruthy();
});
