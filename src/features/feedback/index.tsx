/** Inspect one reader file locally and add only checked comments to the current chapter’s notebook. */
import { useLayoutEffect, useRef, useState } from 'react';
import { usePrivateDraft } from '../workspace/private-drafts';
import { open } from '@tauri-apps/plugin-dialog';
import { invokeCommand } from '../../shared/api/tauriClient';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import type { OpenDocumentTab } from '../editor/multiple-document-tabs.types';
import type { ReviewLibrary } from '../review/library';
import type { FeedbackSource, FeedbackPreview, FeedbackRow } from './types';
import './feedback.css';

/** The shared notebook owns the project version and reports write conflicts to the shell. */
interface Props {
  workspace: ProjectWorkspace;
  tab: OpenDocumentTab | null;
  library: ReviewLibrary;
}

/** Quotes are literal matches in the saved chapter. Uncertain locations never become highlights. */
const locationText: Record<FeedbackRow['location'], string> = {
  exact: 'Exact passage',
  missing: 'Quote not found · chapter note only',
  ambiguous: 'Repeated quote · chapter note only',
  chapter: 'Chapter note',
};

/** A reviewer can return to a chapter after navigating. Rebinding the chapter invalidates consent. */
export function FeedbackPanel({ workspace, tab, library }: Props) {
  if (!tab || tab.kind !== 'manuscript' || !tab.storyId || !tab.documentId)
    return <p>Open the chapter you want to review.</p>;
  if (tab.dirty || tab.saving || !tab.diskVersion)
    return <p>Save this chapter before matching reader comments.</p>;
  const target = {
    story_id: tab.storyId,
    document_id: tab.documentId,
    disk_version: tab.diskVersion,
  };
  return (
    <FeedbackIntake
      key={JSON.stringify([
        workspace.project_id,
        workspace.resolved_root,
        workspace.root_path,
        target,
        tab.undoLifetime,
      ])}
      workspace={workspace}
      library={library}
      title={tab.title}
      target={target}
      scope={JSON.stringify([tab.undoLifetime, tab.generation, tab.diskVersion])}
    />
  );
}

/** Keep the import token and selected rows in memory only, bound to their exact open chapter. */
interface IntakeDraft {
  reviewer: string;
  path: string;
  result?: { source: FeedbackSource; version: string; preview: FeedbackPreview; scope: string };
  selected?: string[];
}

/** The source path is local to this project session and never persisted with feedback. */
function FeedbackIntake({
  workspace,
  library,
  target,
  title,
  scope,
}: Pick<Props, 'workspace' | 'library'> & {
  target: Pick<FeedbackSource, 'story_id' | 'document_id' | 'disk_version'>;
  title: string;
  scope: string;
}) {
  const [draft, setDraft, clearSubmitted] = usePrivateDraft<IntakeDraft>(
    JSON.stringify(['feedback', workspace.project_id, workspace.resolved_root, workspace.root_path,
      target.story_id, target.document_id]),
    'Reader feedback',
  );
  const reviewer = draft?.reviewer ?? '';
  const path = draft?.path ?? '';
  const result = draft?.result?.scope === scope ? draft.result : null;
  const selected = result ? draft?.selected ?? [] : [];
  const mounted = useRef(false);
  useLayoutEffect(() => {
    mounted.current = true;
    return () => { mounted.current = false; };
  }, []);
  const [error, setError] = useState('');
  const [message, setMessage] = useState('');
  const [busy, setBusy] = useState(false);
  const blocked = busy || library.busy || !library.data;
  const changed = !!result && result.version !== library.data?.version;
  const existing = new Set(
    library.data?.items.filter((item) => item.origin === 'feedback').map((item) => item.origin_key),
  );

  /** A fresh source or reviewer requires a fresh preview before importing. */
  function reset() {
    setError('');
    setMessage('');
  }

  /** No row is preselected, even when it matches an exact unique passage. */
  async function review(choose: boolean) {
    if (blocked || !library.data) return;
    setBusy(true);
    setError('');
    try {
      const chosen = choose
        ? await open({
            multiple: false,
            directory: false,
            filters: [{ name: 'Reader feedback', extensions: ['docx', 'txt', 'json'] }],
          })
        : path;
      if (!mounted.current || !chosen || typeof chosen !== 'string') return;
      reset();
      setDraft({ reviewer, path: chosen });
      const source = { ...target, path: chosen, reviewer: reviewer.trim() };
      const preview = await invokeCommand<FeedbackPreview>('preview_editorial_feedback', {
        request: {
          project_path: workspace.root_path,
          project_id: workspace.project_id,
          resolved_root: workspace.resolved_root,
          source,
        },
      });
      if (mounted.current)
        setDraft({ reviewer, path: chosen, result: { preview, source, version: library.data.version, scope } });
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
    }
  }

  /** The service rechecks the file, saved chapter, duplicate keys and notebook atomically. */
  async function add() {
    if (!result || !selected.length || changed || blocked) return;
    setBusy(true);
    try {
      const change = {
        action: 'import_feedback' as const,
        import: { source: result.source, token: result.preview.token, ids: selected },
      };
      if (await (library.saveDraft?.(change, clearSubmitted) ?? library.save(change))) {
        clearSubmitted();
        reset();
        setMessage(
          `Added ${selected.length} ${selected.length === 1 ? 'note' : 'notes'} to the notebook. The chapter is unchanged.`,
        );
      }
    } finally {
      setBusy(false);
    }
  }

  return (
    <section className="feedback-panel" aria-label="Reader feedback">
      <h3>Reader feedback</h3>
      <p>
        Review comments for <strong>{title}</strong>. Adding a note leaves manuscript text
        unchanged.
      </p>
      <details>
        <summary>Supported files</summary>
        <p>
          Choose a Word document with comments, a UTF-8 text file for one chapter note, or a JSON
          file with up to 100 notes. For JSON, only the note text is required.
        </p>
        <pre>
          {JSON.stringify(
            {
              notes: [
                {
                  reviewer: 'Name',
                  quote: 'Exact words',
                  note: 'Reader comment',
                  date: '2026-01-01',
                },
              ],
            },
            null,
            2,
          )}
        </pre>
        <p>
          Word files can be up to 16 MiB. Text and JSON files can be up to 1 MiB. Keep comments
          within 16,000 characters and quotes within 4,000.
        </p>
      </details>
      <label>
        Reviewer if missing
        <input
          value={reviewer}
          maxLength={200}
          placeholder="Reader"
          disabled={blocked}
          onChange={(e) => {
            reset();
            const value = e.target.value;
            setDraft(value || path ? { reviewer: value, path } : null);
          }}
        />
      </label>
      <div className="feedback-actions">
        {draft && !result && (
          <button type="button" className="btn" disabled={blocked} onClick={() => {
            reset();
            setDraft(null);
          }}>Discard feedback draft</button>
        )}
        <button type="button" className="btn" disabled={blocked} onClick={() => void review(true)}>
          Choose feedback file
        </button>
        {path && (
          <button
            type="button"
            className="btn"
            disabled={blocked}
            onClick={() => void review(false)}
          >
            Refresh preview
          </button>
        )}
      </div>
      {busy && <p role="status">Checking reader feedback…</p>}
      {error && <p role="alert">{error}</p>}
      {message && <p role="status">{message}</p>}
      {result && (
        <>
          <strong>{result.preview.source}</strong>
          {result.preview.warnings.map((warning) => (
            <p key={warning}>{warning}</p>
          ))}
          {changed && (
            <p role="alert">The notebook changed. Refresh the preview before adding feedback.</p>
          )}
          <p>
            {selected.length} of {result.preview.rows.length} selected
          </p>
          {result.preview.rows.map((row, index) => {
            const duplicate = existing.has(row.id) || row.duplicate;
            const checked = !duplicate && selected.includes(row.id);
            return (
              <article className="feedback-row" key={index}>
                <label>
                  <input
                    type="checkbox"
                    disabled={duplicate || blocked || changed}
                    checked={checked}
                    aria-label={`Add note ${index + 1} from ${row.reviewer}`}
                    onChange={() =>
                      setDraft({ reviewer, path, result, selected:
                        checked ? selected.filter((id) => id !== row.id) : [...selected, row.id] })
                    }
                  />
                  <b>{row.reviewer}</b>
                  {row.date && <span>{row.date}</span>}
                </label>
                <small>
                  {existing.has(row.id)
                    ? 'Already in the notebook'
                    : row.duplicate
                      ? 'Duplicate in file'
                      : locationText[row.location]}
                </small>
                {row.quote && <blockquote>{row.quote}</blockquote>}
                <p>{row.note}</p>
              </article>
            );
          })}
          <div className="feedback-actions">
            <button
              type="button"
              className="btn primary"
              disabled={blocked || changed || !selected.length}
              onClick={() => void add()}
            >
              Add selected notes
            </button>
            <button
              type="button"
              className="btn"
              disabled={busy}
              onClick={() => {
                reset();
                setDraft(reviewer ? { reviewer, path: '' } : null);
              }}
            >
              Discard preview
            </button>
          </div>
        </>
      )}
    </section>
  );
}
