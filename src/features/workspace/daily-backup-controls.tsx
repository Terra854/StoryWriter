/** Configure independent copies of saved files for the current project folder. */
import { useId } from 'react';
import type { DailyBackup } from './daily-backup';
import { BackupStorage } from './backup-storage';

/** The dialog owns the destination picker. Opening or closing this panel changes modes. */
interface DailyControlsProps {
  daily: DailyBackup;
  parent: string;
  disabled: boolean;
  expanded: boolean;
  onToggle: () => void;
}

/** Show only verified schedule details until the native copy succeeds. */
export function DailyBackupControls({
  daily,
  parent,
  disabled,
  expanded,
  onToggle,
}: DailyControlsProps) {
  const { current, run } = daily;
  const saved = current?.status.schedule;
  const region = useId();
  const status = current?.busy
    ? 'Updating…'
    : current?.status.error
      ? 'Needs attention'
      : saved
        ? 'On'
        : current
          ? 'Off'
          : 'Checking…';
  return (
    <section className="daily-backup">
      <button
        type="button"
        className="btn-ghost"
        aria-expanded={expanded}
        aria-controls={region}
        disabled={disabled}
        onClick={onToggle}
      >
        Daily backups · {status}
      </button>
      <div id={region} hidden={!expanded}>
        {expanded && (
          <>
            <p>
              Make a verified copy of saved files now and every 24 hours while this project is open.
              Overdue copies run on reopening. Choose a trusted folder, preferably on another drive.
              Copies remain until you remove them.
            </p>
            {saved && (
              <>
                <p>
                  Daily copies in <strong>{saved.parent}</strong>
                </p>
                <p>
                  Last verified {new Date(saved.last_success * 1000).toLocaleString()} ·{' '}
                  {saved.last_folder}
                </p>
                <BackupStorage
                  key={saved.schedule_id ?? saved.last_folder}
                  daily={daily}
                  disabled={disabled}
                />
              </>
            )}
            {current?.status.error && <p role="alert">{current.status.error}</p>}
            {!parent && (
              <p>
                Choose a destination folder above to{' '}
                {saved ? 'change the schedule' : 'enable daily backups'}.
              </p>
            )}
            <div className="daily-actions">
              {(!saved || parent) && (
                <button
                  type="button"
                  className="btn-primary"
                  disabled={disabled || !parent || !current}
                  onClick={() => void run({ action: 'enable', parent })}
                >
                  {saved
                    ? 'Update daily backups and back up now'
                    : 'Enable daily backups and back up now'}
                </button>
              )}
              {current?.status.error && (
                <button
                  className="btn-ghost"
                  type="button"
                  disabled={disabled}
                  onClick={() => void run({ action: 'check' })}
                >
                  Retry check
                </button>
              )}
              {(saved || current?.status.error) && (
                <button
                  className="btn-ghost"
                  type="button"
                  disabled={disabled}
                  onClick={() => void run({ action: 'disable' })}
                >
                  Turn off daily backups
                </button>
              )}
            </div>
            <button className="btn-ghost" type="button" disabled={disabled} onClick={onToggle}>
              Return to manual backup
            </button>
          </>
        )}
      </div>
    </section>
  );
}
