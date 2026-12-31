/** Sidebar for a local, inspectable craft review. No manuscript writes or model calls live here. */
import { useLayoutEffect, useMemo, useRef, useState } from 'react';
import { CraftSession, currentPassage, type CraftSources, type ReviewState } from './craft-session';
import type { Finding } from './craft-index';
import type { EvidenceAnchor } from '../search/story-memory.types';
import type { ReviewImports } from '../review/queue-types';
import { QueueImport } from '../review/queue-import';
import { craftCandidate } from '../review/queue-source';
import { adviceChoices, adviceQuestion } from './advice';
import './craft-review.css';

/** The shell owns navigation and the separate, author-approved assistant request. */
export interface CraftReviewProps extends CraftSources {
  review?: ReviewImports;
  documentId?: string | null;
  onOpen: (anchor: EvidenceAnchor) => void;
  onAsk?: (question: string, anchor: EvidenceAnchor) => void;
  onClose?: () => void;
}

const labels = {
  all: 'All',
  repeat: 'Repetition',
  density: 'Density',
  scene: 'Pacing & dialogue',
  thread: 'Threads',
  topic: 'Topic',
  dismissed: 'Set aside',
};

/** A second occurrence may appear after resuming. Keep decisions attached to the first quote. */
function keyFor(item: Finding) {
  const a = item.passages[0].anchor;
  return JSON.stringify([item.kind, a.source.document_id, a.version, a.start, a.end]);
}

/** Project or story changes discard the previous worker, findings and temporary author decisions. */
export function CraftReview(props: CraftReviewProps) {
  const { workspace, storyId } = props;
  return (
    <Panel
      key={JSON.stringify([
        workspace.root_path,
        workspace.resolved_root,
        workspace.project_id,
        storyId,
      ])}
      {...props}
    />
  );
}

/** Give every inspected chapter a visible state, including missing and empty chapters. */
function Coverage({ state }: { state: ReviewState }) {
  const [expanded, setExpanded] = useState(false);
  const done = state.rows.filter((row) => row.result && !row.result.omission);
  const omitted = state.rows.filter((row) => row.result?.omission).length + state.overflow;
  const total = state.rows.length + state.overflow;
  const phase = {
    running: 'Reviewing',
    stopping: 'Stopping after this chapter',
    paused: 'Paused',
    complete: 'Finished',
    failed: 'Review stopped',
  }[state.phase];
  return (
    <>
      <div role="status">
        {phase} · {done.length} complete · {total - omitted - done.length} pending · {omitted}{' '}
        omitted
      </div>
      <progress max={total} value={done.length + omitted} aria-label="Chapter coverage" />
      <details onToggle={(e) => setExpanded(e.currentTarget.open)}>
        <summary>
          Coverage · {done.reduce((n, d) => n + d.result!.scenes, 0)}{' '}
          {done.length === 1 && done[0].result!.scenes === 1 ? 'scene' : 'scenes'} ·{' '}
          {done.reduce((n, d) => n + d.result!.words, 0).toLocaleString()} words
        </summary>
        {expanded && (
          <ol>
            {state.rows.map((row, i) => (
              <li key={i}>
                {row.title}
                {row.draft ? ' · open draft' : ''} ·{' '}
                {row.result?.omission ??
                  (row.result
                    ? row.result.scenes + ' scenes, ' + row.result.words + ' words'
                    : 'Pending')}
              </li>
            ))}
          </ol>
        )}
        {state.overflow > 0 && (
          <p>
            {state.overflow} chapters after the first 500 were omitted. Review them individually.
          </p>
        )}
      </details>
    </>
  );
}

/** Derive only the selected page so a story with thousands of scenes stays responsive. */
function Panel(props: CraftReviewProps) {
  const { workspace, storyId, documentId, loadedDocuments, onClose, onAsk } = props;
  const story = workspace.stories.find(
    (s) => s.id === storyId && s.project_id === workspace.project_id,
  );
  const chapter = workspace.documents.find((d) => d.story_id === storyId && d.id === documentId);
  const [scope, setScope] = useState<'chapter' | 'story'>(chapter ? 'chapter' : 'story');
  const [topic, setTopic] = useState('');
  const [focus, setFocus] = useState<keyof typeof adviceChoices>('observation');
  const [state, setState] = useState<ReviewState>();
  const [snapshot, setSnapshot] = useState<{
    name: string;
    documents: CraftSources['loadedDocuments'];
  }>();
  const [filter, setFilter] = useState<keyof typeof labels>('all');
  const [page, setPage] = useState(0);
  const [dismissed, setDismissed] = useState(new Set<string>());
  const [error, setError] = useState('');
  const [checking, setChecking] = useState(false);
  const active = useRef<CraftSession | null>(null);
  const generation = useRef(0);
  const latest = useRef(props);
  useLayoutEffect(() => {
    latest.current = props;
  });
  useLayoutEffect(
    () => () => {
      generation.current++;
      active.current?.dispose();
    },
    [],
  );
  const running = state?.phase === 'running' || state?.phase === 'stopping';
  const busy = running || state?.phase === 'paused';
  const reset = () => {
    generation.current++;
    active.current?.dispose();
    active.current = null;
    setChecking(false);
    setError('');
    setState(undefined);
    setSnapshot(undefined);
    setFilter('all');
    setPage(0);
    setDismissed(new Set());
  };
  const start = () => {
    reset();
    try {
      const run = new CraftSession(
        { workspace, storyId, loadedDocuments },
        scope === 'chapter' ? chapter!.id : null,
        topic.trim(),
        setState,
      );
      active.current = run;
      setSnapshot({
        name: scope === 'chapter' ? chapter!.title : story!.name,
        documents: loadedDocuments,
      });
      void run.run();
    } catch {
      setError('Could not start local review. Check that this story has accessible chapters.');
    }
  };
  // Prevent a slow verification from opening its former target after restart, close or tab edits.
  const verify = async (anchor: EvidenceAnchor, question?: string) => {
    const token = ++generation.current;
    setChecking(true);
    setError('');
    try {
      const valid = await currentPassage(props, anchor);
      if (token !== generation.current) return;
      if (
        !valid ||
        latest.current.loadedDocuments !== loadedDocuments ||
        latest.current.workspace !== workspace ||
        latest.current.documentId !== documentId
      ) {
        setError('The source changed or could not be verified. Start a new review.');
        return;
      }
      if (question) await latest.current.onAsk?.(question, anchor);
      else await latest.current.onOpen(anchor);
    } catch {
      if (token === generation.current)
        setError('Could not verify or open this passage. Check the chapter and review again.');
    } finally {
      if (token === generation.current) setChecking(false);
    }
  };
  const visible = useMemo(
    () =>
      (state?.report?.findings ?? []).filter((f) =>
        filter === 'dismissed'
          ? dismissed.has(keyFor(f))
          : !dismissed.has(keyFor(f)) && (filter === 'all' || filter === f.kind),
      ),
    [state?.report, filter, dismissed],
  );
  const perPage = 6;
  const last = Math.max(0, Math.ceil(visible.length / perPage) - 1);
  const current = Math.min(page, last);
  const completed = state?.rows.filter((row) => row.result && !row.result.omission).length ?? 0;
  const total = (state?.rows.length ?? 0) + (state?.overflow ?? 0);
  const coverage =
    (completed < total ? 'Partial scan · ' : '') +
    completed +
    ' of ' +
    total +
    ' chapters reviewed';
  const changed =
    snapshot &&
    snapshot.documents.some(
      (previous) =>
        previous.storyId === storyId &&
        !loadedDocuments.some(
          (d) =>
            d.storyId === storyId &&
            d.documentId === previous.documentId &&
            d.content === previous.content,
        ),
    );
  return (
    <aside className="sidebar mode-aside craft-review" aria-label="Craft review">
      <div className="mode-head">
        <h3>Craft review</h3>
        {onClose && (
          <button
            className="chip"
            type="button"
            onClick={() => {
              reset();
              onClose();
            }}
          >
            Close
          </button>
        )}
        <span className="mode-sub">{story?.name ?? 'No current story'} · offline</span>
      </div>
      <div className="craft-body">
        <label>
          Review scope
          <select
            value={scope}
            disabled={busy}
            onChange={(e) => setScope(e.target.value === 'chapter' ? 'chapter' : 'story')}
          >
            <option value="chapter" disabled={!chapter}>
              Current chapter{chapter ? ' · ' + chapter.title : ''}
            </option>
            <option value="story">Entire current story</option>
          </select>
        </label>
        <label>
          Track a word or phrase (optional)
          <input
            type="text"
            value={topic}
            maxLength={80}
            disabled={busy}
            placeholder="An object, name or motif"
            onChange={(e) => setTopic(e.target.value)}
          />
        </label>
        <p>Uses open drafts first. Closing this review clears progress and decisions.</p>
        <div className="craft-actions">
          {!busy && (
            <button
              className="chip on"
              type="button"
              disabled={!story || (scope === 'chapter' && !chapter) || checking}
              onClick={start}
            >
              {state ? 'Start new review' : 'Start review'}
            </button>
          )}
          {running && (
            <button
              className="chip"
              type="button"
              disabled={state.phase === 'stopping'}
              onClick={() => active.current?.stop()}
            >
              Stop review
            </button>
          )}
          {state?.phase === 'paused' && (
            <button
              className="chip on"
              type="button"
              disabled={checking}
              onClick={() => {
                setPage(0);
                void active.current?.run();
              }}
            >
              Resume review
            </button>
          )}
          {state && (
            <button className="chip" type="button" onClick={reset}>
              Discard review
            </button>
          )}
        </div>
        {state && (
          <>
            <strong>Reviewing · {snapshot?.name}</strong>
            <Coverage state={state} />
            {state.phase === 'failed' && (
              <p role="alert">
                The local review could not finish. Try reviewing one chapter at a time.
              </p>
            )}
            {changed && (
              <p role="status">
                Open drafts changed. Start a new review for up-to-date comparisons.
              </p>
            )}
          </>
        )}
        {error && <p role="alert">{error}</p>}
        <details>
          <summary>How the signals work</summary>
          <p>
            Scene breaks follow the manuscript outline. Word counts use letters and numbers,
            including contractions. Markdown and code may affect counts. Scene lengths are compared
            with the median of reviewed scenes.
          </p>
          <p>
            Dialogue counts words inside paired double quotes or guillemets on one line. Dashes,
            dialogue over multiple lines and quoted narration can skew the estimate. Density flags
            paragraphs of at least 120 words between blank lines.
          </p>
          <p>
            Repeated phrases use four consecutive words in one paragraph, ignoring punctuation and
            case. Words over 48 characters and phrases over 160 are skipped. A tracked topic is a
            literal, case-insensitive text match.
          </p>
          <p>
            English cues such as “promise” or “one day” suggest a possible setup. The last
            distinctive word in that clause is checked in later scenes, in manuscript order. An echo
            can be coincidence, and a payoff may use different language.
          </p>
          <p>
            Each review covers up to 500 chapters, 4,000 scenes and about 16 million characters.
            Individual chapter files can be up to 8 MiB. Coverage lists any omissions.
          </p>
        </details>
        {state?.report && (
          <>
            {state.report.limits.map((note) => (
              <p key={note}>{note}</p>
            ))}
            <div className="craft-actions" role="group" aria-label="Filter observations">
              {(Object.keys(labels) as Array<keyof typeof labels>).map((k) => (
                <button
                  key={k}
                  type="button"
                  className={'chip' + (filter === k ? ' on' : '')}
                  aria-pressed={filter === k}
                  onClick={() => {
                    setFilter(k);
                    setPage(0);
                  }}
                >
                  {labels[k]}
                  {k === 'dismissed' ? ' (' + dismissed.size + ')' : ''}
                </button>
              ))}
            </div>
            <p>
              {visible.length} {visible.length === 1 ? 'observation' : 'observations'} in this view.
              Quotes show up to 180 characters.{' '}
              {onAsk
                ? 'Ask opens an assistant draft for one selected quote. Review the destination and context before sending.'
                : ''}
            </p>
            {onAsk && visible.length > 0 && (
              <label>
                Advice focus
                <select
                  value={focus}
                  disabled={checking}
                  onChange={(e) => setFocus(e.target.value as keyof typeof adviceChoices)}
                >
                  {(Object.keys(adviceChoices) as Array<keyof typeof adviceChoices>).map((key) => (
                    <option key={key} value={key}>
                      {adviceChoices[key]}
                    </option>
                  ))}
                </select>
              </label>
            )}
            {visible.slice(current * perPage, (current + 1) * perPage).map((f) => {
              const id = keyFor(f),
                hidden = dismissed.has(id);
              return (
                <article key={id}>
                  <h4>{f.title}</h4>
                  <p>{f.detail}</p>
                  {f.passages.map(({ anchor, scene }, i) => (
                    <div className="craft-passage" key={i}>
                      <strong>
                        {anchor.title} · Scene {scene}
                      </strong>
                      <blockquote>{anchor.quote}</blockquote>
                      <div className="craft-actions">
                        <button
                          className="chip"
                          type="button"
                          disabled={checking}
                          onClick={() => void verify(anchor)}
                        >
                          Open passage
                        </button>
                        {onAsk && (
                          <button
                            className="chip"
                            type="button"
                            disabled={checking}
                            onClick={() => void verify(anchor, adviceQuestion(f.kind, focus))}
                          >
                            Ask about this passage
                          </button>
                        )}
                      </div>
                    </div>
                  ))}
                  {props.review && !hidden && (
                    <QueueImport review={props.review} candidate={craftCandidate(f, coverage)} />
                  )}
                  {(f.kind === 'repeat' || f.kind === 'thread') && (
                    <button
                      className="chip"
                      type="button"
                      onClick={() => {
                        const next = new Set(dismissed);
                        if (hidden) next.delete(id);
                        else next.add(id);
                        setDismissed(next);
                      }}
                    >
                      {hidden
                        ? 'Restore observation'
                        : f.kind === 'repeat'
                          ? 'Mark intentional refrain'
                          : 'Mark thread resolved'}
                    </button>
                  )}
                </article>
              );
            })}
            {last > 0 && (
              <div className="craft-actions">
                <button
                  className="chip"
                  type="button"
                  disabled={!current}
                  onClick={() => setPage(current - 1)}
                >
                  Previous
                </button>
                <span>
                  {current + 1} of {last + 1}
                </span>
                <button
                  className="chip"
                  type="button"
                  disabled={current >= last}
                  onClick={() => setPage(current + 1)}
                >
                  Next
                </button>
              </div>
            )}
          </>
        )}
      </div>
    </aside>
  );
}
