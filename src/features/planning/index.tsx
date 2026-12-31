/** One project-owned dialog for author planning and reader-safe inspection. */
import { type ComponentRef, useLayoutEffect, useRef, useState } from 'react';
import { useReviewLibrary, newReviewItem } from '../review/library';
import { useDraftSession, useSurfaceDraft } from '../workspace/private-drafts';
import { usePlanning, readCard, unavailable } from './library';
import { planOwner, rememberScene, resolveTarget, type PlanningTarget, type PlanningPosition } from './navigation';
import { Studio } from './studio';
import { Storyboard } from './board';
import { PlanningInsights } from './insights';
import { SeriesPlanner } from './series';
import { Advice, type Release } from './advice';
import type { PlanningProps, Track, Beat, Card } from './types';
import './planning.css';

const sections = {
  studio: 'Story & arcs',
  board: 'Storyboard',
  insights: 'Insights',
  series: 'Series & readers',
};
type Section = keyof typeof sections;
interface Props extends Pick<
  PlanningProps,
  'workspace' | 'tabs' | 'onPublish' | 'onOpenEntry' | 'onOpen'
> {
  initialStory?: string;
  initialTarget?: PlanningTarget | null;
  onRemember?: (target: PlanningTarget) => void;
  onClose: () => void;
  onJump: (card: Card, body: string, start: number, end: number) => Promise<void>;
}

/** Capture an independent follow-up, never a promise resolution or edit permission. */
function planningTask(track: Track, beat?: Beat) {
  return {
    ...newReviewItem(track.story_id, 'task'),
    origin: 'planning',
    origin_key: JSON.stringify([track.id, beat?.id ?? null]),
    title: beat?.title || track.title,
    body: beat?.notes || track.intent,
    category: 'Planning',
    provenance: track.title + (beat ? ' · ' + beat.title : ''),
  };
}

/** Create only on demand. Closing nested review returns to the original selection. */
export function PlanningWorkspace({
  workspace,
  tabs,
  initialStory,
  initialTarget,
  onRemember,
  onClose,
  onOpen,
  onOpenEntry,
  onJump,
  onPublish,
}: Props) {
  const dialog = useRef<ComponentRef<'dialog'>>(null);
  const currentTabs = useRef(tabs);
  useLayoutEffect(() => { currentTabs.current = tabs; }, [tabs]);
  const [saveHint, setSaveHint] = useState(false);
  // A hint may choose only a story still belonging to this opened project. The
  // track, beat and exact scene are checked after loading the new saved snapshot.
  const [target, setTarget] = useState(initialTarget);
  const owned = target?.owner === planOwner(workspace) &&
    workspace.stories.some(s => s.id === target.storyId && s.project_id === workspace.project_id);
  const [storyId, setStory] = useState(
    () =>
      (owned ? target.storyId : workspace.stories.find((s) => s.id === initialStory)?.id) ?? workspace.stories[0]?.id ?? '',
  );
  const [section, setSection] = useState<Section>(owned ? target.section : 'studio'),
    [focus, setFocus] = useState<string>();
  const [editing, setEditing] = useState(false),
    [discard, setDiscard] = useState<(() => void) | null>(null);
  const [reader, setReader] = useState(false),
    [release, setRelease] = useState<Release | null>(null);
  const [task, setTask] = useState<ReturnType<typeof planningTask> | null>(null);
  const [publishing, setPublishing] = useState(false);
  const session = useDraftSession();
  const markDraft = useSurfaceDraft(editing || !!task, task ? 'Planning task' : 'Narrative planning');
  const [notice, setNotice] = useState(''),
    [jumping, setJumping] = useState(false);
  const library = usePlanning(workspace, storyId);
  const review = useReviewLibrary(workspace, !!task);
  const { busy, view, error, refresh, save } = library;
  const locked = busy || jumping || review.busy || publishing;
  const [revision, reload] = useState(0);
  const top = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const node = dialog.current!;
    node.showModal?.();
    return () => node.close?.();
  }, []);
  const overlay = !!(release || discard || task);
  useLayoutEffect(() => {
    if (top.current) top.current.scrollTop = 0;
    if (overlay)
      top.current?.querySelector<HTMLElement>('[data-plan-focus] button:not([disabled])')?.focus();
  }, [section, storyId, overlay, discard]);
  const leave = (fn: () => void) => {
    if (locked) return;
    if (editing) {
      setDiscard(() => fn);
      return;
    }
    fn();
  };
  const go = (next: Section, id?: string, story = storyId) => {
    setTarget(null);
    setSection(next);
    setStory(story);
    setFocus(id);
    setNotice('');
    setReader(false);
  };
  const close = () => {
    if (release) {
      setRelease(null);
      return;
    }
    if (discard) {
      setDiscard(null);
      return;
    }
    if (task) {
      if (!review.busy) setDiscard(() => () => setTask(null));
      return;
    }
    if (!view && !task) onClose();
    else leave(onClose);
  };
  const openScene = async (card: Card, position?: PlanningPosition) => {
    setJumping(true);
    setNotice('');
    try {
      // Recheck after the async read. A newly restored draft cannot inherit a
      // prior click, even if another planning dialog has since replaced this one.
      const blocked = () => currentTabs.current.some(t =>
        t.kind === 'manuscript' && t.storyId === card.story_id && t.documentId === card.chapter_id &&
        (t.dirty || t.saving || t.pendingClose || t.content !== t.savedContent || t.diskVersion !== card.version));
      if (blocked())
        throw Error('Save or refresh this chapter before opening its scene.');
      const { body, start, end } = await readCard(workspace, card);
      if (!dialog.current?.isConnected) return;
      if (blocked()) throw Error('The chapter changed. Save or refresh before opening its scene.');
      await onJump(card, body, start, end);
      if (section !== 'series') onRemember?.(rememberScene(workspace, section, storyId, card, position));
      onClose();
    } catch (reason) {
      setNotice(String(reason));
    } finally {
      setJumping(false);
    }
  };
  const restored = view && target ? resolveTarget(target, workspace, view, tabs) : null;
  const content =
    view && storyId
      ? ({
          workspace,
          storyId,
          tabs,
          data: view.data,
          version: view.version,
          busy: locked,
          boards: view.boards,
          board: view.boards[storyId] ?? unavailable,
          focusId: restored?.target.trackId ?? focus,
          position: restored?.target,
          focusCard: restored?.card,
          save: async data => {
            const finish = session.beginWrite();
            try {
              const ok = await save(data);
              if (ok && target?.version) setTarget({ ...target, version: undefined });
              return ok;
            } finally {
              finish();
            }
          },
          refresh,
          onPublish: async (request, token) => {
            const finish = session.beginWrite();
            setPublishing(true);
            try {
              await onPublish(request, token);
            } finally {
              finish();
              setPublishing(false);
            }
          },
          onOpenEntry: (entryId, factId) =>
            leave(() => {
              onClose();
              onOpenEntry(entryId, factId);
            }),
          onOpen: async (anchor) => {
            const ok = await onOpen(anchor);
            if (ok) onClose();
            else setNotice('This source changed. Refresh before opening it.');
            return ok;
          },
          onOpenPlan: (id) =>
            leave(() => go('studio', id, view.data.tracks.find((t) => t.id === id)?.story_id)),
          onTask: (track, beat) => {
            setNotice('');
            setTask(planningTask(track, beat));
          },
          onAdvice: (text, recheck) => setRelease({ text, recheck }),
          onReaderMode: setReader,
          onEditing: setEditing,
        } satisfies Omit<PlanningProps, 'onOpenScene'>)
      : null;
  const Component = {
    studio: Studio,
    board: Storyboard,
    insights: PlanningInsights,
    series: SeriesPlanner,
  }[section];

  return (
    <dialog
      className="modal planning-shell"
      onInputCapture={markDraft}
      onClickCapture={markDraft}
      ref={dialog}
      aria-labelledby="planning-title"
      onKeyDown={(e) => {
        e.stopPropagation();
        if (e.nativeEvent.isComposing || e.keyCode === 229) return;
        // A plan contains independent forms. Saving the manuscript or guessing which
        // form to submit would bypass the author's explicit review.
        if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 's' && !e.altKey) {
          e.preventDefault();
          setSaveHint(true);
        } else if (saveHint) setSaveHint(false);
      }}
      onCancel={(e) => {
        e.preventDefault();
        close();
      }}
    >
      <header className="planning-head">
        <h2 id="planning-title">{reader ? 'Reader view' : 'Narrative planning'}</h2>
        {!reader && !overlay && (
          <>
            <select
              aria-label="Planning story"
              value={storyId}
              disabled={locked}
              onChange={(e) => {
                const s = e.target.value;
                leave(() => go(section, undefined, s));
              }}
            >
              {workspace.stories.map((story) => (
                <option key={story.id} value={story.id}>
                  {story.name}
                </option>
              ))}
            </select>
            <button
              className="btn-ghost"
              disabled={locked}
              onClick={() =>
                leave(() => {
                  reload((n) => n + 1);
                  refresh();
                })
              }
            >
              Refresh planning
            </button>
          </>
        )}
        <button
          className="modal-x"
          aria-label="Close planning"
          onClick={close}
          disabled={!!view && locked && !release}
        >
          ×
        </button>
      </header>
      {saveHint && (
        <div className="planning-head" role="status">
          Manuscript shortcuts are paused while planning is open.
          {!reader && !overlay && ' Use the Save button in the form you are editing.'}
        </div>
      )}
      {!reader && !overlay && (
        <nav aria-label="Planning tools" className="planning-nav">
          {(Object.keys(sections) as Section[]).map((key) => (
            <button
              key={key}
              aria-pressed={section === key}
              disabled={locked}
              onClick={() => {
                if (key !== section) leave(() => go(key));
              }}
            >
              {sections[key]}
            </button>
          ))}
        </nav>
      )}
      <div className="planning-body" ref={top}>
        {discard && (
          <div data-plan-focus="" role="alert">
            <h3>{task ? 'Discard unsaved revision task?' : 'Discard unsaved planning changes?'}</h3>
            <button className="btn-ghost" onClick={() => setDiscard(null)}>
              Keep editing
            </button>
            <button
              className="btn-primary"
              onClick={() => {
                setDiscard(null);
                if (!task) {
                  setEditing(false);
                  reload((n) => n + 1);
                }
                discard();
              }}
            >
              Discard changes
            </button>
          </div>
        )}
        {release && (
          <div data-plan-focus="">
            <Advice
              workspace={workspace}
              version={view?.version ?? ''}
              release={release}
              close={() => setRelease(null)}
            />
          </div>
        )}
        {task && !discard && (
          <section data-plan-focus="" className="planning-task">
            <h3>New revision task</h3>
            <p>
              This saves a private copy in the editorial notebook. Completing it leaves the plan
              unchanged.
            </p>
            <label>
              Task title
              <input
                maxLength={200}
                value={task.title}
                disabled={review.busy}
                onChange={(e) => setTask({ ...task, title: e.target.value })}
              />
            </label>
            <label>
              Task details
              <textarea
                maxLength={16000}
                value={task.body}
                disabled={review.busy}
                onChange={(e) => setTask({ ...task, body: e.target.value })}
              />
            </label>
            {review.error && <p role="alert">{review.error}</p>}
            <button className="btn-ghost" disabled={review.busy} onClick={close}>
              Cancel task
            </button>
            <button
              className="btn-primary"
              disabled={!review.data || review.busy || !task.title.trim()}
              onClick={async () => {
                if (await review.save({ action: 'save_item', item: task })) {
                  setTask(null);
                  setNotice('Revision task saved to the editorial notebook.');
                }
              }}
            >
              Save revision task
            </button>
          </section>
        )}
        <div hidden={overlay}>
          {!reader && error && <p role="alert">{error}</p>}
          {!reader && notice && <p role="status">{notice}</p>}
          {!reader && target && view && !restored && (
            <p role="alert">The original plan or scene changed or is unavailable. Check the saved plan before continuing.</p>
          )}
          {busy && !reader && <p role="status">Updating planning…</p>}
          {!storyId && <p>Create a story before planning.</p>}
          {content && (
            <Component
              key={JSON.stringify([storyId, revision, focus])}
              {...content}
              onOpenScene={(card, position) => leave(() => void openScene(card, position))}
            />
          )}
        </div>
      </div>
    </dialog>
  );
}
