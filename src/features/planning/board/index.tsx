/** Compare the reading order of the prose with authored chronology. Only reviewed, guarded scene
 * operations write to the project. The two orders are projections of the same saved cards. */
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { invokeCommand } from '../../../shared/api/tauriClient';
import {
  checkSceneTabs,
  reviewScene,
  type SceneRequest,
  type ScenePreview,
} from '../../editor/scene-change';
import { useSceneDrag } from '../../editor/scene-drag';
import { ownedSceneReferences } from '../../editor/scene-time';
import type { PlanningProps, Card } from '../types';
import { DateForm, MoveForm, NewPlan, Review } from './controls';
import { sequences, type Row } from './sequence';
import './board.css';

const PAGE = 40;
type Editor = { kind: 'move' | 'date'; card: Card } | { kind: 'new' };
type Approval = { request: SceneRequest; preview: ScenePreview; label: string };
type History = {
  history: { id: string; kind: string; owners: string[]; versions: string[]; created: string }[];
  warning?: string;
  next?: number;
};

/** The owner key destroys old approval state even if two projects use identical chapter IDs. */
export function Storyboard(props: PlanningProps) {
  const { workspace: w, storyId } = props;
  return (
    <SavedBoard
      key={JSON.stringify([w.project_id, w.root_path, w.resolved_root, storyId])}
      {...props}
    />
  );
}

/** Chapter positions do not authorize changes. Build each guard from its saved version. */
function SavedBoard({
  workspace,
  board,
  storyId,
  tabs,
  busy,
  refresh,
  onPublish,
  onOpenScene,
  onEditing,
  focusCard: returnCard,
  position,
}: PlanningProps) {
  const [editor, setEditor] = useState<Editor | null>(null);
  const [approval, setApproval] = useState<Approval | null>(null);
  const [history, setHistory] = useState<History | null>(null);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState('');
  const [notice, setNotice] = useState('');
  const section = useRef<HTMLElement>(null);
  const alive = useRef(true);
  const activeBoard = useRef(board);
  const focusCard = useRef<{ id: string; previous: PlanningProps['board'] } | null>(null);
  const disabled = busy || pending;
  const events = useMemo(
    () =>
      new Map(
        ownedSceneReferences(workspace.timeline_events, workspace.project_id).map((e) => [e.id, e]),
      ),
    [workspace.timeline_events, workspace.project_id],
  );
  const { reading, world, counts } = useMemo(
    () => sequences(board.cards, events),
    [board.cards, events],
  );
  // A return card is a member of this exact checked snapshot. Derive pages in
  // both orders afresh instead of trusting an old ordinal after a story change.
  const [page, setPage] = useState(() =>
    [reading, world].map((rows) =>
      Math.max(0, Math.floor(rows.findIndex((row) => row.card === returnCard) / PAGE)),
    ),
  );
  const destination = useRef<HTMLButtonElement>(null);
  const pendingReturn = useRef(!!returnCard);
  useLayoutEffect(() => {
    if (!disabled && pendingReturn.current && destination.current) {
      destination.current.focus();
      pendingReturn.current = false;
    }
  }, [disabled]);
  const chapters = useMemo(() => new Map(board.chapters.map((c) => [c.id, c])), [board.chapters]);
  const blocked = useMemo(() => {
    const ids = new Set<string>();
    for (const tab of tabs) {
      if (tab.storyId !== storyId || !tab.documentId) continue;
      if (
        tab.dirty ||
        tab.pendingClose ||
        tab.saving ||
        tab.diskVersion !== chapters.get(tab.documentId)?.version
      )
        ids.add(tab.documentId);
    }
    for (const card of board.cards) {
      if (
        card.state === 'ambiguous' ||
        card.story_id !== storyId ||
        chapters.get(card.chapter_id)?.version !== card.version
      )
        ids.add(card.chapter_id);
    }
    return ids;
  }, [tabs, storyId, chapters, board.cards]);
  const locked = disabled || !!board.omissions.length || !workspace.resolved_root;
  const editing = !!editor || !!approval || pending;
  useLayoutEffect(() => {
    onEditing?.(editing);
    return () => onEditing?.(false);
  }, [editing, onEditing]);
  useLayoutEffect(() => {
    activeBoard.current = board;
    alive.current = true;
    return () => {
      alive.current = false;
    };
  }, [board]);
  useEffect(() => {
    const node = section.current;
    if (!node) return;
    if (approval || editor) {
      node
        .querySelector<HTMLElement>('.board-action :is(input,select,button):not(:disabled)')
        ?.focus();
    } else if (focusCard.current && board !== focusCard.current.previous && !disabled) {
      const ordinal = reading.findIndex(
        (r) => r.card.scene_id === focusCard.current?.id && r.card.state === 'written',
      );
      if (ordinal < 0) return;
      const target = Math.floor(ordinal / PAGE);
      if (page[0] !== target) {
        setPage([target, page[1]]);
        return;
      }
      node.querySelector<HTMLElement>('[data-board-ordinal="' + ordinal + '"] button')?.focus();
      focusCard.current = null;
    }
  }, [approval, editor, reading, page, board, disabled]);

  /** Keep the reviewed before image tied to the source and destination, including off-page ones. */
  async function preview(ids: string[], action: SceneRequest['action']) {
    if (locked || approval) return;
    setError('');
    setNotice('');
    setPending(true);
    try {
      const guards = ids.map((id) => {
        const chapter = chapters.get(id);
        if (!chapter?.version || blocked.has(id))
          throw Error('Resolve the chapter or refresh before reviewing.');
        return { id, version: chapter.version };
      });
      const request: SceneRequest = {
        project: workspace.project_id,
        resolvedRoot: workspace.resolved_root,
        story: storyId,
        guards,
        action,
      };
      checkSceneTabs(request, tabs);
      const result = await reviewScene(workspace.root_path, request);
      if (!alive.current) return;
      if (activeBoard.current !== board)
        throw Error('The board changed. Review the refreshed scene.');
      const label = action.repair
        ? 'Reconnect original scene'
        : action.kind === 'move'
          ? 'Move scene'
          : action.kind === 'undo'
            ? 'Undo scene change'
            : action.unwritten
              ? 'Plan scene'
              : typeof action.plan === 'object' && action.plan && 'year' in action.plan
                ? 'Change scene date'
                : 'Assign scene identity';
      setApproval({ request, preview: result, label });
      setHistory(null);
    } catch (reason) {
      if (alive.current) setError(String(reason));
    } finally {
      if (alive.current) setPending(false);
    }
  }

  /** Accept exactly one native review. Typed drafts and replaced snapshots invalidate the guard. */
  async function apply() {
    if (locked || !approval) return;
    setPending(true);
    setError('');
    const { request, preview: result } = approval;
    try {
      checkSceneTabs(request, tabs);
      if (
        request.guards.some((g) => blocked.has(g.id) || chapters.get(g.id)?.version !== g.version)
      )
        throw Error('Saved chapters changed. Cancel this review and refresh.');
      await onPublish(request, result.token);
      if (!alive.current) return;
      const action = request.action;
      const updated = result.changes[result.changes.length - 1]?.records.find((r) =>
        action.repair
          ? r.id === action.repair
          : action.unwritten
            ? r.index === null && !result.changes[0].previous?.some((p) => p.id === r.id)
            : r.index === (action.kind === 'move' ? action.to : action.index),
      );
      focusCard.current = updated ? { id: updated.id, previous: board } : null;
      setEditor(null);
      setApproval(null);
      setHistory(null);
      setNotice('Scene change saved. Use Scene history to review an undo.');
      refresh();
    } catch (reason) {
      if (alive.current) setError(String(reason));
    } finally {
      if (alive.current) setPending(false);
    }
  }

  /** History groups provide original owner order and after-versions for reversible moves. */
  async function showHistory(offset = 0) {
    if (disabled) return;
    setError('');
    setPending(true);
    try {
      const data = await invokeCommand<History>('read_scene_history', {
        path: workspace.root_path,
        project: workspace.project_id,
        resolvedRoot: workspace.resolved_root,
        story: storyId,
        offset,
      });
      if (alive.current && activeBoard.current === board) setHistory(data);
    } catch (reason) {
      if (alive.current) setError(String(reason));
    } finally {
      if (alive.current) setPending(false);
    }
  }

  const drag = useSceneDrag(board, page[0], !locked && !approval && !editor, preview);
  const editingBusy =
    locked ||
    (editor &&
      'card' in editor &&
      (blocked.has(editor.card.chapter_id) || !board.cards.includes(editor.card)));

  /** Each column pages independently. The world column never acts as a drop destination. */
  function column(rows: Row[], axis: number) {
    const heading = axis ? 'World time' : 'Manuscript order';
    const total = Math.max(1, Math.ceil(rows.length / PAGE));
    const current = Math.min(page[axis], total - 1);
    const navigate = (to: number) => setPage(axis ? [page[0], to] : [to, page[1]]);
    return (
      <section aria-label={heading} className="board-axis">
        <h4>
          {heading} · {rows.length}
        </h4>
        {total > 1 && (
          <nav aria-label={heading + ' pages'}>
            <button className="btn-ghost" disabled={!current} onClick={() => navigate(current - 1)}>
              Previous
            </button>
            <span>
              {current + 1} of {total}
            </span>
            <button
              className="btn-ghost"
              disabled={current + 1 === total}
              onClick={() => navigate(current + 1)}
            >
              Next
            </button>
          </nav>
        )}
        <div className={axis ? 'board-list' : 'board-list story-outline-list'}>
          {!rows.length && <p>{axis ? 'No written scenes to date.' : 'No scenes yet.'}</p>}
          {rows
            .slice(current * PAGE, (current + 1) * PAGE)
            .map(({ card, ordinal, caption, key, year, order }, i) => {
              const written = card.index !== null && card.state === 'written';
              const ready = written && !locked && !blocked.has(card.chapter_id);
              const previous = rows[current * PAGE + i - 1];
              const group = axis && (!i || previous?.year !== year || previous?.order !== order);
              return (
                <div key={ordinal}>
                  {!!group && (
                    <h5>
                      {year === null
                        ? 'Date unknown'
                        : 'Year ' +
                          year +
                          ' · ' +
                          (order === null ? 'order unknown' : 'order ' + order)}
                      {key && (counts.get(key) ?? 0) > 1 ? ' · tied' : ''}
                    </h5>
                  )}
                  <article
                    className="board-card"
                    data-board-ordinal={axis ? undefined : ordinal}
                    data-scene-owner={!axis && ready ? card.chapter_id : undefined}
                    data-scene-slot={card.index ?? undefined}
                  >
                    <small>
                      {card.chapter_title}{' '}
                      {card.index != null
                        ? '· Scene ' +
                          (card.index + 1) +
                          ' · ' +
                          card.words.toLocaleString() +
                          (card.words === 1 ? ' word' : ' words')
                        : ''}
                    </small>
                    <strong>{card.label}</strong>
                    <span>
                      {card.state === 'written'
                        ? card.scene_id
                          ? 'Scene ID assigned'
                          : 'Unassigned'
                        : card.state === 'planned'
                          ? 'Planned · unwritten'
                          : card.state === 'ambiguous'
                            ? 'Ambiguous · review in outline'
                            : 'Detached · review in outline'}
                    </span>
                    {!axis && card.state === 'detached' && card.scene_id && (
                      <button
                        className="btn-ghost"
                        disabled={locked || blocked.has(card.chapter_id)}
                        onClick={() =>
                          void preview([card.chapter_id], { kind: 'plan', repair: card.scene_id })
                        }
                      >
                        Review original match
                      </button>
                    )}
                    {written && <span>{caption}</span>}
                    {written && (
                      <div className="board-buttons">
                        {!axis && ready && (
                          <span
                            aria-hidden="true"
                            title="Drag to review a move"
                            className="board-grip"
                            {...drag.handle(card.chapter_id, card.index!)}
                          >
                            ⠿
                          </span>
                        )}
                        <button
                          className="btn-ghost"
                          disabled={disabled || blocked.has(card.chapter_id)}
                          ref={
                            card === returnCard && axis === (position?.axis ?? 0)
                              ? destination
                              : undefined
                          }
                          onClick={() => onOpenScene(card, { axis: axis ? 1 : 0 })}
                        >
                          Open scene
                        </button>
                        {!axis && (
                          <button
                            className="btn-ghost"
                            disabled={!ready}
                            onClick={() => setEditor({ kind: 'move', card })}
                          >
                            Move
                          </button>
                        )}
                        <button
                          className="btn-ghost"
                          disabled={!ready}
                          onClick={() => setEditor({ kind: 'date', card })}
                        >
                          Edit date
                        </button>
                        {!axis && !card.scene_id && (
                          <button
                            className="btn-ghost"
                            disabled={!ready}
                            onClick={() =>
                              void preview([card.chapter_id], {
                                kind: 'plan',
                                index: card.index,
                                plan: {},
                              })
                            }
                          >
                            Assign scene ID
                          </button>
                        )}
                      </div>
                    )}
                  </article>
                </div>
              );
            })}
        </div>
      </section>
    );
  }

  return (
    <section className="planning-board" ref={section} aria-label="Storyboard">
      <h3>Storyboard</h3>
      <p>
        Saved chapters only. Moving prose preserves dates. Editing a date preserves the manuscript
        order.
      </p>
      {!!board.omissions.length && (
        <details open>
          <summary>Incomplete story · changes paused</summary>
          <pre>{board.omissions.join('\n')}</pre>
        </details>
      )}
      {!!blocked.size && (
        <p role="status">
          Save or resolve stale, unsaved or ambiguous chapters before changing them.{' '}
          {[...blocked].map((id) => chapters.get(id)?.title ?? id).join(', ')}
        </p>
      )}
      {error && <p role="alert">{error}</p>}
      {notice && <p role="status">{notice}</p>}
      {approval ? (
        <div className="board-action">
          <h4>Review · {approval.label}</h4>
          <p>
            Check the affected chapters and plans. Recheck any facts that quote a moved passage.
          </p>
          {!!approval.request.action.repair && (
            <p>
              This restores the previous scene ID, plan and linked references to the unique matching
              passage. The chapter text will stay unchanged.
            </p>
          )}
          <Review preview={approval.preview} workspace={workspace} />
          <div className="board-buttons">
            <button
              className="btn-ghost"
              disabled={pending}
              onClick={() => {
                setApproval(null);
                setError('');
              }}
            >
              Cancel review
            </button>
            <button
              className="btn-primary"
              disabled={
                locked ||
                approval.request.guards.some(
                  (g) => blocked.has(g.id) || chapters.get(g.id)?.version !== g.version,
                )
              }
              onClick={() => void apply()}
            >
              Save scene change
            </button>
          </div>
        </div>
      ) : editor ? (
        <div className="board-action">
          <h4>
            {editor.kind === 'new'
              ? 'Plan an unwritten scene'
              : editor.card.chapter_title + ' · ' + editor.card.label}
          </h4>
          <fieldset disabled={!!editingBusy}>
            {editor.kind === 'new' ? (
              <NewPlan board={board} blocked={blocked} preview={preview} />
            ) : editor.kind === 'date' ? (
              <DateForm card={editor.card} events={events} preview={preview} />
            ) : (
              <MoveForm card={editor.card} board={board} blocked={blocked} preview={preview} />
            )}
          </fieldset>
          <button
            className="btn-ghost"
            disabled={pending}
            onClick={() => {
              setEditor(null);
              setError('');
            }}
          >
            Cancel
          </button>
        </div>
      ) : (
        <>
          <div className="board-buttons">
            <button
              className="btn-primary"
              disabled={locked || !board.chapters.some((c) => !blocked.has(c.id))}
              onClick={() => setEditor({ kind: 'new' })}
            >
              Plan a scene
            </button>
            <button
              className="btn-ghost"
              disabled={disabled}
              onClick={() => (history ? setHistory(null) : void showHistory())}
            >
              {history ? 'Hide history' : 'Scene history'}
            </button>
            <button className="btn-ghost" disabled={disabled} onClick={refresh}>
              Refresh storyboard
            </button>
          </div>
          {history && (
            <section aria-label="Scene history">
              {history.warning && <p role="alert">{history.warning}</p>}
              {!history.history.length && <p>No changes on this page.</p>}
              {history.history.map((group) => {
                const valid = group.owners.every(
                  (id, i) => !blocked.has(id) && chapters.get(id)?.version === group.versions[i],
                );
                return (
                  <div key={group.id} className="board-buttons">
                    <span>
                      {group.kind} · {group.created} ·{' '}
                      {group.owners.map((id) => chapters.get(id)?.title ?? id).join(', ')}
                    </span>
                    {valid ? (
                      <button
                        className="btn-ghost"
                        disabled={locked}
                        onClick={() =>
                          void preview(group.owners, { kind: 'undo', group: group.id })
                        }
                      >
                        Review undo
                      </button>
                    ) : (
                      <small>Chapter changed</small>
                    )}
                  </div>
                );
              })}
              {history.next != null && (
                <button
                  className="btn-ghost"
                  disabled={disabled}
                  onClick={() => void showHistory(history.next!)}
                >
                  Older changes
                </button>
              )}
            </section>
          )}
          <div className="board-columns">
            {column(reading, 0)}
            {column(world, 1)}
          </div>
        </>
      )}
    </section>
  );
}
