/** Offer a separate local copy when a pending save cannot reconcile with changed files. */
import { useState } from 'react';
import { open } from '@tauri-apps/plugin-dialog';
import { invokeCommand } from '../../shared/api/tauriClient';

/** Opening the copy is a separate navigation choice after the copy has been verified. */
export function PendingSaveRescue({
  projectPath,
  onDismiss,
  onOpenCopy,
}: {
  projectPath: string;
  onDismiss: () => void;
  onOpenCopy?: (path: string) => void;
}) {
  const [busy, setBusy] = useState(false);
  const [copy, setCopy] = useState('');
  const [error, setError] = useState('');
  const rescue = async () => {
    if (busy) return;
    setBusy(true);
    setError('');
    try {
      const folder = await open({
        directory: true,
        multiple: false,
        title: 'Choose a folder outside the original project',
      });
      if (typeof folder === 'string')
        setCopy(
          await invokeCommand<string>('rescue_pending_save', {
            projectPath,
            destinationParent: folder,
          }),
        );
    } catch (err: unknown) {
      setError(String(err));
    } finally {
      setBusy(false);
    }
  };
  return (
    <div className="modal-backdrop">
      <section
        className="modal"
        role="dialog"
        aria-modal="true"
        aria-labelledby="rescue-save-heading"
        onKeyDown={(event) => {
          if (event.key === 'Escape' && !busy) {
            event.stopPropagation();
            onDismiss();
          }
          if (event.key === 'Tab') {
            const buttons =
              event.currentTarget.querySelectorAll<HTMLElement>('button:not(:disabled)');
            const first = buttons.item(0),
              last = buttons.item(buttons.length - 1);
            if (
              first &&
              last &&
              ((event.shiftKey && event.target === first) ||
                (!event.shiftKey && event.target === last))
            ) {
              event.preventDefault();
              (event.shiftKey ? last : first).focus();
            }
          }
        }}
        style={{ width: 'min(540px,92vw)', overflowWrap: 'anywhere' }}
      >
        <div className="modal-head">
          <h2 id="rescue-save-heading">Interrupted save</h2>
        </div>
        <div className="modal-body">
          <p>
            StoryWriter could not finish an earlier save in {projectPath}. The original files and
            pending changes are still separate.
          </p>
          <p>
            Choose an outside folder to copy the saved project files. The copy keeps the interrupted
            changes in <code>.rescue/.pending-editor-save</code> for comparison. Opening the copy
            will not apply those changes.
          </p>
          {error && (
            <p role="alert" className="world-entry-error">
              {error}
            </p>
          )}
          <p role="status">
            {busy ? 'Preparing rescue copy…' : copy ? 'Rescue copy saved in ' + copy : ''}
          </p>
        </div>
        <div className="modal-foot">
          <button type="button" autoFocus className="btn" disabled={busy} onClick={onDismiss}>
            Close
          </button>
          {!copy && (
            <button
              type="button"
              className="btn primary"
              disabled={busy}
              onClick={() => void rescue()}
            >
              Create rescue copy
            </button>
          )}
          {copy && onOpenCopy && (
            <button type="button" className="btn primary" onClick={() => onOpenCopy(copy)}>
              Open rescue copy
            </button>
          )}
        </div>
      </section>
    </div>
  );
}
