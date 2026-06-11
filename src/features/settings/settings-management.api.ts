/**
 * Wraps Tauri command calls for Settings management. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';

import type { AppSettings, SettingsResponse, SettingsValues } from './settings-management.types';

/**
 * Calls the backend command for SETTINGS STORAGE KEY and returns a typed frontend result.
 */
export const SETTINGS_STORAGE_KEY = 'storywriter.settings.values';

/**
 * Performs the load Local Settings Values operation used by the Settings management workflow.
 */
export function loadLocalSettingsValues(defaults: SettingsValues): SettingsValues {
  try {
    if (typeof localStorage === 'undefined') return { ...defaults };
    const stored = JSON.parse(localStorage.getItem(SETTINGS_STORAGE_KEY) || '{}') as SettingsValues;
    return { ...defaults, ...stored };
  } catch {
    return { ...defaults };
  }
}

/**
 * Performs the persist Local Settings Values operation used by the Settings management
 * workflow.
 */
export function persistLocalSettingsValues(values: SettingsValues): void {
  try {
    if (typeof localStorage === 'undefined') return;
    localStorage.setItem(SETTINGS_STORAGE_KEY, JSON.stringify(values));
  } catch {
    // The current session still uses in-memory settings if browser storage is unavailable.
  }
}

/** Calls the backend command that performs the load app settings values workflow. */
export async function loadAppSettingsValues(defaults: SettingsValues): Promise<SettingsValues> {
  if (!hasTauriRuntime()) return loadLocalSettingsValues(defaults);

  try {
    const response = await invokeCommand<SettingsResponse>('get_settings');
    const values = { ...defaults, ...(response.settings.values ?? {}) };
    persistLocalSettingsValues(values);
    return values;
  } catch {
    return loadLocalSettingsValues(defaults);
  }
}

/** Calls the backend command that performs the persist app settings values workflow. */
export async function persistAppSettingsValues(
  values: SettingsValues,
): Promise<SettingsResponse | null> {
  persistLocalSettingsValues(values);
  if (!hasTauriRuntime()) return null;

  try {
    return await invokeCommand<SettingsResponse>('update_settings', {
      settings: appSettingsFromValues(values),
    });
  } catch {
    return null;
  }
}

/** Calls the backend command that performs the reset app settings group workflow. */
export async function resetAppSettingsGroup(
  group: string,
  defaults: SettingsValues,
): Promise<SettingsValues> {
  if (!hasTauriRuntime()) {
    const prefix = `${group}.`;
    const current = loadLocalSettingsValues(defaults);
    const next = { ...current };
    Object.entries(defaults).forEach(([key, value]) => {
      if (key.startsWith(prefix)) next[key] = value;
    });
    persistLocalSettingsValues(next);
    return next;
  }

  try {
    const response = await invokeCommand<SettingsResponse>('reset_settings_group', { group });
    const values = { ...defaults, ...(response.settings.values ?? {}) };
    persistLocalSettingsValues(values);
    return values;
  } catch {
    return loadLocalSettingsValues(defaults);
  }
}

/**
 * Performs the app Settings From Values operation used by the Settings management workflow.
 */
function appSettingsFromValues(values: SettingsValues): AppSettings {
  return {
    ai_endpoint_url: 'http://localhost:8080',
    active_theme: String(values['appearance.theme'] || 'dark'),
    last_project_path: null,
    values,
  };
}

/**
 * Performs the has Tauri Runtime operation used by the Settings management workflow.
 */
function hasTauriRuntime(): boolean {
  return (
    typeof globalThis !== 'undefined' &&
    Boolean(
      (globalThis as typeof globalThis & { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__,
    )
  );
}
