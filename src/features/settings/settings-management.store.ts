/** One application preference queue. Only a successful native response changes runtime behavior. */
import { create } from 'zustand';
import {
  hasTauriRuntime,
  loadLocalSettingsValues,
  persistLocalSettingsValues,
  readNativeSettings,
  writeNativeSettings,
} from './settings-management.api';
import type { AppSettings, SettingsResponse, SettingsValues } from './settings-management.types';

/** Manual and Off both keep private draft protection without automatic project saves. */
export type AutosaveMode = 'off' | 'after-delay' | 'focus-change' | 'manual';

/** Pending values belong to the form. Acknowledged values belong to the editor. */
interface PreferenceState {
  defaults: SettingsValues;
  desktop: boolean;
  acknowledged: AppSettings | null;
  pending: SettingsValues;
  warnings: string[];
  phase: 'idle' | 'loading' | 'saving' | 'ready' | 'error';
  error: string | null;
  initialize: (defaults: SettingsValues) => void;
  edit: (changes: SettingsValues) => void;
  retry: () => void;
  discard: () => void;
  dismissWarnings: () => void;
}

/** Neither a native command failure nor a broken bridge may activate a browser copy. */
function failure(reason: unknown): string {
  return reason instanceof Error
    ? reason.message
    : String(reason || 'Preference storage is unavailable.');
}

/** A malformed command reply cannot count as a successful write. */
function checked(response: SettingsResponse): SettingsResponse {
  if (
    !response?.settings?.values ||
    !Array.isArray(response.warnings) ||
    typeof response.settings.values['privacy.localOnly'] !== 'boolean'
  ) {
    throw new Error('Could not verify native privacy settings.');
  }
  return response;
}

/** Coalesce rapid edits behind the one outstanding acknowledgement, retaining the latest value per key. */
export const settingsStore = create<PreferenceState>((set, get) => {
  const failed = (error: unknown) => set({ phase: 'error', error: failure(error) });

  // Browser preview writes are synchronous. Desktop writes stay serialized even
  // when a slider changes repeatedly, the dialog closes, or the project changes.
  const drain = async () => {
    const { acknowledged, pending } = get();
    if (!acknowledged || !Object.keys(pending).length) return;
    set({ phase: 'saving', error: null });
    try {
      let response: SettingsResponse;
      if (get().desktop) {
        // Native storage merges this patch under its write lock. Replaying a stale
        // snapshot could undo a privacy choice just made in another window.
        response = checked(await writeNativeSettings({ ...acknowledged, values: pending }));
      } else {
        const next = { ...acknowledged, values: { ...acknowledged.values, ...pending } };
        persistLocalSettingsValues(next.values);
        response = { settings: next, warnings: [] };
      }
      const remaining = { ...get().pending };
      for (const [key, value] of Object.entries(pending)) {
        if (remaining[key] === value) delete remaining[key];
      }
      const saving = Object.keys(remaining).length > 0;
      set({
        acknowledged: response.settings,
        pending: remaining,
        phase: saving ? 'saving' : 'ready',
        warnings: [...new Set([...get().warnings, ...response.warnings])],
      });
      if (saving) void drain();
    } catch (error) {
      failed(error);
    }
  };

  const load = async (defaults: SettingsValues) => {
    const desktop = get().desktop || hasTauriRuntime();
    set({ phase: 'loading', error: null, defaults, desktop });
    try {
      const response = desktop
        ? checked(await readNativeSettings())
        : {
            settings: {
              ai_endpoint_url: '',
              active_theme: 'dark',
              last_project_path: null,
              values: loadLocalSettingsValues(defaults),
            },
            warnings: [],
          };
      // Menu actions can arrive before native startup resolves. Publish the
      // latest edit only after the authoritative envelope has been loaded.
      const queued = Object.keys(get().pending).length > 0;
      set({
        phase: queued ? 'saving' : 'ready',
        acknowledged: response.settings,
        warnings: response.warnings,
      });
      if (queued) void drain();
    } catch (error) {
      failed(error);
    }
  };

  return {
    defaults: {},
    desktop: false,
    acknowledged: null,
    pending: {},
    warnings: [],
    phase: 'idle',
    error: null,
    initialize: (defaults) => {
      if (get().phase === 'idle') void load(defaults);
    },
    edit: (changes) => {
      const { acknowledged, phase, pending } = get();
      if (!acknowledged && phase !== 'loading') return;
      set({
        pending: { ...pending, ...changes },
        warnings: phase === 'ready' ? [] : get().warnings,
      });
      if (phase === 'ready') void drain();
    },
    retry: () => {
      const { phase, defaults, acknowledged } = get();
      if (phase !== 'error') return;
      if (acknowledged) void drain();
      else void load(defaults);
    },
    dismissWarnings: () => set({ warnings: [] }),
    discard: () => {
      if (get().phase === 'error' && get().acknowledged)
        set({ pending: {}, error: null, phase: 'ready' });
    },
  };
});

/** Until startup succeeds, the editor must never infer permission for an automatic write. */
export function useAcknowledgedAutosave(): AutosaveMode {
  return settingsStore((state) => {
    const mode = state.acknowledged?.values['general.autosave'];
    return mode === 'after-delay' || mode === 'focus-change' || mode === 'off' ? mode : 'manual';
  });
}
