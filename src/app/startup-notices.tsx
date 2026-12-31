/** Persistent safety warnings remain available when the author switches projects. */
import { settingsStore } from '../features/settings/settings-management.store';
import './startup-notices.css';

/** Keep raw filesystem errors, paths and settings out of the shell's recovery messages. */
export function StartupNotices({ closeFailed, retry }: { closeFailed: boolean; retry: () => void }) {
  const unavailable = settingsStore((state) => state.phase === 'error' && !state.acknowledged);
  const legacy = settingsStore((state) =>
    state.warnings.some((warning) => warning.startsWith('Earlier temporary storage')),
  );
  if (!closeFailed && !unavailable && !legacy) return null;
  return (
    <aside className="startup-notices" role="alert" aria-label="Desktop safeguards">
      {closeFailed && (
        <div>
          Window close protection is unavailable. Save your work and use File → Quit.
          <button className="btn" onClick={retry}>Retry close protection</button>
        </div>
      )}
      {unavailable && (
        <div>
          Preferences could not load. Save manually. Review storage in Settings.
          <button className="btn" onClick={() => settingsStore.getState().retry()}>
            Retry preferences
          </button>
        </div>
      )}
      {legacy && (
        <div>
          Earlier temporary storage detected. Check your settings before enabling autosave or models.
        </div>
      )}
    </aside>
  );
}
