/** Story-wide navigation reuses open buffers and loads the remaining chapters once on demand. */
import { type ComponentRef, useEffect, useRef, useState, useMemo } from 'react';
import { invokeCommand } from '../../shared/api/tauriClient';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import type { OpenDocumentTab } from './multiple-document-tabs.types';
import { sceneRanges } from './scene-boundaries';
import { countManuscriptWords } from './word-and-scene-counts.store';
import { ScenePlanForm, type SceneRecord, type ScenePlan } from './scene-plan';
import { checkSceneTabs, reviewScene, type ScenePreview, type SceneRequest } from './scene-change';
import { SceneOrganizer } from './scene-organizer';
import { useSceneDrag } from './scene-drag';
import './story-outline.css';

import { orderedYear } from '../world/chronology';
import { ownedSceneReferences, sceneOrder, sceneYear } from './scene-time';
/** Keep unknown references visible instead of replacing them with the first option. */
function describePlan(plan: ScenePlan, workspace: ProjectWorkspace) {
  const entries = ownedSceneReferences(workspace.world_entries, workspace.project_id);
  const name = (id: string) =>
    entries.find((e) => e.id === id)?.name ?? 'Missing entry (' + id + ')';
  const events = ownedSceneReferences(workspace.timeline_events, workspace.project_id);
  const time = sceneYear(plan, events);
  return [
    plan.title,
    plan.status,
    plan.pov && 'POV ' + name(plan.pov),
    plan.location && name(plan.location),
    ...(plan.participants ?? []).map(name),
    time != null
      ? 'Year ' + orderedYear(time, sceneOrder(plan, events))
      : plan.event
        ? 'Unresolved date'
        : '',
    plan.notes,
  ]
    .filter(Boolean)
    .join(' · ');
}

/** The desktop projection retains a missing chapter as an unavailable row. */
interface Chapter {
  order?: number;
  id: string;
  title: string;
  body?: string;
  version?: string;
  error?: string;
  warning?: string;
  records: SceneRecord[];
}
/** Story data belongs to one project and one navigation session. */
interface Snapshot {
  chapters: Chapter[];
  warning?: string;
  owners?: string[];
  total?: number;
  next?: number;
  history: { id: string; kind: string; created: string; owners: string[]; versions: string[] }[];
}
/** The shell alone owns tab activation and the verified editor jump. */
interface Props {
  workspace: ProjectWorkspace;
  storyId: string;
  tabs: OpenDocumentTab[];
  onJump: (id: string, body: string, start: number, end: number) => void;
  onClose: () => void;
  onPublish?: (request: SceneRequest, token: string) => Promise<void>;
}

/** Chapter objects survive subsequent page arrivals. A changed draft invalidates only its own analysis. */
const projections = new WeakMap<
  Chapter,
  {
    body: string;
    words: number;
    ranges: ReturnType<typeof sceneRanges>;
    plans: Map<number | null, SceneRecord>;
  }
>();

/** Keep a deliberately empty draft and count each qualified owner only once. */
function projectChapters(snapshot: Snapshot | null, tabs: OpenDocumentTab[], storyId: string) {
  const drafts = new Map(tabs.filter((t) => t.storyId === storyId).map((t) => [t.documentId, t]));
  // Identify copied records across the complete loaded story before enabling edits.
  const ids = new Set<string>();
  const duplicates = new Set<string>();
  for (const chapter of snapshot?.chapters ?? []) {
    for (const record of chapter.records) {
      if (ids.has(record.id)) duplicates.add(record.id);
      ids.add(record.id);
    }
  }
  return (snapshot?.chapters ?? []).map((chapter) => {
    const tab = drafts.get(chapter.id);
    const body = tab?.content ?? chapter.body ?? '';
    let projection = projections.get(chapter);
    const records = tab && tab.content !== chapter.body ? [] : chapter.records;
    if (!projection || projection.body !== body) {
      projection = {
        body,
        words: countManuscriptWords(body),
        ranges: sceneRanges(body),
        plans: new Map(records.map((r) => [r.index, r])),
      };
      projections.set(chapter, projection);
    }
    return {
      ...chapter,
      duplicated: chapter.records.some((r) => duplicates.has(r.id)),
      records,
      tab,
      title: tab?.title ?? chapter.title,
      ...projection,
    };
  });
}

/** Page by actual scene rows, reserving a place for an empty or unavailable chapter. */
function pageRows(chapters: ReturnType<typeof projectChapters>, page: number) {
  let offset = 0;
  return chapters.flatMap((chapter) => {
    const size = Math.max(1, chapter.ranges.length);
    const start = page * 50 - offset;
    offset += size;
    if (start >= size || start + 50 <= 0) return [];
    const first = Math.max(0, start);
    return [{ chapter, first, ranges: chapter.ranges.slice(first, start + 50) }];
  });
}

/** Show the chapter sequence in a native focus-trapped dialog with direct passage activation. */
export function StoryOutline({ workspace, storyId, tabs, onJump, onClose, onPublish }: Props) {
  const dialog = useRef<ComponentRef<'dialog'>>(null);
  const [editing, setEditing] = useState<{ id: string; index: number; organize?: boolean } | null>(
    null,
  );
  const [review, setReview] = useState<{ request: SceneRequest; preview: ScenePreview } | null>(
    null,
  );
  const [busy, setBusy] = useState(false);
  const [notice, setNotice] = useState('');
  const [snapshot, setSnapshot] = useState<Snapshot | null>(null);
  const [error, setError] = useState('');
  const [refresh, setRefresh] = useState(0);
  const { root_path: path, project_id: project, resolved_root: resolvedRoot } = workspace;
  const [page, setPage] = useState(0);
  const pendingFocus = useRef<'first' | 'last' | null>(null);
  const [inspection, setInspection] = useState<{
    group: string;
    plans: { owner: string; id: string; plan: ScenePlan }[];
  } | null>(null);
  const [historyOffset, setHistoryOffset] = useState<number | null>(null);
  const [history, setHistory] = useState<Pick<Snapshot, 'history' | 'warning' | 'next'> | null>(
    null,
  );
  useEffect(() => {
    if (historyOffset === null) return;
    let current = true;
    void invokeCommand<Snapshot>('read_scene_history', {
      path,
      project,
      resolvedRoot,
      story: storyId,
      offset: historyOffset,
    })
      .then((result) => {
        if (current) setHistory(result);
      })
      .catch((reason) => {
        if (current) setHistory({ history: [], warning: String(reason) });
      });
    return () => {
      current = false;
    };
  }, [historyOffset, path, project, resolvedRoot, storyId, refresh]);
  useEffect(() => {
    const node = dialog.current!;
    if (node.showModal) node.showModal();
    else node.setAttribute('open', '');
    return () => node.close?.();
  }, []);
  useEffect(() => {
    let current = true;

    // Start with the workspace order, then discover files added since it opened.
    // Only one batch can be outstanding. Cleanup stops both publication and the next read.
    async function load() {
      const known = (workspace.documents ?? []).filter((d) => d.story_id === storyId);
      const owners = new Set(known.map((d) => d.id));
      if (owners.size !== known.length)
        throw Error('Ambiguous chapter owners. Repair the story before continuing.');
      const queue = [...owners];
      const chapters: Chapter[] = [];
      let catalog = true;
      do {
        const ids = queue.splice(0, catalog ? 10 : 24);
        const value = await invokeCommand<Snapshot>('read_story_scenes', {
          path,
          project,
          resolvedRoot,
          story: storyId,
          ids,
          catalog,
        });
        if (!current) return;
        if (!Array.isArray(value?.chapters))
          throw Error('Could not load this outline. Refresh to retry.');
        if (catalog)
          for (const id of value.owners ?? []) {
            if (!owners.has(id)) {
              queue.push(id);
              owners.add(id);
            }
          }
        catalog = false;
        if (
          ids.length &&
          (ids.length !== value.chapters.length || ids.some((id, i) => value.chapters[i].id !== id))
        )
          throw Error('Chapter owners changed. Refresh the outline.');
        chapters.push(...value.chapters);
        if (!queue.length) chapters.sort((a, b) => (a.order ?? Infinity) - (b.order ?? Infinity));
        setSnapshot({
          ...value,
          chapters: chapters.slice(),
          total: chapters.length + queue.length,
        });
      } while (current && queue.length);
    }
    void load().catch((e) => {
      if (current) setError(String(e));
    });
    return () => {
      current = false;
    };
  }, [path, project, resolvedRoot, storyId, refresh, workspace.documents]);
  const chapters = useMemo(
    () => projectChapters(snapshot, tabs, storyId),
    [snapshot, tabs, storyId],
  );
  const pending = !!snapshot && chapters.length < (snapshot.total ?? 0);
  const rows = chapters.reduce((sum, c) => sum + Math.max(1, c.ranges.length), 0);
  const lastPage = Math.max(0, Math.ceil(rows / 50) - 1);
  const currentPage = Math.min(page, lastPage);
  const visible = pageRows(chapters, currentPage);
  /** Focus a real passage after paging, or the section when an entire page is unavailable. */
  function navigate(next: number, focus: 'first' | 'last' = 'first') {
    pendingFocus.current = focus;
    setPage(next);
  }
  useEffect(() => {
    const node = dialog.current;
    if (!node || !pendingFocus.current) return;
    const buttons = node.querySelectorAll<HTMLButtonElement>('.scene-jump');
    const target =
      buttons[pendingFocus.current === 'last' ? buttons.length - 1 : 0] ??
      node.querySelector<HTMLElement>('.story-outline-list');
    pendingFocus.current = null;
    target?.focus();
    target?.scrollIntoView?.({ block: 'nearest' });
  }, [currentPage]);
  /** Reset the page and any history lookup together when explicitly replacing a snapshot. */
  function reload() {
    setPage(0);
    showHistory(null);
    setSnapshot(null);
    setError('');
    setRefresh((x) => x + 1);
  }
  /** Clear obsolete results before issuing a different history request. */
  function showHistory(offset: number | null) {
    setHistory(null);
    setInspection(null);
    setHistoryOffset(offset);
  }
  // A form change replaces the focused button. Put keyboard navigation in the new view.
  useEffect(() => {
    const node = dialog.current;
    if (!node) return;
    if (review) node.querySelector<HTMLButtonElement>('.scene-actions button')?.focus();
    else if (editing)
      node.querySelector<HTMLElement>('.scene-form :is(input,select,textarea)')?.focus();
    else if (snapshot && !node.contains(document.activeElement))
      node.querySelector<HTMLButtonElement>('header button')?.focus();
  }, [review, editing, snapshot]);
  const selected = chapters.find((c) => c.id === editing?.id);
  const record = selected?.records.find((r) => r.index === editing?.index);

  /** Load private plan content only for the requested, verified group. */
  async function inspect(group: string) {
    setInspection(null);
    setError('');
    setBusy(true);
    try {
      const result = await invokeCommand<{ plans: NonNullable<typeof inspection>['plans'] }>(
        'inspect_scene_history',
        { path, project, resolvedRoot, story: storyId, group },
      );
      setInspection({ group, plans: result.plans });
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
    }
  }

  /** Never replace an unavailable target with an invented empty chapter. */
  async function preview(ids: string[], action: SceneRequest['action']) {
    setError('');
    setNotice('');
    setBusy(true);
    try {
      const guards = ids.map((id) => {
        const chapter = chapters.find((c) => c.id === id);
        if (!chapter?.version || chapter.error || chapter.warning)
          throw Error('Refresh or repair the chapter before editing.');
        if (chapter.duplicated && action.kind !== 'separate')
          throw Error('Make the copied scenes independent before editing this chapter.');
        return { id, version: chapter.version };
      });
      const request = { project, resolvedRoot, story: storyId, guards, action };
      checkSceneTabs(request, tabs);
      const result = await reviewScene(path, request);
      setReview({ request, preview: result });
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }
  /** Refresh from disk only after both chapter acknowledgements have arrived. */
  async function apply() {
    if (!review || !onPublish || busy) return;
    setBusy(true);
    setError('');
    try {
      checkSceneTabs(review.request, tabs);
      await onPublish(review.request, review.preview.token);
      setReview(null);
      setEditing(null);
      setNotice('Scene change saved.');
      reload();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }
  const words = chapters.reduce((total, c) => total + c.words, 0);
  const scenes = chapters.reduce((total, c) => total + c.ranges.length, 0);
  const movable = !!onPublish && !pending && !busy && !review && !editing;
  const drag = useSceneDrag(chapters, currentPage, movable, preview);
  /** Do not advertise a drop on stale, unavailable, or unsaved content. The preview and
   * application perform the authoritative checks again if a tab changes during review. */
  function moveOwner(chapter: (typeof chapters)[number]) {
    const { tab, version } = chapter;
    if (!movable || !version || chapter.error || chapter.warning || chapter.duplicated)
      return undefined;
    if (tab && (tab.dirty || tab.saving || tab.pendingClose || tab.diskVersion !== version))
      return undefined;
    return chapter.id;
  }
  return (
    <dialog
      className="story-outline"
      ref={dialog}
      aria-labelledby="story-outline-heading"
      onCancel={(e) => {
        e.preventDefault();
        if (drag.cancel() || busy) return;
        if (review) {
          setReview(null);
          setError('');
        } else if (!editing) onClose();
      }}
    >
      <header>
        <div>
          <h2 id="story-outline-heading">Story outline</h2>
          <span>{workspace.stories.find((s) => s.id === storyId)?.name}</span>
        </div>
        <button
          className="btn-ghost"
          disabled={busy || !!review || !!editing}
          onClick={() => {
            reload();
          }}
        >
          Refresh
        </button>
        <button className="btn-ghost" disabled={busy || !!editing || !!review} onClick={onClose}>
          Close
        </button>
      </header>
      {notice && <p role="status">{notice}</p>}
      {error && <p role="alert">{error}</p>}
      {!snapshot && !error && <p role="status">Reading chapters…</p>}
      {review ? (
        <div className="story-outline-list">
          <h3>Review scene change</h3>
          <p>
            Confirm the text and plans below. Review any facts quoting a moved passage before using
            them again.
          </p>
          {review.request.action.kind === 'recover_plan' && (
            <p>
              Save a separate unassigned plan without changing the prose or reversing later edits.
            </p>
          )}
          {review.request.action.kind === 'separate' && (
            <p>
              Give copied scenes new identities in this chapter. The other chapters stay unchanged.
            </p>
          )}
          {review.preview.changes.map((c) => (
            <section key={c.id}>
              <h3>{c.title}</h3>
              {c.before !== c.after && (
                <div className="scene-compare">
                  <div>
                    Before<pre>{c.before || '(Empty chapter)'}</pre>
                  </div>
                  <div>
                    After<pre>{c.after || '(Empty chapter)'}</pre>
                  </div>
                </div>
              )}
              {(
                [
                  ['Previous plans', c.previous],
                  ['Resulting plans', c.records],
                ] as const
              ).map(([label, items]) => (
                <div key={label}>
                  <strong>{label}</strong>
                  {items?.length ? (
                    items.map((item) => (
                      <p key={item.id}>
                        {item.index === null
                          ? item.prefix
                            ? 'Unresolved'
                            : 'Planned'
                          : 'Scene ' + (item.index + 1)}{' '}
                        · {describePlan(item.plan, workspace) || 'Untitled'}
                      </p>
                    ))
                  ) : (
                    <p>None</p>
                  )}
                </div>
              ))}
            </section>
          ))}
          <div className="scene-actions">
            <button
              className="btn-ghost"
              disabled={busy}
              onClick={() => {
                setReview(null);
                setError('');
              }}
            >
              Cancel
            </button>
            <button className="btn-primary" disabled={busy} onClick={apply}>
              Apply change
            </button>
          </div>
        </div>
      ) : null}
      {/* Retain the edited fields and destination when returning from review. */}
      {editing && selected ? (
        <div hidden={!!review} className="story-outline-list">
          {editing.organize ? (
            <SceneOrganizer
              chapter={selected}
              chapters={chapters}
              index={editing.index}
              busy={busy}
              preview={preview}
              cancel={() => {
                setEditing(null);
                setError('');
              }}
            />
          ) : (
            <ScenePlanForm
              workspace={workspace}
              plan={record?.plan ?? {}}
              busy={busy}
              onCancel={() => {
                setEditing(null);
                setError('');
              }}
              onReview={(plan) =>
                preview([selected.id], { kind: 'plan', index: editing.index, plan })
              }
            />
          )}
          {!editing.organize &&
            (!record || Object.keys(record.plan).length === 0) &&
            selected.records
              .filter((r) => r.index === null)
              .map((r) => (
                <button
                  className="btn-ghost"
                  key={r.id}
                  disabled={busy}
                  onClick={() =>
                    preview([selected.id], { kind: 'plan', index: editing.index, reassign: r.id })
                  }
                >
                  Reassign {r.plan.title || r.prefix} to this scene
                </button>
              ))}
        </div>
      ) : (
        !review &&
        snapshot && (
          <>
            <p className="scene-total" role="status">
              {words.toLocaleString()} words · {scenes} {scenes === 1 ? 'scene' : 'scenes'}
              {pending
                ? ' · Reading ' + chapters.length + ' of ' + snapshot.total + ' chapters'
                : ''}
              {pending || chapters.some((c) => c.error) ? ' · Incomplete' : ''}
              {movable && scenes > 0 && (
                <small className="scene-drag-hint">
                  Drag a grip above or below a scene, or onto a chapter title to append. Review
                  before saving.
                </small>
              )}
            </p>
            {lastPage > 0 && (
              <nav className="scene-pages" aria-label="Story outline pages">
                <button className="btn-ghost" disabled={!currentPage} onClick={() => navigate(0)}>
                  First page
                </button>
                <button
                  className="btn-ghost"
                  disabled={!currentPage}
                  onClick={() => navigate(currentPage - 1)}
                >
                  Previous page
                </button>
                <span>
                  {currentPage + 1} / {lastPage + 1}
                </span>
                <button
                  className="btn-ghost"
                  disabled={currentPage === lastPage}
                  onClick={() => navigate(currentPage + 1)}
                >
                  Next page
                </button>
                <button
                  className="btn-ghost"
                  disabled={pending || currentPage === lastPage}
                  onClick={() => navigate(lastPage, 'last')}
                >
                  Last page
                </button>
              </nav>
            )}
            <div className="story-outline-list" tabIndex={-1}>
              {chapters.length === 0 && <p>Create a chapter to begin this story.</p>}
              {visible.map(({ chapter, first, ranges }) => (
                <section key={chapter.id}>
                  <h3
                    data-scene-owner={moveOwner(chapter)}
                    data-scene-end=""
                    data-scene-slot={chapter.ranges.length}
                  >
                    {chapter.title}
                    {onPublish && (
                      <button
                        className="btn-ghost"
                        disabled={
                          busy ||
                          pending ||
                          chapter.duplicated ||
                          !!chapter.error ||
                          !!chapter.warning
                        }
                        onClick={() => setEditing({ id: chapter.id, index: -1, organize: true })}
                      >
                        Add scene
                      </button>
                    )}
                    <small>
                      {chapter.tab?.dirty ? 'Draft · ' : ''}
                      {chapter.words.toLocaleString()} words
                    </small>
                  </h3>
                  {chapter.tab?.dirty && (
                    <p>Save your draft to review scene plans and organize passages.</p>
                  )}
                  {chapter.duplicated && (
                    <div role="alert">
                      Another chapter uses the same scene identity. Choose the copy to give it new
                      identities. Its text and plans stay in place.
                      {onPublish && (
                        <button
                          className="btn-ghost"
                          disabled={busy || pending || !!chapter.error || !!chapter.warning}
                          onClick={() => preview([chapter.id], { kind: 'separate' })}
                        >
                          Make scenes independent
                        </button>
                      )}
                    </div>
                  )}
                  {chapter.warning && <p role="alert">{chapter.warning}</p>}
                  {chapter.records
                    .filter((r) => r.index === null)
                    .map((r) => (
                      <p role={r.prefix ? 'alert' : undefined} key={r.id}>
                        {r.prefix ? 'Unresolved plan' : 'Planned scene'} ·{' '}
                        {r.plan.title || r.prefix}. Open Details on the matching unplanned scene to
                        reassign it.
                      </p>
                    ))}
                  {chapter.error && <p role="alert">{chapter.error}</p>}
                  {!chapter.ranges.length && !chapter.error && (
                    <p data-scene-owner={moveOwner(chapter)} data-scene-end="" data-scene-slot={0}>
                      Empty chapter
                    </p>
                  )}
                  {ranges.map(({ start, end }, localIndex) => {
                    const index = first + localIndex;
                    return (
                      <div
                        key={start}
                        className="scene-row"
                        data-scene-owner={moveOwner(chapter)}
                        data-scene-slot={index}
                      >
                        {moveOwner(chapter) && (
                          <span
                            className="scene-grip"
                            aria-hidden="true"
                            title="Drag to review a move, or choose Organize"
                            {...drag.handle(chapter.id, index)}
                          />
                        )}
                        <button
                          className="scene-jump"
                          onClick={() => onJump(chapter.id, chapter.body, start, end)}
                        >
                          <span>{index + 1}</span>
                          {chapter.plans.get(index)?.plan.title ||
                            chapter.body
                              .slice(start, Math.min(start + 85, end))
                              .trim()
                              .replace(/\s+/g, ' ')}
                        </button>
                        {onPublish && (
                          <button
                            className="btn-ghost"
                            disabled={
                              busy ||
                              pending ||
                              chapter.duplicated ||
                              !!chapter.warning ||
                              !!chapter.error
                            }
                            onClick={() => {
                              setNotice('');
                              setEditing({ id: chapter.id, index });
                            }}
                          >
                            Details
                          </button>
                        )}
                        {onPublish && (
                          <button
                            className="btn-ghost"
                            disabled={
                              busy ||
                              pending ||
                              chapter.duplicated ||
                              !!chapter.warning ||
                              !!chapter.error
                            }
                            onClick={() => {
                              setNotice('');
                              setEditing({ id: chapter.id, index, organize: true });
                            }}
                          >
                            Organize
                          </button>
                        )}
                      </div>
                    );
                  })}
                </section>
              ))}
              {snapshot.warning && <p role="alert">{snapshot.warning}</p>}
              {!pending && (
                <details onToggle={(e) => showHistory(e.currentTarget.open ? 0 : null)}>
                  <summary>Scene history</summary>
                  {historyOffset !== null && !history && <p role="status">Checking history…</p>}
                  {history?.warning && <p role="alert">{history.warning}</p>}
                  {history && !history.history.length && <p>No verified changes on this page.</p>}
                  {history?.history.map((group) => {
                    const available = group.owners.every(
                      (id, i) => chapters.find((c) => c.id === id)?.version === group.versions[i],
                    );
                    return (
                      <div className="scene-row" key={group.id}>
                        <span>
                          {group.created} · {group.kind} · {group.owners.join(', ')}
                        </span>
                        <button
                          className="btn-ghost"
                          disabled={busy}
                          onClick={() => inspect(group.id)}
                        >
                          Inspect plans
                        </button>
                        {inspection?.group === group.id && (
                          <div>
                            {!inspection.plans.length && <p>No saved plans before this change.</p>}
                            {inspection.plans.map(({ owner, id, plan }) => (
                              <div key={JSON.stringify([owner, id])}>
                                <p>
                                  {owner} · {describePlan(plan, workspace) || 'Untitled'}
                                </p>
                                {onPublish &&
                                  chapters.some(
                                    (c) =>
                                      c.id === owner && !c.error && !c.warning && !c.duplicated,
                                  ) && (
                                    <button
                                      className="btn-ghost"
                                      disabled={busy}
                                      onClick={() =>
                                        preview([owner], {
                                          kind: 'recover_plan',
                                          group: group.id,
                                          record: id,
                                        })
                                      }
                                    >
                                      Recover as unassigned
                                    </button>
                                  )}
                              </div>
                            ))}
                          </div>
                        )}
                        {available ? (
                          <button
                            className="btn-ghost"
                            disabled={busy}
                            onClick={() => preview(group.owners, { kind: 'undo', group: group.id })}
                          >
                            Review reversal
                          </button>
                        ) : (
                          <small>Chapter changed</small>
                        )}
                      </div>
                    );
                  })}
                  <div className="scene-pages">
                    {!!historyOffset && (
                      <button
                        className="btn-ghost"
                        onClick={() => showHistory(Math.max(0, historyOffset - 20))}
                      >
                        Newer changes
                      </button>
                    )}
                    {history?.next != null && (
                      <button className="btn-ghost" onClick={() => showHistory(history.next!)}>
                        Older changes
                      </button>
                    )}
                  </div>
                </details>
              )}
            </div>
          </>
        )
      )}
    </dialog>
  );
}
