// Compare local work with saved text in a keyboard-modal dialog. Export never consumes the draft.
import { useEffect, useRef, useState } from 'react';
import { save } from '@tauri-apps/plugin-dialog';
import { invokeCommand } from '../../shared/api/tauriClient';
import type { EditorDraft } from './edit-manuscript-text.api';
import './draft-review.css';

/** A conflict compares the live edit against a fresh read. Recovery compares a private snapshot. */
export interface DraftReview {
  draft: EditorDraft;
  saved: EditorDraft | null;
  conflict?: boolean;
  /** Undefined or null means the current comparison has no safe automated merge. */
  merged?: string | null;
  readError?: string;
}

/** The parent checks generation and identity again before applying a reviewed choice. */
export function DraftReviewDialog({
  review,
  canRestore,
  onChoice,
}: {
  review: DraftReview;
  canRestore: boolean;
  onChoice: (action: 'restore' | 'discard' | 'defer' | 'reload' | 'merge') => Promise<void>;
}) {
  const ref = useRef<InstanceType<typeof window.HTMLDialogElement>>(null);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const { draft, saved, conflict } = review;
  useEffect(() => {
    const node = ref.current;
    if (node?.showModal) node.showModal();
    else node?.setAttribute('open', '');
    return () => node?.close?.();
  }, []);
  /** Keep the dialog available for retry when the native picker or storage fails. */
  async function run(action: () => Promise<void>) {
    setBusy(true);
    setError('');
    try {
      await action();
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
    }
  }
  /** Export only the reviewed text into a destination chosen by the author. */
  async function copy() {
    const path = await save({
      defaultPath: 'Recovered draft.md',
      filters: [{ name: 'Markdown', extensions: ['md'] }],
    });
    if (!path) return;
    await invokeCommand('save_draft_copy', { path, content: draft.content });
    setError('Saved a separate Markdown copy. Your draft is still available.');
  }
  return (
    <dialog
      className="draft-review"
      ref={ref}
      aria-labelledby="draft-review-heading"
      onCancel={(event) => {
        event.preventDefault();
        if (!busy) void onChoice('defer');
      }}
      onKeyDown={(event) => event.stopPropagation()}
    >
      <h2 id="draft-review-heading">
        {conflict ? 'Review save conflict' : 'Recover editor draft'}
      </h2>
      {draft.diskVersion !== saved?.diskVersion && (
        <p>The disk version changed. Review both versions before continuing.</p>
      )}
      {!conflict && (
        <p>
          {draft.origin
            ? 'Private copy from ' + draft.origin
            : 'Older copy with unverified project identity. Check the contents carefully.'}{' '}
          {draft.recordedAt}
        </p>
      )}
      <div className="draft-columns">
        <label>
          Saved · {saved?.title}
          <textarea
            readOnly
            value={saved?.content ?? review.readError ?? 'Unable to read the saved document.'}
          />
        </label>
        <label>
          Draft · {draft.title}
          <textarea readOnly value={draft.content} />
        </label>
      </div>
      {conflict && review.merged != null && (
        <div className="draft-merge">
          <label>
            Merged preview
            <textarea readOnly value={review.merged} />
          </label>
          <p>
            The edits affect separate lines. Opening this version replaces the draft and starts a
            new undo history. The saved file stays unchanged until you save or resume editing.
          </p>
        </div>
      )}
      <p>
        {conflict
          ? 'Save a separate copy before reloading if you need to keep your edits.'
          : canRestore
            ? 'Restore opens the draft for editing. The saved version stays unchanged until you save.'
            : 'The editor has new work. Save it before restoring this draft.'}
      </p>
      {error && <p role="status">{error}</p>}
      <footer>
        <button disabled={busy} onClick={() => void onChoice('defer')}>
          Review later
        </button>
        <button disabled={busy} onClick={() => void run(copy)}>
          Save separate copy…
        </button>
        {conflict ? (
          <>
            <button disabled={busy || !saved} onClick={() => void run(() => onChoice('reload'))}>
              Discard edits and reload
            </button>
            {review.merged != null && (
              <button
                className="primary"
                disabled={busy}
                onClick={() => void run(() => onChoice('merge'))}
              >
                Open merged draft
              </button>
            )}
          </>
        ) : (
          <>
            <button disabled={busy} onClick={() => void run(() => onChoice('discard'))}>
              Discard recovery copy
            </button>
            <button
              className="primary"
              disabled={busy || !canRestore}
              onClick={() => void run(() => onChoice('restore'))}
            >
              Restore draft
            </button>
          </>
        )}
      </footer>
    </dialog>
  );
}
