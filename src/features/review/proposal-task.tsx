/** Save an author's chosen proposal as private work, without carrying over editor authority. */
import { useEffect, useRef, useState, type ComponentRef } from 'react';
import type { SelectionAiSuggestion } from '../ai/selection-ai-actions.types';
import type { OpenDocumentTab } from '../editor/multiple-document-tabs.types';
import { newReviewItem, type ReviewLibrary } from './library';
import { reviewTarget } from './review-target';
import { useDraftSession, useSurfaceDraft } from '../workspace/private-drafts';

/** A retry must address the same proposal without making its model text an identifier. */
async function proposalKey(parts: unknown[]) {
  const data = new globalThis.TextEncoder().encode(JSON.stringify(parts));
  const hash = await globalThis.crypto.subtle.digest('SHA-256', data);
  return (
    'suggestion-' +
    Array.from(new Uint8Array(hash), (b) => b.toString(16).padStart(2, '0')).join('')
  );
}

/** Imported prose is a reference only. Never retain a callback, operation or approval token. */
export function ProposalTask({
  tab,
  suggestion,
  library,
  onSaved,
  onClose,
}: {
  tab: OpenDocumentTab;
  suggestion: SelectionAiSuggestion;
  library: ReviewLibrary;
  onSaved: () => void;
  onClose: () => void;
}) {
  const ref = useRef<ComponentRef<'dialog'>>(null);
  const [index, setIndex] = useState(0);
  const [note, setNote] = useState('');
  const markDraft = useSurfaceDraft(!!note, 'Suggestion review task');
  const session = useDraftSession();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const h = suggestion.hunks[index];
  const target =
    h.originalText.length <= 4000
      ? reviewTarget(tab, { start: h.rangeStart, end: h.rangeEnd, text: h.originalText })
      : null;
  const changed = tab.content.slice(h.rangeStart, h.rangeEnd) !== h.originalText;
  const body = [note.trim(), 'Proposed text', h.replacementText || '(Delete selection)']
    .filter(Boolean)
    .join('\n\n');
  useEffect(() => {
    const el = ref.current;
    el?.showModal();
    return () => el?.close();
  }, []);
  async function save() {
    if (!tab.storyId || !tab.documentId || changed || busy || !library.data) return;
    setBusy(true);
    const finish = session.beginWrite();
    try {
      const key = await proposalKey([
        tab.storyId,
        tab.documentId,
        suggestion.id,
        h.id,
        h.rangeStart,
        h.rangeEnd,
        h.replacementText,
      ]);
      if (!ref.current?.open) return;
      const item = {
        ...newReviewItem(tab.storyId, 'task'),
        document_id: tab.documentId,
        title: 'Review ' + suggestion.title.slice(0, 140),
        body,
        origin: 'suggestion',
        origin_key: key,
        category: 'AI suggestion',
        provenance: 'Pending suggestion · reference only',
      };
      if ((await library.save({ action: 'save_item', item, target })) && ref.current?.open)
        onSaved();
    } catch {
      setError('Could not prepare the review task. Try again.');
    } finally {
      finish();
      setBusy(false);
    }
  }
  return (
    <dialog
      className="modal ai-operation-review editorial-proposal"
      ref={ref}
      aria-label="Save suggestion as task"
      onInputCapture={markDraft}
      onCancel={(event) => {
        event.preventDefault();
        if (!busy) onClose();
      }}
      onKeyDown={(e) => e.stopPropagation()}
    >
      <header className="modal-head">
        <h2>Save suggestion as task</h2>
      </header>
      <div className="modal-body">
        <p>
          {tab.title} · Keep a private copy for review. This leaves the pending edit and manuscript
          unchanged.
        </p>
        {suggestion.hunks.length > 1 && (
          <label className="field">
            Change
            <select
              disabled={busy}
              value={index}
              onChange={(e) => setIndex(Number(e.target.value))}
            >
              {suggestion.hunks.map((part, i) => (
                <option key={part.id} value={i}>
                  Change {i + 1}
                </option>
              ))}
            </select>
          </label>
        )}
        {target ? (
          <>
            <h3>Linked passage</h3>
            <pre>{target.quote}</pre>
          </>
        ) : (
          <p>This task will refer to the chapter without attaching a passage.</p>
        )}
        <h3>Proposed text</h3>
        <pre>{h.replacementText || '(Delete selection)'}</pre>
        <label className="field">
          Review note
          <textarea
            rows={3}
            disabled={busy}
            value={note}
            onChange={(e) => setNote(e.target.value)}
          />
        </label>
        {body.length > 16000 && (
          <p role="alert">
            Too long for a task. Choose a shorter proposal or write a separate note.
          </p>
        )}
        {changed && <p role="alert">The draft changed. Review the suggestion again.</p>}
        {(library.error || error) && (
          <p role="alert">
            {error || library.error}{' '}
            <button type="button" disabled={busy} onClick={library.refresh}>
              Refresh notebook
            </button>
          </p>
        )}
      </div>
      <footer className="modal-foot">
        <button className="btn" disabled={busy} onClick={onClose}>
          Cancel
        </button>
        <button
          className="btn primary"
          disabled={
            busy ||
            library.busy ||
            !library.data ||
            !!library.error ||
            changed ||
            body.length > 16000
          }
          onClick={() => void save()}
        >
          Save task
        </button>
      </footer>
    </dialog>
  );
}
