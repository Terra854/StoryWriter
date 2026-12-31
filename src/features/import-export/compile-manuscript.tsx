/** Compile one story into an approved local reading copy, keeping editor drafts and project order intact. */
import {
  type ComponentRef,
  type ReactNode,
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from 'react';
import { open } from '@tauri-apps/plugin-dialog';
import { Icon } from '../../app/storywriter-ui/icons';
import { invokeCommand } from '../../shared/api/tauriClient';
import type { PublishingDialogProps } from './project-content';
import { runPublishing } from './publishing-job';
import { PdfPreview } from './pdf-preview';
import { BookDetails, BookLayout } from './compile-profile';
import { CompileChapters } from './compile-chapters';
import {
  formats,
  type Format,
  type Review,
  type ChapterChoice,
  type SavedProfile,
  type Profile,
  type ProofSpan,
} from './compile-types';
import { StoryPreflight } from '../preflight';
import { useReviewLibrary } from '../review/library';
import './compile-manuscript.css';

/** Each owner gets fresh controls, destination and review state, including when switching projects. */
export function CompileManuscriptDialog(props: PublishingDialogProps) {
  return (
    <ChooseStory key={JSON.stringify([props.projectPath, props.workspace.project_id])} {...props} />
  );
}

/** The first selected owner is always an actual story. An empty project never implies all stories. */
function ChooseStory(props: PublishingDialogProps) {
  const { workspace } = props;
  const [preferred, select] = useState(workspace.active_story_id);
  const story =
    workspace.stories.find((s) => s.id === preferred)?.id ?? workspace.stories[0]?.id ?? '';
  return <CompileStory key={story} {...props} story={story} select={select} />;
}

/** A discarded or superseded review cannot be used for another action or project. */
function discard(token: string) {
  void invokeCommand('discard_manuscript', { token }).catch(() => undefined);
}

/** A local suggestion only. Final destination checks and exclusive creation belong to the desktop. */
function suggestedName(title: string, format: Format) {
  const leaf = Array.from(title.replace(/[\\/:*?"<>|]/g, '-').trim())
    .slice(0, 52)
    .join('')
    .replace(/^[. ]+/, '')
    .replace(/[. ]+$/, '');
  const safe =
    !leaf || /^(con|prn|aux|nul|clock\$|com\d|lpt\d)(\.|$)/i.test(leaf) ? 'Manuscript' : leaf;
  return safe + '.' + format;
}

type Step = 'Chapters' | 'Book details' | 'Layout' | 'Preview';
type Action = 'review' | 'publish' | 'saving' | 'choosing';

/** Never interpret prose as HTML. Clip formatting to the mounted proof page before rendering. */
function styledPage(text: string, offset: number, styles: ProofSpan[]) {
  const parts: ReactNode[] = [];
  let cursor = 0;
  for (const span of styles) {
    if (span.start >= offset + text.length) break;
    if (span.end <= offset) continue;
    const start = Math.max(cursor, span.start - offset);
    const end = Math.min(text.length, span.end - offset);
    if (start >= end) continue;
    if (cursor < start) parts.push(text.slice(cursor, start));
    let fragment: ReactNode = text.slice(start, end);
    if (span.code) fragment = <code>{fragment}</code>;
    if (span.strike) fragment = <s>{fragment}</s>;
    if (span.italic) fragment = <em>{fragment}</em>;
    if (span.bold) fragment = <strong>{fragment}</strong>;
    parts.push(
      <span
        key={start}
        className={span.heading ? 'compile-heading' : undefined}
        data-level={span.heading}
      >
        {fragment}
      </span>,
    );
    cursor = end;
  }
  parts.push(text.slice(cursor));
  return parts;
}

/** Mount one bounded proof at a time. All sections together reproduce the exact reviewed text. */
function TextProof({ text, styles }: { text: string; styles?: ProofSpan[] }) {
  const [index, setIndex] = useState(0);
  const sections = useMemo(() => {
    const parts: { text: string; offset: number }[] = [];
    let start = 0;
    while (start + 32768 < text.length) {
      let end = start + 32768;
      const block = text.slice(start, end);
      const newline = block.lastIndexOf('\n');
      const boundary = newline >= 16384 ? newline : block.lastIndexOf(' ');
      if (boundary >= 16384) end = start + boundary + 1;
      // Avoid splitting a surrogate pair or a CRLF when a single line has no good break point.
      else if (
        (text.charCodeAt(end - 1) >= 0xd800 && text.charCodeAt(end - 1) <= 0xdbff) ||
        (text[end - 1] === '\r' && text[end] === '\n')
      )
        end--;
      parts.push({ text: text.slice(start, end), offset: start });
      start = end;
    }
    parts.push({ text: text.slice(start), offset: start });
    return parts;
  }, [text]);
  return (
    <>
      {sections.length > 1 && (
        <div className="compile-inline compile-pages">
          <button
            type="button"
            className="btn-action"
            disabled={index === 0}
            onClick={() => setIndex(index - 1)}
          >
            Previous section
          </button>
          <span aria-live="polite">
            Section {index + 1} of {sections.length}
          </span>
          <button
            type="button"
            className="btn-action"
            disabled={index === sections.length - 1}
            onClick={() => setIndex(index + 1)}
          >
            Next section
          </button>
        </div>
      )}
      <pre className="compile-proof" tabIndex={0}>
        {styles?.length
          ? styledPage(sections[index].text, sections[index].offset, styles)
          : sections[index].text}
      </pre>
    </>
  );
}

/** Handle approval and cancellation at the same boundary as the currently displayed edition. */
function CompileStory({
  workspace,
  projectPath,
  story,
  select,
  tabs,
  onSaveAll,
  onClose,
}: PublishingDialogProps & { story: string; select: (owner: string) => void }) {
  const dialog = useRef<ComponentRef<'dialog'>>(null);
  const panel = useRef<HTMLDivElement>(null);
  const active = useRef<InstanceType<typeof window.AbortController> | null>(null);
  const [step, setStep] = useState<Step>('Chapters');
  const [format, setFormat] = useState<Format>('md');
  const [saved, setSaved] = useState<SavedProfile | null>(null);
  const [reload, setReload] = useState(0);
  const [review, setReview] = useState<Review | null>(null);
  const [usingSaved, setUsingSaved] = useState(false);
  const [pdfReady, setPdfReady] = useState(false);
  const [acknowledged, setAcknowledged] = useState(false);
  const [folder, setFolder] = useState('');
  const [name, setName] = useState('');
  const [busy, setBusy] = useState<Action | null>(null);
  const [error, setError] = useState('');
  const [status, setStatus] = useState('');
  // Read any private work only for the local review. Never add it to the publication request.
  const notebook = useReviewLibrary(workspace, step === 'Preview' && !!review);
  const project = workspace.project_id;
  const owner = { project_path: projectPath, project_id: project, story_id: story };
  const documents = workspace.documents
    .filter((doc) => doc.story_id === story)
    .sort((a, b) => a.display_order - b.display_order);
  const [order, setOrder] = useState<ChapterChoice[]>(() =>
    documents.map((document) => ({ document, included: true, subset: null })),
  );
  const current = new Map(documents.map((doc) => [doc.id, doc]));
  const items = order.map((row) => ({
    ...row,
    document: current.get(row.document.id) ?? row.document,
  }));
  const ownersChanged =
    items.length !== current.size || items.some((row) => !current.has(row.document.id));
  const chosen = items.filter((row) => row.included);
  const selected = new Set(chosen.map((row) => row.document.id));
  const openChapters = tabs.filter(
    (t) => t.kind === 'manuscript' && t.storyId === story && t.documentId,
  );
  const dirty = new Set(openChapters.filter((t) => t.dirty).map((t) => t.documentId!));
  const versions = new Map(openChapters.map((t) => [t.documentId!, t.diskVersion]));
  const guarded = chosen.some((item) => !item.subset && versions.get(item.document.id));
  const unsaved = chosen.filter((row) => dirty.has(row.document.id));
  const saving = openChapters.some((t) => t.saving && selected.has(t.documentId!));
  // Only selected tabs may invalidate a decision to use the saved version. The document inventory
  // also catches a save, removal or reorder while an asynchronous review is still in flight.
  const freshness = JSON.stringify([
    documents.map((d) => [d.id, d.title, d.updated_at, d.status, d.display_order]),
    openChapters
      .filter((t) => selected.has(t.documentId!))
      .map((t) => [t.id, t.generation, t.diskVersion, t.dirty, t.saving, t.reloadEpoch]),
  ]);
  const previous = useRef(freshness);
  const approved = useRef<string | null>(null);

  useEffect(() => {
    const node = dialog.current!;
    const origin = document.activeElement;
    if (node.showModal) node.showModal();
    else node.setAttribute('open', '');
    return () => {
      active.current?.abort();
      active.current = null;
      if (approved.current) discard(approved.current);
      node.close?.();
      if (origin instanceof HTMLElement && origin.isConnected && origin !== document.body)
        origin.focus();
      else document.querySelector<HTMLElement>('[role="menubar"] [role="menuitem"]')?.focus();
    };
  }, []);
  useEffect(() => {
    if (!story) return;
    let current = true;
    void invokeCommand<SavedProfile>('load_publication_profile', {
      request: { project_path: projectPath, project_id: project, story_id: story },
    })
      .then((result) => {
        if (current) setSaved(result);
      })
      .catch((reason) => {
        if (current) setError(String(reason));
      });
    return () => {
      current = false;
    };
  }, [projectPath, project, story, reload]);
  useEffect(() => {
    if (panel.current) {
      panel.current.scrollTop = 0;
      if (step === 'Preview') panel.current.focus();
    }
  }, [step]);
  useLayoutEffect(() => {
    // The launching button disappears while a job runs. Keep a keyboard target through both transitions.
    const node = dialog.current;
    if (!node?.open) return;
    if (busy === 'review' || busy === 'publish')
      node.querySelector<HTMLElement>('.compile-cancel')?.focus();
    else if (!node.contains(document.activeElement)) panel.current?.focus();
  }, [busy]);
  useLayoutEffect(() => {
    if (previous.current === freshness) return;
    previous.current = freshness;
    if (!approved.current && busy !== 'review') return;
    active.current?.abort();
    if (approved.current) discard(approved.current);
    approved.current = null;
    setReview(null);
    setStep('Chapters');
    setStatus('');
    setError('A selected source changed. Review the manuscript again before publishing.');
  }, [freshness, busy]);

  /** Starting another proposal or changing a choice clears all prior sharing consent. */
  function reset() {
    if (approved.current) discard(approved.current);
    approved.current = null;
    setReview(null);
    setAcknowledged(false);
    setUsingSaved(false);
    setPdfReady(false);
    setStatus('');
    setError('');
    if (step === 'Preview') setStep('Chapters');
  }

  /** A detached project ignores responses. If publication already committed, report its actual path. */
  async function perform(
    action: Action,
    message: string,
    work: (signal: InstanceType<typeof window.AbortSignal>) => Promise<void>,
  ) {
    if (active.current) return;
    const controller = new window.AbortController();
    active.current = controller;
    setBusy(action);
    setError('');
    setStatus(message);
    try {
      await work(controller.signal);
    } catch (reason) {
      if (active.current === controller) {
        if (action === 'publish') reset();
        if (controller.signal.aborted) setStatus('Operation cancelled.');
        else {
          setStatus('');
          setError(String(reason));
        }
      }
    } finally {
      if (active.current === controller) {
        active.current = null;
        setBusy(null);
      }
    }
  }

  /** Save is a deliberate action. A newer draft requires a separate fresh review after it settles. */
  function saveAll() {
    void perform('saving', 'Saving open documents…', async (signal) => {
      const ok = await onSaveAll();
      if (signal.aborted) return;
      if (!ok)
        throw Error(
          'Could not save all documents. Resolve the affected edits or review a saved copy.',
        );
      setStatus('Save finished. Check the selection and review again.');
    });
  }
  /** Persist only on explicit request, carrying the version the author loaded for this story. */
  function saveProfile(profile: Profile) {
    if (!saved) return;
    reset();
    void perform('saving', 'Saving publication settings…', async (signal) => {
      const result = await invokeCommand<SavedProfile>('save_publication_profile', {
        request: { ...owner, profile, version: saved.version },
      });
      if (signal.aborted) return;
      setSaved(result);
      setStatus('Publication settings saved for this story.');
    });
  }

  /** The renderer submits explicit qualified choices only. It never forwards draft prose. */
  function prepare(savedOnly: boolean) {
    if (!saved || !chosen.length || saving || ownersChanged) return;
    reset();
    const chapters = chosen.map(({ document, subset }) => ({
      id: document.id,
      // A clean tab may already differ from disk. Only explicit saved-copy consent releases
      // its baseline. Scene ordinals always require the version that established their meaning.
      version: subset?.version ?? (savedOnly ? null : (versions.get(document.id) ?? null)),
      scenes: subset?.scenes ?? null,
    }));
    void perform('review', 'Preparing manuscript…', async (signal) => {
      const result = await runPublishing<Review>(
        'review_manuscript',
        { ...owner, format, profile: saved.profile, chapters },
        signal,
        (message) => {
          if (!signal.aborted) setStatus(message);
        },
      );
      if (signal.aborted) {
        discard(result.token);
        if (active.current?.signal === signal) setStatus('Operation cancelled.');
        return;
      }
      if (format === 'pdf' && !result.pdf) {
        discard(result.token);
        throw Error('PDF preview unavailable. Review the manuscript again.');
      }
      approved.current = result.token;
      setUsingSaved(savedOnly);
      setReview(result);
      setName(suggestedName(result.public_title ?? '', format));
      setStep('Preview');
      setStatus(
        result.chapters +
          ' chapter' +
          (result.chapters === 1 ? '' : 's') +
          ' · ' +
          result.words.toLocaleString() +
          (result.words === 1 ? ' word' : ' words') +
          (result.warnings.length
            ? ' · ' +
              result.warnings.length +
              (result.warnings.length === 1 ? ' warning' : ' warnings')
            : ''),
      );
    });
  }

  /** Confirm exactly the reviewed byte stream, without regenerating the document on the client. */
  function publish() {
    if (
      !review ||
      approved.current !== review.token ||
      (format === 'pdf' && !pdfReady) ||
      !folder.trim() ||
      !name.trim() ||
      (review.warnings.length && !acknowledged)
    )
      return;
    void perform('publish', 'Publishing manuscript…', async (signal) => {
      const result = await runPublishing<{ path: string }>(
        'publish_manuscript',
        {
          token: review.token,
          project_id: project,
          project_path: projectPath,
          parent: folder.trim(),
          name: name.trim(),
        },
        signal,
        (message) => {
          if (!signal.aborted) setStatus(message);
        },
      );
      if (!active.current) return;
      approved.current = null;
      setReview(null);
      setStep('Chapters');
      setError('');
      setStatus('Published to ' + result.path);
    });
  }

  /** Keep OS folder selection separate from the new leaf name to avoid implicit overwrites. */
  function chooseFolder() {
    void perform('choosing', 'Choosing a destination…', async (signal) => {
      const selected = await open({ directory: true, multiple: false });
      if (signal.aborted) return;
      if (typeof selected === 'string') setFolder(selected);
      setStatus('');
    });
  }

  const canCancel = busy === 'review' || busy === 'publish';
  /** Cancellation is complete only when the worker reports its terminal outcome. */
  function cancel() {
    active.current?.abort();
    setStatus('Cancelling…');
  }
  const profile = saved?.profile;
  const modify = (profile: Profile) => {
    if (saved) {
      reset();
      setSaved({ ...saved, profile });
    }
  };
  return (
    <dialog
      className="modal publishing-dialog compile-dialog"
      ref={dialog}
      aria-labelledby="compile-title"
      onCancel={(event) => {
        event.preventDefault();
        if (canCancel) cancel();
        else if (!busy) onClose();
      }}
    >
      <header className="modal-head">
        <Icon name="book" size={18} />
        <h2 id="compile-title">Compile manuscript</h2>
        <button
          type="button"
          className="modal-x"
          aria-label="Close compilation"
          disabled={!!busy}
          onClick={onClose}
        >
          <Icon name="x" />
        </button>
      </header>
      <div className="compile-pickers">
        <label>
          Story
          <select
            aria-label="Story"
            value={story}
            disabled={!!busy || !story}
            onChange={(e) => select(e.target.value)}
          >
            {workspace.stories.map((s) => (
              <option key={s.id} value={s.id}>
                {s.name}
              </option>
            ))}
          </select>
        </label>
        <label>
          Format
          <select
            aria-label="Format"
            value={format}
            disabled={!!busy}
            onChange={(e) => {
              reset();
              setFormat(e.target.value as Format);
            }}
          >
            {Object.entries(formats).map(([value, label]) => (
              <option key={value} value={value}>
                {label}
              </option>
            ))}
          </select>
        </label>
      </div>
      <nav className="compile-steps" aria-label="Manuscript setup">
        {(['Chapters', 'Book details', 'Layout', 'Preview'] as const).map((value) => (
          <button
            type="button"
            key={value}
            disabled={!!busy || !profile || (value === 'Preview' && !review)}
            aria-current={step === value ? 'step' : undefined}
            onClick={() => {
              if (value !== 'Preview') setPdfReady(false);
              setStep(value);
            }}
          >
            {value}
          </button>
        ))}
      </nav>
      <div
        className="compile-scroll"
        ref={panel}
        tabIndex={-1}
        role="region"
        aria-label={step}
        aria-busy={!!busy}
      >
        {!story ? (
          <p>Create a story before compiling a reading copy.</p>
        ) : !profile ? (
          error ? (
            <button
              className="btn-action"
              type="button"
              onClick={() => {
                setError('');
                setReload(reload + 1);
              }}
            >
              Retry loading settings
            </button>
          ) : (
            <p>Loading publication settings…</p>
          )
        ) : (
          <fieldset disabled={!!busy} aria-label={step + ' settings'}>
            {step === 'Chapters' &&
              (ownersChanged ? (
                <div role="alert">
                  The chapter list changed. Close and reopen compilation to refresh it.
                </div>
              ) : (
                <CompileChapters
                  owner={{
                    path: projectPath,
                    project,
                    story,
                    resolvedRoot: workspace.resolved_root,
                  }}
                  items={items}
                  dirty={dirty}
                  change={(next) => {
                    reset();
                    setOrder(next);
                  }}
                />
              ))}
            {step === 'Book details' && (
              <BookDetails profile={profile} change={modify} save={saveProfile} />
            )}
            {step === 'Layout' && (
              <BookLayout profile={profile} format={format} change={modify} save={saveProfile} />
            )}
            {step === 'Preview' && review && (
              <>
                <StoryPreflight
                  key={review.token}
                  workspace={workspace}
                  storyId={story}
                  library={notebook}
                  compileScope={{
                    chapterIds: chosen.map((row) => row.document.id),
                    sceneSubsets: chosen.some((row) => !!row.subset),
                  }}
                />
                <div className="compile-destination">
                  <label>
                    Destination folder
                    <input
                      value={folder}
                      onChange={(e) => setFolder(e.target.value)}
                      placeholder="Choose an existing folder"
                    />
                  </label>
                  <button type="button" className="btn-action" onClick={chooseFolder}>
                    Choose…
                  </button>
                  <label>
                    New file name
                    <input value={name} onChange={(e) => setName(e.target.value)} />
                  </label>
                </div>
                {review.warnings.length > 0 && (
                  <div className="compile-warnings">
                    <ul tabIndex={0} aria-label="Review warnings">
                      {review.warnings.map((text, i) => (
                        <li key={i}>{text}</li>
                      ))}
                    </ul>
                    <label className="compile-check">
                      <input
                        type="checkbox"
                        checked={acknowledged}
                        onChange={(e) => setAcknowledged(e.target.checked)}
                      />
                      I reviewed the warnings
                    </label>
                  </div>
                )}
                {review.pdf ? (
                  <PdfPreview data={review.pdf} onReady={setPdfReady} />
                ) : (
                  <>
                    <p className="compile-help">
                      {format === 'epub' || format === 'docx'
                        ? 'Reading preview. Fonts, spacing and pagination depend on the reader.'
                        : 'Exact text of the reading copy.'}
                    </p>
                    <TextProof key={review.token} text={review.preview} styles={review.styles} />
                  </>
                )}
              </>
            )}
          </fieldset>
        )}
      </div>
      {(unsaved.length > 0 || (review && usingSaved)) && (
        <div className="compile-drafts">
          <span>
            {unsaved.length > 0 && (
              <>
                {unsaved.length} unsaved {unsaved.length === 1 ? 'chapter' : 'chapters'} ·{' '}
              </>
            )}
            {review
              ? 'Preview uses saved versions only.'
              : 'Reviewing the saved copy excludes unsaved edits.'}
          </span>
          {!review && (
            <button
              type="button"
              className="btn-action"
              disabled={!!busy || saving}
              onClick={saveAll}
            >
              Save all
            </button>
          )}
        </div>
      )}
      {error && (
        <div role="alert" className="compile-error">
          {error}
        </div>
      )}
      <footer className="modal-foot">
        <span role="status">
          {status ||
            (saving ? 'Waiting for a save…' : !chosen.length ? 'Select at least one chapter.' : '')}
        </span>
        {canCancel ? (
          <button type="button" className="btn-ghost compile-cancel" onClick={cancel}>
            Cancel
          </button>
        ) : (
          <>
            <button type="button" className="btn-ghost" disabled={!!busy} onClick={onClose}>
              Close
            </button>
            {error && guarded && !review && !unsaved.length && !ownersChanged && (
              <button
                type="button"
                className="btn-ghost"
                disabled={!!busy || saving}
                onClick={() => prepare(true)}
              >
                Review saved copy
              </button>
            )}
            {review && step === 'Preview' ? (
              <button
                type="button"
                className="btn-primary"
                disabled={
                  !!busy ||
                  saving ||
                  (format === 'pdf' && !pdfReady) ||
                  !folder.trim() ||
                  !name.trim() ||
                  !!(review.warnings.length && !acknowledged)
                }
                onClick={publish}
              >
                Publish {formats[format]}
              </button>
            ) : (
              <button
                type="button"
                className="btn-primary"
                disabled={!!busy || saving || ownersChanged || !chosen.length || !profile}
                onClick={() => prepare(unsaved.length > 0)}
              >
                {unsaved.length ? 'Review saved copy' : 'Review manuscript'}
              </button>
            )}
          </>
        )}
      </footer>
    </dialog>
  );
}
