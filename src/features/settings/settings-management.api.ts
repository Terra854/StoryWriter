/** Desktop preferences always use native storage. Browser-only previews have a separate local store. */
import { invokeCommand } from '../../shared/api/tauriClient';
import type { AppSettings, SettingsResponse, SettingsValues } from './settings-management.types';

/** Existing browser-preview preferences are intentionally ignored by the desktop renderer. */
export const SETTINGS_STORAGE_KEY = 'storywriter.settings.values';

/** Detect the desktop bridge before any storage access, including on failed command calls. */
export function hasTauriRuntime(): boolean {
  return Boolean(
    (globalThis as typeof globalThis & { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__,
  );
}

/** Read only known browser preferences and reject corrupt data rather than overwriting it. */
export function loadLocalSettingsValues(defaults: SettingsValues): SettingsValues {
  const stored: unknown = JSON.parse(localStorage.getItem(SETTINGS_STORAGE_KEY) ?? '{}');
  if (!stored || typeof stored !== 'object' || Array.isArray(stored))
    throw new Error('Browser preferences are unreadable.');
  const result = { ...defaults };
  for (const [key, value] of Object.entries(stored)) {
    if (
      Object.prototype.hasOwnProperty.call(defaults, key) &&
      typeof value === typeof defaults[key]
    )
      result[key] = value;
  }
  return result;
}

/** Browser edits are acknowledged only after localStorage accepts the entire snapshot. */
export function persistLocalSettingsValues(values: SettingsValues): void {
  localStorage.setItem(SETTINGS_STORAGE_KEY, JSON.stringify(values));
}

/** Get the original application envelope so edits retain the endpoint and last project. */
export function readNativeSettings(): Promise<SettingsResponse> {
  return invokeCommand<SettingsResponse>('get_settings');
}

/** Keep the previous envelope intact. The command returns the durable, normalized choices. */
export function writeNativeSettings(settings: AppSettings): Promise<SettingsResponse> {
  return invokeCommand<SettingsResponse>('update_settings', { settings });
}

/** Reset one preferences group in the active runtime, surfacing failures to the caller. */
export async function resetAppSettingsGroup(
  group: string,
  defaults: SettingsValues,
): Promise<SettingsValues> {
  if (hasTauriRuntime()) {
    const response = await invokeCommand<SettingsResponse>('reset_settings_group', { group });
    return response.settings.values;
  }
  const values = loadLocalSettingsValues(defaults);
  for (const [key, value] of Object.entries(defaults))
    if (key.startsWith(group + '.')) values[key] = value;
  persistLocalSettingsValues(values);
  return values;
}
