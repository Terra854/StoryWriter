// Compare local work with saved text in a keyboard-modal dialog. Export never consumes the draft.
import { useEffect, useRef, useState } from 'react';
import { save } from '@tauri-apps/plugin-dialog';
import { invokeCommand } from '../../shared/api/tauriClient';
import type { EditorDraft } from './edit-manuscript-text.api';
import { resolveMerge, type MergeChoice, type MergePlan } from './conflict-merge';
import './draft-review.css';

/** A conflict compares the live edit against a fresh read. Recovery compares a private snapshot. */
export interface DraftReview {
  draft: EditorDraft;
  saved: EditorDraft | null;
  conflict?: boolean;
  plan?: MergePlan | null;
  world?: { facts: number; citations: number };
  readError?: string;
}

/** The parent checks generation and identity again before applying a reviewed choice. */
export function DraftReviewDialog({
  review,
  projectPath,
  canRestore,
  onChoice,
}: {
  review: DraftReview;
  projectPath?: string;
  canRestore: boolean;
  onChoice: (
    action: 'restore' | 'discard' | 'defer' | 'reload' | 'merge',
    choices?: MergeChoice[],
  ) => Promise<void>;
}) {
  const ref = useRef<InstanceType<typeof window.HTMLDialogElement>>(null);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const [choices, setChoices] = useState<MergeChoice[]>([]);
  const { draft, saved, conflict } = review;
  const preview = review.plan ? resolveMerge(review.plan, choices) : null;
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
      {!conflict && draft.origin && projectPath && draft.origin !== projectPath && (
        <p role="note">
          This draft came from a different folder. You are comparing it with {projectPath}. A moved
          project and a separate copy can share an identity. Save All reports stay with the original
          folder. Compare the text below before restoring, or save a separate copy if you are
          unsure.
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
      {review.world && saved && (
        <p>
          Saved metadata{' '}
          {draft.metadataVersion === saved.metadataVersion ? 'is unchanged' : 'changed'}. Fact
          records {draft.factsVersion === saved.factsVersion ? 'are unchanged' : 'changed'} (
          {review.world.facts} facts, {review.world.citations} citations). The merged draft keeps
          saved metadata and facts. Source quotations are checked when you open it.
        </p>
      )}
      {conflict && review.plan && (
        <div className="draft-merge">
          {review.plan.regions.map((region) => (
            <fieldset key={region.index} disabled={busy}>
              <legend>
                {region.line
                  ? 'Choose a version at original line ' + region.line
                  : 'Choose the entry title'}
              </legend>
              <div className="draft-columns">
                {(['saved', 'draft'] as const).map((side) => (
                  <label key={side}>
                    <input
                      type="radio"
                      name={'region-' + region.index}
                      checked={choices[region.index] === side}
                      onChange={() =>
                        setChoices((prior) => {
                          const next = prior.slice();
                          next[region.index] = side;
                          return next;
                        })
                      }
                    />
                    {side === 'saved' ? ' Use saved' : ' Use draft'}
                    <pre>{region[side] || '(Delete this passage)'}</pre>
                  </label>
                ))}
              </div>
            </fieldset>
          ))}
          {preview ? (
            <>
              {review.world && <p>Entry title · {preview.title}</p>}
              <label>
                Merged preview
                <textarea readOnly value={preview.content} />
              </label>
              <p>
                Opening this version replaces the draft and starts a new undo history. The saved
                file stays unchanged until you save or resume editing.
              </p>
            </>
          ) : (
            <p>Choose a version for each passage to preview the combined draft.</p>
          )}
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
            <button
              disabled={busy || !saved?.diskVersion}
              onClick={() => void run(() => onChoice('reload'))}
            >
              Discard edits and reload
            </button>
            {review.plan && (
              <button
                className="primary"
                disabled={busy || !preview}
                onClick={() => void run(() => onChoice('merge', choices))}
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
