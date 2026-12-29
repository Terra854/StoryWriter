/** Explicitly attach local writing guidance to one approved request. No automatic defaults. */
import { useEffect, useState } from 'react';
import type { OpenDocumentTab } from '../../editor/multiple-document-tabs.types';
import type { ProjectWorkspace } from '../../workspace/projectWorkspace.types';
import { GuideEditor } from './editor';
import {
  guideKinds,
  newGuide,
  provenance,
  readLibrary,
  sourceChanged,
  updateLibrary,
  type Guide,
  type Library,
  type WritingGuideSelection,
} from './library';
import './writing-guides.css';

export type { WritingGuideSelection } from './library';

/** The caller owns one selection per request and clears it after submission or dismissal. */
interface Props {
  workspace: ProjectWorkspace;
  tabs?: readonly OpenDocumentTab[];
  selection: WritingGuideSelection | null;
  onChange: (selection: WritingGuideSelection | null) => void;
  disabled?: boolean;
}

/** Unmount private editor and library state when another project takes over the shell. */
export function WritingGuidePicker(props: Props) {
  const { project_id, root_path, resolved_root } = props.workspace;
  return <ProjectPicker key={JSON.stringify([project_id, root_path, resolved_root])} {...props} />;
}

/** Load only after authors open the control. The native side independently rechecks every
 * selected guide and its source at preview and dispatch, including external edits. */
function ProjectPicker({ workspace, tabs = [], selection, onChange, disabled }: Props) {
  const [library, setLibrary] = useState<Library | null>(null);
  const [editing, setEditing] = useState<Guide | null>(null);
  const [deleting, setDeleting] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const ids = selection?.ids ?? [];
  const invalid =
    library &&
    selection &&
    (library.version !== selection.version ||
      selection.ids.some((id) => {
        const guide = library.guides.find((item) => item.id === id);
        return (
          !guide ||
          (guide.reference && (!library.examples[id] || sourceChanged(guide.reference, tabs)))
        );
      }));

  // Never repoint prior consent at updated entries, including a recovered or dirty chapter.
  useEffect(() => {
    if (invalid) onChange(null);
  }, [invalid, onChange]);

  /** Prevent concurrent changes while keeping a failed edit available for copying or retry. */
  async function refresh(
    change?: { action: 'save'; guide: Guide } | { action: 'delete'; id: string },
  ) {
    if (busy) return;
    setBusy(true);
    setError('');
    if (change && selection) onChange(null);
    try {
      const result =
        change && library
          ? await updateLibrary(workspace, library.version, change)
          : await readLibrary(workspace);
      setLibrary(result);
      setEditing(null);
      setDeleting(null);
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
    }
  }

  /** A selected preset is never allowed to attach other entries implicitly. */
  function toggle(id: string) {
    if (!library) return;
    const next = ids.includes(id) ? ids.filter((item) => item !== id) : [...ids, id];
    onChange(next.length ? { version: library.version, ids: next } : null);
  }

  return (
    <details
      className="writing-guides"
      onToggle={(event) => {
        if (event.currentTarget.open && !editing && !deleting && !busy) void refresh();
      }}
    >
      <summary>Writing guides{ids.length ? ` · ${ids.length} attached` : ''}</summary>
      <fieldset className="ai-harness-card" disabled={busy || disabled}>
        <legend>For this request only</legend>
        <p>
          Saved in this project and its backups. Only checked entries go into the request preview.
          Examples also need their chapter in scope.
        </p>
        {busy && <p role="status">Updating writing guides…</p>}
        {error && <p role="alert">{error}</p>}
        {editing ? (
          <GuideEditor
            workspace={workspace}
            tabs={tabs}
            original={editing}
            example={library?.examples[editing.id]}
            onCancel={() => setEditing(null)}
            onSave={(guide) => void refresh({ action: 'save', guide })}
          />
        ) : (
          <>
            <div className="guide-actions">
              {library && (
                <button type="button" className="btn-ghost" onClick={() => setEditing(newGuide)}>
                  New guide
                </button>
              )}
              <button type="button" className="btn-ghost" onClick={() => void refresh()}>
                Refresh guides
              </button>
              {ids.length > 0 && (
                <button type="button" className="btn-ghost" onClick={() => onChange(null)}>
                  Clear attachments
                </button>
              )}
            </div>
            {library && !library.guides.length && <p>No writing guides yet.</p>}
            {library &&
              library.guides.map((guide) => {
                const checked = ids.includes(guide.id);
                const changed = guide.reference && sourceChanged(guide.reference, tabs);
                const stale = guide.reference && (!library.examples[guide.id] || changed);
                return (
                  <div className="guide-row" key={guide.id}>
                    <label className="guide-choice">
                      <input
                        type="checkbox"
                        checked={checked}
                        disabled={!!stale || (!checked && ids.length >= 8)}
                        onChange={() => toggle(guide.id)}
                      />
                      {guide.name}
                    </label>
                    <p>
                      {guideKinds[guide.kind]}
                      {guide.subject && ` · ${guide.subject}`} · Updated{' '}
                      <time dateTime={guide.updated_at}>
                        {new Date(guide.updated_at).toLocaleDateString()}
                      </time>
                    </p>
                    {guide.reference && (
                      <p>
                        {provenance(workspace, guide.reference)} ·{' '}
                        {changed
                          ? 'Save and refresh'
                          : stale
                            ? 'Stale source'
                            : 'Saved source verified'}
                      </p>
                    )}
                    {guide.instructions && <p className="guide-text">{guide.instructions}</p>}
                    {guide.reference && !stale && (
                      <blockquote>{library.examples[guide.id]}</blockquote>
                    )}
                    <div className="guide-actions">
                      {deleting === guide.id ? (
                        <>
                          <span>Remove this guide?</span>
                          <button
                            type="button"
                            className="btn-ghost"
                            onClick={() => void refresh({ action: 'delete', id: guide.id })}
                          >
                            Confirm removal
                          </button>
                          <button
                            type="button"
                            className="btn-ghost"
                            onClick={() => setDeleting(null)}
                          >
                            Keep
                          </button>
                        </>
                      ) : (
                        <>
                          <button
                            type="button"
                            className="btn-ghost"
                            aria-label={`Edit ${guide.name}`}
                            onClick={() => {
                              setDeleting(null);
                              setEditing(guide);
                            }}
                          >
                            Edit
                          </button>
                          <button
                            type="button"
                            className="btn-ghost"
                            aria-label={`Remove ${guide.name}`}
                            onClick={() => setDeleting(guide.id)}
                          >
                            Remove
                          </button>
                        </>
                      )}
                    </div>
                  </div>
                );
              })}
            {ids.length >= 8 && <p>Up to eight entries per request.</p>}
          </>
        )}
      </fieldset>
    </details>
  );
}
