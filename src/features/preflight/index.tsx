/** An optional review of the current story or the saved chapters chosen for compilation. */
import { useMemo, useState } from 'react';
import type { ReviewLibrary } from '../review/library';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import type { SearchLoadedDocument } from '../search/project-search.types';
import { chapterWarnings, checkLabels, remainingWork, type Checks } from './checks';
import {
  readMetrics,
  storyScope,
  sameScope,
  type CompileScope,
  type MetricReport,
  type MetricRow,
  type Scope,
} from './snapshot';
import './preflight.css';

/** Keep counts legible for a one-chapter manuscript as well as a long novel. */
function countLabel(n: number, noun: string) {
  return n.toLocaleString() + ' ' + noun + (n === 1 ? '' : 's');
}

/** The shell owns navigation. Compilation may omit both callbacks and never receives item text. */
interface Props {
  workspace: ProjectWorkspace;
  storyId: string;
  library: ReviewLibrary;
  loadedDocuments?: readonly SearchLoadedDocument[];
  onOpenDocument?: (storyId: string, documentId: string) => void;
  onOpenItem?: (id: string) => void;
  compileScope?: CompileScope;
}

/** Bind pending results and controls to the opened project, story and publication choices. */
export function StoryPreflight(props: Props) {
  const { workspace, storyId, compileScope } = props;
  const key = JSON.stringify([
    workspace.root_path,
    workspace.resolved_root,
    workspace.project_id,
    storyId,
    compileScope?.chapterIds,
    compileScope?.sceneSubsets,
  ]);
  const content = <ChecksPanel key={key} {...props} />;
  return compileScope ? (
    <details className="preflight-embedded">
      <summary>Check saved chapters before publishing</summary>
      {content}
    </details>
  ) : (
    content
  );
}

/** Changing a draft invalidates the report immediately. Scans never rerun per keystroke. */
function ChecksPanel({
  workspace,
  storyId,
  library,
  loadedDocuments,
  compileScope,
  onOpenDocument,
  onOpenItem,
}: Props) {
  const scope = useMemo(
    () => storyScope(workspace, storyId, loadedDocuments ?? [], compileScope),
    [workspace, storyId, loadedDocuments, compileScope],
  );
  const [checks, setChecks] = useState<Checks>({
    placeholders: true,
    empty: true,
    unfinished: true,
    work: true,
  });
  const [scan, setScan] = useState<{ scope: Scope; report?: MetricReport; failed?: boolean }>();
  const [limit, setLimit] = useState(12);
  const [workLimit, setWorkLimit] = useState(8);
  const pending = !!scan && !scan.failed && !scan.report;
  const stale = !!scan && !sameScope(scan.scope, scope);
  const report = !stale ? scan?.report : undefined;
  const work = useMemo(
    () =>
      library.data && !library.error && !library.busy
        ? remainingWork(library.data, workspace, storyId, compileScope)
        : null,
    [library.data, library.error, library.busy, workspace, storyId, compileScope],
  );

  // Keep an unavailable notebook distinct from zero outstanding tasks. Read only on demand.
  async function run() {
    if (scope.invalid || pending) return;
    setScan({ scope });
    setLimit(12);
    library.refresh();
    try {
      setScan({ scope, report: await readMetrics(workspace, storyId, scope, !!compileScope) });
    } catch {
      setScan({ scope, failed: true });
    }
  }

  const rows = report?.rows ?? [];
  const covered = rows.filter(
    (row): row is Exclude<MetricRow, { omission: string }> => !('omission' in row),
  );
  const omitted = scope.total - covered.length;
  const projectionGaps = covered.filter((row) => row.projection_error).length;
  const results = rows.map((row, index) => ({
    row,
    source: scope.sources[index],
    warnings: chapterWarnings(row, checks),
  }));
  const issues = results.filter((item) => item.warnings.length);
  const activity = report?.activity;
  const workAvailable = !!work && !library.data?.planned_warning && !work.ambiguous;
  const gap =
    omitted > 0 || projectionGaps > 0 || report?.catalog_changed || (checks.work && !workAvailable);
  const openCount = checks.work && work ? work.open.length + work.plans : 0;
  const enabled = Object.values(checks).filter(Boolean).length;
  return (
    <section className="story-preflight" aria-label="Readiness and revision activity">
      <h3>{compileScope ? 'Saved selection' : 'Story readiness'}</h3>
      <p>
        {compileScope
          ? 'Checks use whole saved chapters. Open drafts, layout, titles and front or back matter are excluded. The publication preview determines what readers see.'
          : 'Checks include open manuscript text, even a blank draft. Publishing uses saved chapters. Refresh after external changes.'}
      </p>
      {compileScope?.sceneSubsets && (
        <p className="preflight-warning">
          Some scenes are excluded from publication. Counts and warnings here still cover each whole
          chapter.
        </p>
      )}
      <fieldset>
        <legend>Advisory checks</legend>
        {(Object.keys(checkLabels) as (keyof Checks)[]).map((key) => (
          <label key={key}>
            <input
              type="checkbox"
              checked={checks[key]}
              onChange={() => setChecks((current) => ({ ...current, [key]: !current[key] }))}
            />
            {checkLabels[key]}
          </label>
        ))}
      </fieldset>
      <details>
        <summary>What gets checked</summary>
        <p>
          Counts use manuscript text, including Markdown. Visible prose uses publication rules.
          Marker hints include TODO, TBD, FIXME, TK, XXX and bracketed instructions. Check each in
          context.
        </p>
        <p>
          Unfinished means a saved status other than final, complete, completed, finished,
          published, ready or done. Work includes tasks, reader feedback, comments and unqueued
          continuity plans. Story-wide work applies to every selection.
        </p>
        <p>
          Up to 500 chapters, 2 MiB per chapter, 24 MiB of saved files and 12 MiB of drafts. History
          covers up to 8 MiB and 24,000 rows. Checks never alter the manuscript or block
          publication.
        </p>
      </details>
      {scope.invalid && <p role="alert">{scope.invalid}</p>}
      <button
        className="preflight-run"
        type="button"
        onClick={() => void run()}
        disabled={!!scope.invalid || pending || library.busy}
      >
        {pending ? 'Checking…' : scan ? 'Refresh checks' : 'Run checks'}
      </button>
      {stale ? (
        <p role="status">The story changed. Refresh checks for the current text.</p>
      ) : scan?.failed ? (
        <p role="alert">Could not check this story. Verify the open project and try again.</p>
      ) : null}
      {report && (
        <>
          <div role="status" className="preflight-summary">
            <strong>
              {covered.length} of {countLabel(scope.total, 'chapter')} read
            </strong>
            <div>
              {countLabel(
                covered.reduce((sum, row) => sum + row.words, 0),
                'word',
              )}{' '}
              ·{' '}
              {countLabel(
                covered.reduce((sum, row) => sum + row.scenes, 0),
                'scene',
              )}
            </div>
            {!compileScope && (
              <div>
                {covered.filter((row) => row.open).length} open ·{' '}
                {covered.filter((row) => row.changed).length} differ from disk
              </div>
            )}
            <div>
              {!enabled
                ? 'All advisory checks are off.'
                : issues.length || openCount
                  ? countLabel(issues.length, 'chapter') +
                    ' flagged' +
                    (!checks.work
                      ? ''
                      : !workAvailable
                        ? ' · Work coverage incomplete'
                        : ' · ' + countLabel(openCount, 'outstanding item'))
                  : gap
                    ? 'Checks incomplete.'
                    : 'No issues found by the selected checks.'}
            </div>
          </div>
          {omitted > 0 && (
            <p className="preflight-warning">
              {omitted} chapters excluded from totals.{' '}
              {scope.total > rows.length ? 'The chapter limit was reached.' : ''}
            </p>
          )}
          {report.catalog_changed && (
            <p className="preflight-warning">
              The chapter list on disk could not be matched. Reopen the project before relying on
              totals.
            </p>
          )}
          {projectionGaps > 0 && (
            <p className="preflight-warning">
              Visible text could not be checked in {projectionGaps} chapters.
            </p>
          )}
          <h4>Revision activity</h4>
          {activity &&
            ('unavailable' in activity ? (
              <p>History unavailable. {activity.unavailable}</p>
            ) : (
              <>
                <p>
                  {countLabel(activity.total, 'snapshot')} across{' '}
                  {countLabel(activity.chapters, 'chapter')} · {activity.manual} manual ·{' '}
                  {activity.autosave} autosave ·{' '}
                  {activity.total - activity.manual - activity.autosave} other
                </p>
                <small>
                  Grouped saves can share one snapshot. They cannot establish writing time or new
                  words.
                </small>
                {activity.damaged > 0 && (
                  <p className="preflight-warning">
                    History incomplete. {activity.damaged} damaged or duplicate manifest rows were
                    excluded across the project.
                  </p>
                )}
              </>
            ))}
          {checks.work && (
            <>
              <h4>Work remaining</h4>
              {!work ? (
                <p role="status">
                  {library.busy
                    ? 'Checking the notebook…'
                    : 'Notebook unavailable. Outstanding work is unknown.'}
                </p>
              ) : (
                <>
                  <p>
                    {work.closed} of {countLabel(work.tasks, 'task')} closed · {work.open.length}{' '}
                    unresolved tasks, comments and feedback · {work.plans} unqueued continuity plans
                  </p>
                  {!!work.detached && (
                    <p>{work.detached} unresolved items refer to missing chapters.</p>
                  )}
                  {!!work.ambiguous && (
                    <p>
                      {work.ambiguous} continuity plans have unverified owners and were excluded.
                    </p>
                  )}
                  {library.data?.planned_warning && <p>Continuity plans could not be checked.</p>}
                  {!compileScope &&
                    onOpenItem &&
                    work.open.slice(0, workLimit).map((item) => (
                      <button type="button" key={item.id} onClick={() => onOpenItem(item.id)}>
                        {item.title || item.kind} · {item.status.replace(/_/g, ' ')}
                      </button>
                    ))}
                  {!compileScope && onOpenItem && work.open.length > workLimit && (
                    <button type="button" onClick={() => setWorkLimit((n) => n + 12)}>
                      Show more work
                    </button>
                  )}
                </>
              )}
            </>
          )}
          <h4>Chapter details</h4>
          {results.slice(0, limit).map(({ row, source, warnings }) => (
            <article key={row.id}>
              {onOpenDocument ? (
                <button type="button" onClick={() => onOpenDocument(storyId, row.id)}>
                  {source.title}
                </button>
              ) : (
                <strong>{source.title}</strong>
              )}
              {!('omission' in row) && (
                <>
                  <div>
                    {countLabel(row.words, 'word')} · {countLabel(row.scenes, 'scene')} ·{' '}
                    {row.changed ? 'open draft' : row.open ? 'open, matches disk' : 'saved'}
                  </div>
                  {!!row.warnings?.length && (
                    <details>
                      <summary>Visibility notes</summary>
                      {row.warnings.map((note) => (
                        <p key={note}>{note}</p>
                      ))}
                    </details>
                  )}
                </>
              )}
              {warnings.map((note) => (
                <p key={note} className="preflight-warning">
                  {note}
                </p>
              ))}
            </article>
          ))}
          {results.length > limit && (
            <button type="button" onClick={() => setLimit((n) => n + 20)}>
              Show more chapters
            </button>
          )}
        </>
      )}
    </section>
  );
}
