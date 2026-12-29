/** Edit a single local guide, with a saved-chapter range picker for reference examples. */
import { useState } from 'react';
import type { OpenDocumentTab } from '../../editor/multiple-document-tabs.types';
import type { ProjectWorkspace } from '../../workspace/projectWorkspace.types';
import {
  guideKinds,
  provenance,
  readPassage,
  sourceChanged,
  type Guide,
  type Passage,
  type Reference,
} from './library';

/** Mounted only on explicit edit. Cancelling the edit unmounts any full source text. */
export function GuideEditor({
  workspace,
  tabs,
  original,
  example,
  onSave,
  onCancel,
}: {
  workspace: ProjectWorkspace;
  tabs: readonly OpenDocumentTab[];
  original: Guide;
  example?: string;
  onSave: (guide: Guide) => void;
  onCancel: () => void;
}) {
  const [draft, setDraft] = useState(original);
  const [quote, setQuote] = useState(example);
  const [source, setSource] = useState<
    (Passage & Pick<Reference, 'story_id' | 'document_id'>) | null
  >(null);
  const [reading, setReading] = useState(false);
  const [error, setError] = useState('');
  const passage = draft.kind === 'passage';
  const stale = draft.reference && (sourceChanged(draft.reference, tabs) || !quote);
  const valid =
    draft.name.trim() &&
    (draft.kind !== 'voice' || draft.subject.trim()) &&
    (passage ? !stale && draft.reference && quote?.trim() : draft.instructions.trim());

  /** Selecting a new chapter immediately discards the old attachment, even on read failure. */
  async function chooseChapter(value: string) {
    setSource(null);
    setQuote(undefined);
    setDraft((current) => ({ ...current, reference: null }));
    setError('');
    if (!value) return;
    const [story_id, document_id] = JSON.parse(value) as [string, string];
    setReading(true);
    try {
      const read = await readPassage(workspace, story_id, document_id);
      setSource({ story_id, document_id, ...read });
    } catch (reason) {
      setError(String(reason));
    } finally {
      setReading(false);
    }
  }

  return (
    <div className="guide-editor">
      <label>
        Guide type
        <select
          value={draft.kind}
          disabled={reading}
          onChange={(event) => {
            const kind = event.target.value as Guide['kind'];
            setDraft({ ...draft, kind, reference: null, subject: '' });
            setSource(null);
            setQuote(undefined);
            setError('');
          }}
        >
          {Object.entries(guideKinds).map(([key, label]) => (
            <option key={key} value={key}>
              {label}
            </option>
          ))}
        </select>
      </label>
      <label>
        Guide name
        <input
          value={draft.name}
          maxLength={100}
          onChange={(event) => setDraft({ ...draft, name: event.target.value })}
        />
      </label>
      {['voice', 'narrator', 'passage'].includes(draft.kind) && (
        <label>
          {draft.kind === 'voice' ? 'Character' : 'Speaker or viewpoint (optional)'}
          <input
            value={draft.subject}
            maxLength={100}
            onChange={(event) => setDraft({ ...draft, subject: event.target.value })}
          />
        </label>
      )}
      <label>
        {passage ? 'What to notice (optional)' : 'Directions'}
        <textarea
          rows={3}
          maxLength={4000}
          value={draft.instructions}
          onChange={(event) => setDraft({ ...draft, instructions: event.target.value })}
        />
      </label>
      {passage && (
        <>
          <label>
            Saved chapter
            <select
              disabled={reading}
              value={source ? JSON.stringify([source.story_id, source.document_id]) : ''}
              onChange={(event) => void chooseChapter(event.target.value)}
            >
              <option value="">{reading ? 'Loading chapter…' : 'Choose a chapter'}</option>
              {workspace.documents.map((doc) => {
                const key = JSON.stringify([doc.story_id, doc.id]);
                const dirty = sourceChanged({ story_id: doc.story_id, document_id: doc.id }, tabs);
                return (
                  <option key={key} value={key} disabled={dirty}>
                    {workspace.stories.find((story) => story.id === doc.story_id)?.name ??
                      doc.story_id}{' '}
                    · {doc.title}
                    {dirty ? ' (save first)' : ''}
                  </option>
                );
              })}
            </select>
          </label>
          {source && (
            <label>
              Select an example in the saved text
              <textarea
                readOnly
                rows={6}
                value={source.content}
                onSelect={(event) => {
                  const { selectionStart: start, selectionEnd: end, value } = event.currentTarget;
                  const allowed = end > start && end - start <= 4000;
                  setError(end - start > 4000 ? 'Select up to 4,000 characters.' : '');
                  setQuote(allowed ? value.slice(start, end) : undefined);
                  setDraft({
                    ...draft,
                    reference: allowed
                      ? {
                          story_id: source.story_id,
                          document_id: source.document_id,
                          disk_version: source.disk_version,
                          start,
                          end,
                        }
                      : null,
                  });
                }}
              />
            </label>
          )}
          {draft.reference && <p>{provenance(workspace, draft.reference)}</p>}
          {stale ? (
            <p role="alert">Save the chapter and select the example again.</p>
          ) : (
            quote && <blockquote>{quote}</blockquote>
          )}
          {error && <p role="alert">{error}</p>}
        </>
      )}
      <div className="guide-actions">
        <button
          type="button"
          className="btn-primary"
          disabled={!valid || reading}
          onClick={() => onSave(draft)}
        >
          Save guide
        </button>
        <button type="button" className="btn-ghost" onClick={onCancel}>
          Cancel
        </button>
      </div>
    </div>
  );
}
