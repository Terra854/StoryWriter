/** Poll only the active project. The native service owns the schedule, timing and verified copies. */
import { useCallback, useEffect, useRef, useState } from 'react';
import { invokeCommand } from '../../shared/api/tauriClient';

/** Native paths stay on this device and are never written into a project. */
interface BackupStatus {
  schedule: {
    parent: string;
    last_success: number;
    last_folder: string;
    last_bytes?: number | null;
    schedule_id?: string | null;
  } | null;
  error: string | null;
  available_bytes?: number | null;
  retired_folder?: string | null;
  review?: {
    minimum: number | null;
    token: string;
    verified: number;
    protected: number;
    bytes: number;
    recoverable: number;
    candidates: { name: string; bytes: number }[];
  } | null;
}

/** Enabling always requires the writer's explicit destination choice. */
type BackupAction =
  | { action: 'check' | 'disable' }
  | { action: 'enable'; parent: string }
  | { action: 'preview_cleanup'; minimum: number | null }
  | { action: 'apply_cleanup'; minimum: number; token: string };

/** The storage preview reports file lengths, which exclude allocation and filesystem overhead. */
export function backupSize(bytes: number | null | undefined) {
  if (bytes == null || !Number.isFinite(bytes)) return 'unknown';
  if (bytes < 1024) return bytes.toLocaleString() + ' bytes';
  if (bytes < 1024 ** 2) return (bytes / 1024).toFixed(1) + ' KiB';
  if (bytes < 1024 ** 3) return (bytes / 1024 ** 2).toFixed(1) + ' MiB';
  return (bytes / 1024 ** 3).toFixed(1) + ' GiB';
}

/** Ignore stale responses after navigation and avoid overlapping polls during a slow copy. */
export function useDailyBackup(
  source: string | undefined,
  projectId: string | undefined,
  notify: (message: string, icon: string) => void,
) {
  const scope = JSON.stringify([source, projectId]);
  const [state, setState] = useState<{ scope: string; status: BackupStatus; busy: boolean }>();
  const pending = useRef<symbol | null>(null);
  const warned = useRef(false);
  const run = useCallback(
    async (action: BackupAction) => {
      if (!source || !projectId || pending.current) return;
      const token = Symbol();
      pending.current = token;
      const empty: BackupStatus = { schedule: null, error: null };
      setState((old) => ({ scope, status: old?.scope === scope ? old.status : empty, busy: true }));
      try {
        const status = await invokeCommand<BackupStatus | null>('project_backup_schedule', {
          request: { source, project_id: projectId, ...action },
        });
        if (pending.current !== token) return;
        // Older or unavailable desktop bridges can return null for an unknown command.
        // Never enqueue that value as a successful status, even briefly during recovery.
        if (
          !status ||
          status.schedule === undefined ||
          status.error === undefined ||
          (status.schedule !== null &&
            (typeof status.schedule?.parent !== 'string' ||
              typeof status.schedule?.last_folder !== 'string' ||
              !Number.isFinite(status.schedule?.last_success)))
        )
          throw Error('Daily backup status is unavailable. Try the desktop app again.');
        setState({ scope, status, busy: false });
        if (status.error && !warned.current)
          notify('Daily backup failed. Open Back up or restore to retry.', 'x');
        warned.current = !!status.error;
      } catch (error) {
        if (pending.current !== token) return;
        const detail = error instanceof Error ? error.message : String(error);
        setState((old) => ({
          scope,
          busy: false,
          status: {
            schedule: old?.scope === scope ? old.status.schedule : null,
            error: detail,
          },
        }));
        if (!warned.current) notify('Check automatic backups in Back up or restore.', 'x');
        warned.current = true;
      } finally {
        if (pending.current === token) pending.current = null;
      }
    },
    [source, projectId, scope, notify],
  );

  useEffect(() => {
    // Only the desktop has access to independent project copies.
    if (!source || !projectId || !('__TAURI_INTERNALS__' in window)) return;
    const check = () => void run({ action: 'check' });
    check();
    const timer = window.setInterval(check, 15 * 60 * 1000);
    return () => {
      window.clearInterval(timer);
      pending.current = null;
      warned.current = false;
    };
  }, [source, projectId, run]);

  return { run, current: state?.scope === scope ? state : undefined };
}

/** Share state with the workspace so a failure stays visible after a transient toast expires. */
export type DailyBackup = ReturnType<typeof useDailyBackup>;
