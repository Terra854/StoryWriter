/**
 * Tests Settings management behavior for the settings feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app settings frontend behavior for Settings Management.
 */
import { expect, it } from 'vitest';

import {
  loadLocalSettingsValues,
  persistLocalSettingsValues,
  resetAppSettingsGroup,
  SETTINGS_STORAGE_KEY,
} from './settings-management.api';

/**
 * Stores the defaults value used by the Settings management workflow.
 */
const defaults = {
  'appearance.theme': 'dark',
  'appearance.density': 'comfortable',
  'editor.fontSize': 18,
};

/**
 * Covers the behavior where the app loads persisted local settings over defaults when Tauri is unavailable.
 */
it('loads persisted local settings over defaults when Tauri is unavailable', () => {
  localStorage.setItem(SETTINGS_STORAGE_KEY, JSON.stringify({ 'appearance.density': 'compact' }));

  expect(loadLocalSettingsValues(defaults)).toMatchObject({
    'appearance.theme': 'dark',
    'appearance.density': 'compact',
  });
});
/**
 * Covers the behavior where the app persists local settings for browser fallback and tests.
 */
it('persists local settings for browser fallback and tests', () => {
  persistLocalSettingsValues({ ...defaults, 'editor.fontSize': 20 });

  expect(JSON.parse(localStorage.getItem(SETTINGS_STORAGE_KEY) ?? '{}')).toMatchObject({
    'editor.fontSize': 20,
  });
});

/**
 * Covers the behavior where the app resets only one local settings group without changing other groups.
 */
it('resets only one local settings group without changing other groups', async () => {
  persistLocalSettingsValues({
    ...defaults,
    'appearance.density': 'compact',
    'editor.fontSize': 20,
  });

  const values = await resetAppSettingsGroup('appearance', defaults);

  expect(values).toMatchObject({
    'appearance.density': 'comfortable',
    'editor.fontSize': 20,
  });
});
