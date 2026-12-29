/** Dry-run intake with explicit ordering, conversion warnings and repeat-import consent. */
import { useState } from 'react';
import { open } from '@tauri-apps/plugin-dialog';
import {
  ExchangeDialog,
  ExchangeList,
  ExchangeNotices,
  type PublishingDialogProps,
} from './project-content';
import { useExchangeJob } from './project-content.api';
import { exchangeCount, importCleanProjectContentStatus } from './project-content.store';
import type { ImportCleanProjectContentResult, ImportExportNotice } from './project-content.types';

/** The dry run and commit must use identical source files, mode, target and split rules. */
interface Intake {
  project_path: string;
  project_id: string;
  resolved_root: string;
  source_paths: string[];
  import_as: 'manuscript' | 'world_entry';
  target_story_id: string | null;
  world_category_id: string | null;
  split: 'bounded' | 'file' | 'heading' | 'numbered' | 'custom';
  level: number;
  delimiter: string;
}

/** Each proposal carries the exact body so review never has to reread a changed source. */
interface ProposedItem {
  id: string;
  source_path: string;
  title: string;
  body: string;
  summary: string;
  duplicate: boolean;
  committed: boolean;
  changed: boolean;
  warnings: string[];
}

/** The backend binds a review to the target, existing receipts and original source bytes. */
interface IntakeReview {
  token: string;
  target: string;
  items: ProposedItem[];
  skipped: ImportExportNotice[];
  other_mode: number;
}

/** Local decisions can change presentation, order and inclusion, never the source identity. */
interface Row extends ProposedItem {
  included: boolean;
  merge: boolean;
}

/** Include a duplicate only after an explicit choice. Merging always needs a predecessor. */
function choices(rows: Row[]) {
  return rows
    .filter((row) => row.included)
    .map((row, index) => ({
      id: row.id,
      title: row.title,
      merge_previous: index > 0 && row.merge,
      allow_duplicate: row.duplicate || row.committed,
    }));
}

/** Reorder a pair of proposals without silently reassigning an earlier merge decision. */
function reordered(rows: Row[], index: number, offset: number) {
  const next = [...rows];
  const other = index + offset;
  [next[index], next[other]] = [next[other], next[index]];
  return next.map((row) => (row.merge ? { ...row, merge: false } : row));
}

/** Let the author inspect sources and conversions first, then confirm the exact incoming order. */
export function ProjectContentImportDialog({
  workspace,
  projectPath,
  onClose,
  onWorkspaceChange,
}: PublishingDialogProps) {
  const job = useExchangeJob();
  const [paths, setPaths] = useState('');
  const [mode, setMode] = useState<Intake['import_as']>('manuscript');
  const [story, setStory] = useState(workspace.active_story_id || workspace.stories[0]?.id || '');
  const categories = workspace.world_categories ?? [];
  const [category, setCategory] = useState(categories[0]?.id || '');
  // A first import may have created the category. Reuse it for retries in this same dialog.
  const selectedCategory = category || categories[0]?.id || '';
  const [split, setSplit] = useState<Intake['split']>('file');
  const [level, setLevel] = useState(1);
  const [delimiter, setDelimiter] = useState('');
  const [review, setReview] = useState<(IntakeReview & { source: Intake }) | null>(null);
  const [rows, setRows] = useState<Row[]>([]);
  const [result, setResult] = useState<ImportCleanProjectContentResult | null>(null);
  const isStory = mode === 'manuscript';
  const source: Intake = {
    project_path: projectPath,
    project_id: workspace.project_id,
    resolved_root: workspace.resolved_root ?? projectPath,
    source_paths: paths
      .split(/\r?\n/)
      .map((s) => s.trim())
      .filter(Boolean),
    import_as: mode,
    target_story_id: isStory ? story : null,
    world_category_id: isStory ? null : selectedCategory || null,
    split: isStory ? split : 'file',
    level: isStory && split === 'heading' ? level : 1,
    delimiter: isStory && split === 'custom' ? delimiter.trim() : '',
  };
  const validTarget = isStory
    ? workspace.stories.some((s) => s.id === story)
    : !selectedCategory || categories.some((c) => c.id === selectedCategory);
  const valid =
    validTarget &&
    source.source_paths.length > 0 &&
    (source.split !== 'custom' || !!source.delimiter);
  const ordered = choices(rows);
  const currentProject =
    review?.source.project_id === workspace.project_id &&
    review.source.resolved_root === source.resolved_root;
  const canCreate =
    validTarget &&
    currentProject &&
    ordered.length > 0 &&
    ordered.every((choice) => !!choice.title.trim());
  const count = ordered.filter((item) => !item.merge_previous).length;
  const status = review
    ? `${ordered.length} selected · ${exchangeCount(count, 'new item')} · ${review.skipped.length} skipped`
    : result
      ? importCleanProjectContentStatus(result)
      : '';

  /** Going back or changing the inputs drops the previous result and its authority to write. */
  function reset() {
    setReview(null);
    setRows([]);
    setResult(null);
    job.clear();
  }
  /** Both native picker variants leave the manual list untouched when cancelled. */
  function browse(directory: boolean) {
    void job.start(
      'Choosing sources…',
      async () =>
        directory
          ? open({ directory: true, multiple: false })
          : open({
              multiple: true,
              filters: [
                {
                  name: 'Writing and editable packages',
                  extensions: ['md', 'markdown', 'txt', 'docx', 'json'],
                },
              ],
            }),
      (selected) => {
        if (!selected) return;
        reset();
        setPaths(Array.isArray(selected) ? selected.join('\n') : selected);
      },
      'local',
    );
  }
  /** A fresh review discovers committed items, including after a crash or cancelled job. */
  function discover() {
    if (!valid) return;
    reset();
    void job.start(
      'Reviewing sources…',
      (invoke) => invoke<IntakeReview>('review_content_import', source),
      (response) => {
        setReview({ ...response, source });
        setRows(
          response.items.map((item) => ({
            ...item,
            included: !item.duplicate && !item.committed,
            merge: false,
          })),
        );
      },
    );
  }
  /** Drop the token when applying, even on error. A partial write requires a fresh review. */
  function apply() {
    if (!review || !canCreate) return;
    const request = { source: review.source, token: review.token, choices: ordered };
    reset();
    void job.start(
      'Importing selected items…',
      (invoke) => invoke<ImportCleanProjectContentResult>('apply_content_import', request),
      (response) => {
        setResult(response);
        if (
          response.workspace.project_id === workspace.project_id &&
          response.workspace.resolved_root === workspace.resolved_root
        )
          onWorkspaceChange?.(response.workspace);
      },
      'apply',
    );
  }
  /** Inclusion changes invalidate merge links whose predecessor may have changed. */
  function edit(index: number, patch: Partial<Pick<Row, 'title' | 'included' | 'merge'>>) {
    setRows(
      rows.map((row, i) => {
        const base = patch.included !== undefined && row.merge ? { ...row, merge: false } : row;
        return i === index ? { ...base, ...patch } : base;
      }),
    );
  }
  return (
    <ExchangeDialog
      title="Import Clean Files"
      step={review ? 'Review' : 'Choose sources'}
      job={job}
      status={status}
      onClose={onClose}
      actions={
        review ? (
          <>
            <button className="btn-ghost" type="button" onClick={reset}>
              Back
            </button>
            <button className="btn-primary" type="button" disabled={!canCreate} onClick={apply}>
              Import files
            </button>
          </>
        ) : (
          <button className="btn-primary" type="button" disabled={!valid} onClick={discover}>
            Review import
          </button>
        )
      }
    >
      {review ? (
        <>
          <section className="import-export-card">
            <strong>Import into {review.target}</strong>
            {!currentProject && (
              <p role="alert">The open project changed. Go back and review the import again.</p>
            )}
            <p>
              Review the order and text. Merging appends the title and prose to the previous
              selected item. Reordering or changing inclusion clears merges.
            </p>
            {review.other_mode > 0 && (
              <p>
                {isStory
                  ? exchangeCount(review.other_mode, 'world entry', 'world entries')
                  : exchangeCount(review.other_mode, 'chapter')}{' '}
                in this package can be imported separately. Choose{' '}
                {isStory ? 'world entries' : 'chapters'} to review them.
              </p>
            )}
            {!rows.length && <p>No supported items to import.</p>}
          </section>
          <ExchangeNotices notices={review.skipped} />
          <ExchangeList
            items={rows}
            label="Proposed items"
            pageSize={12}
            render={(row, i) => {
              const previous = rows.slice(0, i).some((before) => before.included);
              return (
                <section key={row.id} className="import-export-card">
                  <header>
                    <label>
                      <input
                        type="checkbox"
                        checked={row.included}
                        aria-label={`Include ${row.title}`}
                        onChange={(e) => edit(i, { included: e.target.checked })}
                      />
                      {i + 1}. {row.duplicate || row.committed ? 'Create another copy' : 'Include'}
                    </label>
                    <div className="exchange-line">
                      <button
                        className="btn-ghost"
                        type="button"
                        disabled={!i}
                        aria-label={`Move ${row.title} up`}
                        onClick={() => setRows(reordered(rows, i, -1))}
                      >
                        Up
                      </button>
                      <button
                        className="btn-ghost"
                        type="button"
                        disabled={i === rows.length - 1}
                        aria-label={`Move ${row.title} down`}
                        onClick={() => setRows(reordered(rows, i, 1))}
                      >
                        Down
                      </button>
                    </div>
                  </header>
                  <span className="exchange-source">{row.source_path}</span>
                  {row.committed ? (
                    <strong className="exchange-warning">Already imported</strong>
                  ) : row.changed ? (
                    <strong className="exchange-warning">
                      Changed since import. Including this creates a new copy and keeps your edits.
                    </strong>
                  ) : (
                    row.duplicate && (
                      <strong className="exchange-warning">Possible duplicate</strong>
                    )
                  )}
                  {row.warnings.map((warning, index) => (
                    <p className="exchange-warning" key={index}>
                      {warning}
                    </p>
                  ))}
                  <label className="import-export-field">
                    <span>Title {i + 1}</span>
                    <input
                      className="set-text"
                      value={row.title}
                      disabled={!row.included}
                      onChange={(e) => edit(i, { title: e.target.value })}
                    />
                  </label>
                  {previous && row.included && (
                    <label>
                      <input
                        type="checkbox"
                        checked={row.merge}
                        aria-label={`Merge ${row.title} with previous`}
                        onChange={(e) => edit(i, { merge: e.target.checked })}
                      />
                      Merge with previous selection
                    </label>
                  )}
                  <details>
                    <summary>Preview text · {exchangeCount(row.body.length, 'character')}</summary>
                    {row.summary && <p>Summary · {row.summary}</p>}
                    <pre tabIndex={0}>{row.body || 'Empty body'}</pre>
                  </details>
                </section>
              );
            }}
          />
        </>
      ) : (
        <>
          <section className="import-export-card" onChange={reset}>
            <p>
              Choose Markdown, plain text, DOCX or a folder. For an editable package, choose its
              folder or manifest to reassemble verified chunks. Review again to resume an
              interrupted import. Check changed and duplicate items before including extra copies.
            </p>
            <label className="import-export-field">
              <span>Source files</span>
              <textarea
                className="set-text import-export-paths"
                placeholder="One file or folder path per line"
                value={paths}
                onChange={(e) => setPaths(e.target.value)}
              />
            </label>
            <div className="exchange-line">
              <button type="button" className="btn-ghost" onClick={() => browse(false)}>
                Choose files
              </button>
              <button type="button" className="btn-ghost" onClick={() => browse(true)}>
                Choose folder
              </button>
            </div>
            <div className="exchange-line">
              <label className="import-export-field">
                <span>Import as</span>
                <select
                  className="set-select"
                  value={mode}
                  onChange={(e) => setMode(e.target.value as Intake['import_as'])}
                >
                  <option value="manuscript">Manuscript chapters</option>
                  <option value="world_entry">World entries</option>
                </select>
              </label>
              {isStory ? (
                <label className="import-export-field">
                  <span>Target story</span>
                  <select
                    className="set-select"
                    value={story}
                    onChange={(e) => setStory(e.target.value)}
                  >
                    {workspace.stories.map((s) => (
                      <option value={s.id} key={s.id}>
                        {s.name}
                      </option>
                    ))}
                  </select>
                </label>
              ) : (
                <label className="import-export-field">
                  <span>Target category</span>
                  <select
                    className="set-select"
                    value={selectedCategory}
                    onChange={(e) => setCategory(e.target.value)}
                  >
                    {!categories.length && <option value="">Create Imported category</option>}
                    {categories.map((c) => (
                      <option value={c.id} key={c.id}>
                        {c.name}
                      </option>
                    ))}
                  </select>
                </label>
              )}
            </div>
            {!validTarget && (
              <p className="exchange-warning">Choose an available destination before importing.</p>
            )}
            {isStory && (
              <div className="exchange-line">
                <label className="import-export-field">
                  <span>Split chapters</span>
                  <select
                    className="set-select"
                    value={split}
                    onChange={(e) => setSplit(e.target.value as Intake['split'])}
                  >
                    <option value="file">One per file</option>
                    <option value="heading">By heading</option>
                    <option value="numbered">Numbered chapters</option>
                    <option value="bounded">Split by size · up to 16 MiB per chapter</option>
                    <option value="custom">Custom delimiter</option>
                  </select>
                </label>
                {split === 'bounded' && (
                  <p>
                    For loose UTF-8 Markdown or text. Review each part before import. Line endings
                    and headings are preserved. The complete review must fit within 48 MiB.
                  </p>
                )}
                {split === 'heading' && (
                  <label className="import-export-field">
                    <span>Heading level</span>
                    <select
                      className="set-select"
                      value={level}
                      onChange={(e) => setLevel(Number(e.target.value))}
                    >
                      {[1, 2, 3, 4, 5, 6].map((n) => (
                        <option value={n} key={n}>
                          {n}
                        </option>
                      ))}
                    </select>
                  </label>
                )}
                {split === 'custom' && (
                  <label className="import-export-field">
                    <span>Delimiter</span>
                    <input
                      className="set-text"
                      value={delimiter}
                      maxLength={128}
                      onChange={(e) => setDelimiter(e.target.value)}
                      placeholder="A separate line to remove"
                    />
                  </label>
                )}
              </div>
            )}
          </section>
          {result && (
            <>
              <ExchangeNotices notices={result.skipped} />
              <ExchangeList
                label="Imported items"
                items={result.imported_items}
                render={(item, i) => (
                  <span key={i}>
                    {item.title} · {item.source_path}
                  </span>
                )}
              />
            </>
          )}
        </>
      )}
    </ExchangeDialog>
  );
}
