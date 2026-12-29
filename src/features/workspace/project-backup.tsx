/** Manual and daily backups and independent restores share a native modal. */
import { open } from '@tauri-apps/plugin-dialog';
import { type ComponentRef, useEffect, useRef, useState } from 'react';
import { invokeCommand } from '../../shared/api/tauriClient';
import { backupSize, type DailyBackup } from './daily-backup';
import { DailyBackupControls } from './daily-backup-controls';
import './project-backup.css';

/** Home offers restore even when the original project is no longer available. */
interface BackupProps {
  projectPath?: string;
  projectId?: string;
  resolvedRoot?: string;
  dirty?: boolean;
  daily?: DailyBackup;
  onClose: () => void;
}

/** Returned only after all files are checked and a new directory is published. */
interface CopySummary {
  path: string;
  files: number;
  bytes: number;
  project_id: string;
  available_bytes?: number | null;
}

/** A suggested name is editable, and never an instruction to overwrite an existing copy. */
function defaultFolder(restore: boolean) {
  return restore
    ? 'Recovered project'
    : 'StoryWriter backup ' +
        new Date().toISOString().slice(0, 19).replace(/:/g, '-').replace('T', ' ');
}

/** Keep the original workspace open throughout both operations, including after a failure. */
export function ProjectBackupDialog({
  projectPath,
  projectId,
  resolvedRoot,
  dirty,
  daily,
  onClose,
}: BackupProps) {
  const dialog = useRef<ComponentRef<'dialog'>>(null);
  const [restore, setRestore] = useState(!projectPath);
  const [backup, setBackup] = useState('');
  const [parent, setParent] = useState('');
  const [name, setName] = useState(() => defaultFolder(!projectPath));
  const [manualBusy, setBusy] = useState(false);
  const busy = manualBusy || !!daily?.current?.busy;
  const [dailyExpanded, setDailyExpanded] = useState<boolean>();
  const [message, setMessage] = useState('');
  const [result, setResult] = useState<CopySummary>();
  // Only one copy action is available while configuring a daily destination.
  const showingDaily = !!daily && !restore && (dailyExpanded ?? !!daily.current?.status.error);
  const source = restore ? backup : projectPath;
  const validName =
    !!name && name.trim() === name && !name.endsWith('.') && !/[\\/:*?"<>|]/.test(name);

  useEffect(() => {
    const node = dialog.current!;
    const previous = document.activeElement;
    if (node.showModal) node.showModal();
    else node.setAttribute('open', '');
    return () => {
      node.close?.();
      if (previous instanceof HTMLElement && previous.isConnected && previous !== document.body)
        previous.focus();
      else document.querySelector<HTMLElement>('[role="menubar"] [role="menuitem"]')?.focus();
    };
  }, []);

  /** Leave both choices untouched if the author cancels a native directory picker. */
  async function choose(sourcePicker: boolean) {
    setBusy(true);
    setMessage('');
    try {
      const path = await open({
        directory: true,
        multiple: false,
        title: sourcePicker ? 'Choose backup folder' : 'Choose destination folder',
      });
      if (path) {
        if (showingDaily) setDailyExpanded(true);
        (sourcePicker ? setBackup : setParent)(path);
      }
    } catch {
      setMessage('Could not open the local folder picker. Try again in the desktop app.');
    } finally {
      setBusy(false);
    }
  }

  /** Acknowledgement is deliberately separate from the initial request and native validation. */
  async function copy() {
    if (busy || !source || !parent || !validName) return;
    if (!restore && (!projectId || !resolvedRoot)) {
      setMessage('Reopen the project to confirm its location before backing up.');
      return;
    }
    setBusy(true);
    setMessage('');
    try {
      setResult(
        await invokeCommand<CopySummary>(
          restore ? 'restore_project_backup' : 'create_project_backup',
          {
            request: {
              source,
              destination_parent: parent,
              folder_name: name,
              ...(!restore && { project_id: projectId, resolved_root: resolvedRoot }),
            },
          },
        ),
      );
    } catch (error) {
      setMessage(error instanceof Error ? error.message : String(error));
    } finally {
      setBusy(false);
    }
  }

  return (
    <dialog
      className="modal project-backup"
      ref={dialog}
      aria-labelledby="project-backup-title"
      onCancel={(event) => {
        event.preventDefault();
        if (!busy) onClose();
      }}
      onKeyDown={(event) => {
        if (event.key === 'Escape') {
          event.preventDefault();
          if (!busy) onClose();
        }
      }}
    >
      <header className="modal-head">
        <h2 id="project-backup-title">
          {restore ? 'Restore a project backup' : 'Back up this project'}
        </h2>
      </header>
      <section className="modal-body">
        {result ? (
          <p role="status">
            {result.files} files verified in <strong>{result.path}</strong>. Saved content totals{' '}
            {backupSize(result.bytes)}. Available space is {backupSize(result.available_bytes)}.{' '}
            {restore
              ? 'Use Open project to open the restored folder.'
              : 'Keep this folder intact for restoration.'}
          </p>
        ) : (
          <>
            {projectPath && (
              <button
                className="btn-ghost"
                type="button"
                disabled={busy}
                onClick={() => {
                  setRestore(!restore);
                  setDailyExpanded(false);
                  setName(defaultFolder(!restore));
                  setMessage('');
                  setParent('');
                }}
              >
                {restore ? 'Back up this project' : 'Restore from a backup'}
              </button>
            )}
            <p>
              Backups contain saved writing, world entries, links, timeline, review decisions,
              revision history and recoverable deleted work.
            </p>
            <p>
              Private drafts, app settings, credentials, caches, diagnostic captures and exports are
              excluded. Anyone with access to the backup folder can read the saved files.
            </p>
            {!restore && dirty && (
              <p className="project-backup-warning">
                Unsaved changes are excluded. Save all documents first to include your latest edits.
              </p>
            )}
            {restore && (
              <div>
                <button
                  type="button"
                  className="btn-ghost"
                  disabled={busy}
                  onClick={() => void choose(true)}
                >
                  Choose backup folder
                </button>
                {backup && <p>{backup}</p>}
              </div>
            )}
            <p>
              Choose a location outside {restore ? 'the backup' : 'this project'}. A new folder will
              be created. Existing folders are never replaced.
            </p>
            <div>
              <button
                type="button"
                className="btn-ghost"
                disabled={busy}
                onClick={() => void choose(false)}
              >
                Choose destination folder
              </button>
              {parent && <p>{parent}</p>}
            </div>
            {!restore && daily && (
              <DailyBackupControls
                daily={daily}
                parent={parent}
                disabled={busy}
                expanded={showingDaily}
                onToggle={() => {
                  setDailyExpanded(!showingDaily);
                  setMessage('');
                  if (showingDaily) setParent('');
                }}
              />
            )}
            {!showingDaily && (
              <>
                <label>
                  New folder name
                  <input
                    disabled={busy}
                    value={name}
                    onChange={(event) => setName(event.target.value)}
                    aria-invalid={!validName}
                  />
                </label>
                {!validName && (
                  <p>Enter one folder name without path separators or a trailing period.</p>
                )}
              </>
            )}
            {busy && <p role="status">Waiting for the desktop operation to finish…</p>}
            {message && <p role="alert">{message}</p>}
          </>
        )}
      </section>
      <footer className="modal-foot">
        <button type="button" className="btn-ghost" disabled={busy} onClick={onClose}>
          Close
        </button>
        {!result && !showingDaily && (
          <button
            type="button"
            className="btn-primary"
            disabled={busy || !source || !parent || !validName}
            onClick={() => void copy()}
          >
            {restore ? 'Restore project' : 'Create backup'}
          </button>
        )}
      </footer>
    </dialog>
  );
}
