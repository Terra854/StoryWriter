/** Close decisions must stay above any open native planning or recovery modal. */
import { useLayoutEffect, useRef, type ComponentRef, type ReactNode } from 'react';
import './leave-dialog.css';

/** The first button is always the safe, non-destructive choice. Native focus management
 * returns to the underlying dialog when the author cancels a nested close request. */
export function LeaveDialog({
  titleId,
  onCancel,
  children,
}: {
  titleId: string;
  onCancel?: () => void;
  children: ReactNode;
}) {
  const ref = useRef<ComponentRef<'dialog'>>(null);
  useLayoutEffect(() => {
    const dialog = ref.current!;
    if (dialog.showModal) dialog.showModal();
    else dialog.setAttribute('open', '');
    dialog.querySelector('button')?.focus();
    return () => dialog.close?.();
  }, []);
  return (
    <dialog
      className="modal leave-dialog"
      ref={ref}
      aria-modal="true"
      aria-labelledby={titleId}
      onCancel={(event) => {
        event.preventDefault();
        onCancel?.();
      }}
    >
      {children}
    </dialog>
  );
}

/** A private form cannot be saved implicitly. Discard only authorizes leaving once all
 * manuscript prompts, project reads and disk operations have also succeeded. */
export function PrivateDraftDialog({
  labels,
  saving,
  onCancel,
  onDiscard,
}: {
  labels: string[];
  saving: boolean;
  onCancel: () => void;
  onDiscard: () => void;
}) {
  return (
    <LeaveDialog titleId="private-draft-title" onCancel={onCancel}>
      <div className="modal-head">
        <h2 id="private-draft-title">
          {saving ? 'A private save is in progress' : 'Discard unsaved private drafts?'}
        </h2>
      </div>
      <div className="modal-body">
        {saving ? (
          <p>Wait for the save to finish, then try again.</p>
        ) : (
          <>
            <p>
              {labels.length} unfinished {labels.length === 1 ? 'form' : 'forms'} ·{' '}
              {[...new Set(labels)].join(', ')}
            </p>
            <p>
              Keep editing to save your work in the original form. Leaving will discard these
              drafts.
            </p>
          </>
        )}
      </div>
      <div className="modal-foot">
        <button type="button" className="btn-ghost" onClick={onCancel}>
          Keep editing
        </button>
        {!saving && (
          <button type="button" className="btn-primary" onClick={onDiscard}>
            Discard drafts
          </button>
        )}
      </div>
    </LeaveDialog>
  );
}
