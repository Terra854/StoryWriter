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
import './story-outline.css';

import { sceneYear } from './scene-time';
/** Keep unknown references visible instead of replacing them with the first option. */
function describePlan(plan: ScenePlan, workspace: ProjectWorkspace) {
  const name = (id: string) =>
    workspace.world_entries?.find((e) => e.id === id)?.name ?? 'Missing entry (' + id + ')';
  const time = sceneYear(plan, workspace.timeline_events);
  return [
    plan.title,
    plan.status,
    plan.pov && 'POV ' + name(plan.pov),
    plan.location && name(plan.location),
    ...(plan.participants ?? []).map(name),
    time != null ? 'Year ' + time : plan.event ? 'Unresolved date' : '',
    plan.notes,
  ]
    .filter(Boolean)
    .join(' · ');
}

/** The desktop projection retains a missing chapter as an unavailable row. */
interface Chapter {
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

/** Keep a deliberately empty draft and count each qualified owner only once. */
function projectChapters(snapshot: Snapshot | null, tabs: OpenDocumentTab[], storyId: string) {
  const drafts = new Map(tabs.filter((t) => t.storyId === storyId).map((t) => [t.documentId, t]));
  return (snapshot?.chapters ?? []).map((chapter) => {
    const tab = drafts.get(chapter.id);
    const body = tab?.content ?? chapter.body ?? '';
    return {
      ...chapter,
      records: tab && tab.content !== chapter.body ? [] : chapter.records,
      tab,
      title: tab?.title ?? chapter.title,
      body,
      words: countManuscriptWords(body),
      ranges: sceneRanges(body),
    };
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
  const { root_path: path, project_id: project } = workspace;
  useEffect(() => {
    const node = dialog.current!;
    if (node.showModal) node.showModal();
    else node.setAttribute('open', '');
    return () => node.close?.();
  }, []);
  useEffect(() => {
    let current = true;

    void invokeCommand<Snapshot>('read_story_scenes', { path, project, story: storyId })
      .then((value) => {
        if (current && Array.isArray(value?.chapters)) setSnapshot(value);
        else if (current) setError('Could not load this outline. Refresh to retry.');
      })
      .catch((e) => {
        if (current) setError(String(e));
      });
    return () => {
      current = false;
    };
  }, [path, project, storyId, refresh]);
  const chapters = useMemo(
    () => projectChapters(snapshot, tabs, storyId),
    [snapshot, tabs, storyId],
  );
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
        return { id, version: chapter.version };
      });
      const request = { project, story: storyId, guards, action };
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
      setSnapshot(null);
      setRefresh((x) => x + 1);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }
  const words = chapters.reduce((total, c) => total + c.words, 0);
  const scenes = chapters.reduce((total, c) => total + c.ranges.length, 0);
  return (
    <dialog
      className="story-outline"
      ref={dialog}
      aria-labelledby="story-outline-heading"
      onCancel={(e) => {
        e.preventDefault();
        if (busy) return;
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
            setSnapshot(null);
            setError('');
            setRefresh((x) => x + 1);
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
              {chapters.some((c) => c.error) ? ' · Incomplete' : ''}
            </p>
            <div className="story-outline-list">
              {chapters.length === 0 && <p>Create a chapter to begin this story.</p>}
              {chapters.map((chapter) => (
                <section key={chapter.id}>
                  <h3>
                    {chapter.title}
                    {onPublish && (
                      <button
                        className="btn-ghost"
                        disabled={busy || !!chapter.error || !!chapter.warning}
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
                  {!chapter.ranges.length && !chapter.error && <p>Empty chapter</p>}
                  {chapter.ranges.map(({ start, end }, index) => (
                    <div key={start} className="scene-row">
                      <button
                        className="scene-jump"
                        onClick={() => onJump(chapter.id, chapter.body, start, end)}
                      >
                        <span>{index + 1}</span>
                        {chapter.records.find((r) => r.index === index)?.plan.title ||
                          chapter.body
                            .slice(start, Math.min(start + 85, end))
                            .trim()
                            .replace(/\s+/g, ' ')}
                      </button>
                      {onPublish && (
                        <button
                          className="btn-ghost"
                          disabled={busy || !!chapter.warning || !!chapter.error}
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
                          disabled={busy || !!chapter.warning || !!chapter.error}
                          onClick={() => {
                            setNotice('');
                            setEditing({ id: chapter.id, index, organize: true });
                          }}
                        >
                          Organize
                        </button>
                      )}
                    </div>
                  ))}
                </section>
              ))}
              {snapshot.warning && <p role="alert">{snapshot.warning}</p>}
              {!!snapshot.history?.length && (
                <details>
                  <summary>Scene history</summary>
                  {snapshot.history.map((group) => {
                    const available = group.owners.every(
                      (id, i) => chapters.find((c) => c.id === id)?.version === group.versions[i],
                    );
                    return (
                      <div className="scene-row" key={group.id}>
                        <span>
                          {group.created} · {group.kind} · {group.owners.join(', ')}
                        </span>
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
                </details>
              )}
            </div>
          </>
        )
      )}
    </dialog>
  );
}
