/** Opt-in author-only scene context. Nothing from this component enters model or reader inputs. */
import { useEffect, useMemo, useState } from 'react';
import { invokeCommand } from '../../shared/api/tauriClient';
import type { OpenDocumentTab } from '../editor/multiple-document-tabs.types';
import type { SceneRecord } from '../editor/scene-plan';
import { sceneRanges, sourceOffset } from '../editor/scene-boundaries';
import { ownedSceneReferences, sceneYear } from '../editor/scene-time';
import { isReviewClosed, type ReviewData, type ReviewItem } from '../review/library';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import { planningOwner } from './library';
import { rememberScene, taskTarget, type PlanningTarget } from './navigation';
import { kinds, states } from './studio/model';
import type { Beat, BoardData, Card, PlanData, Track } from './types';
import './context.css';

/** The shell supplies the active editor's LF position and owns every navigation action. */
interface Props {
  workspace: ProjectWorkspace;
  tab: OpenDocumentTab | null;
  position: number;
  onOpenPlan: (target: PlanningTarget) => void;
  onOpenTask: (id: string, storyId: string) => void;
}

/** Only the active chapter's verified records are retained, even on long storyboards. */
interface SavedScene {
  card: Card;
  notes: string;
  links: { track: Track; beat: Beat }[];
  tasks: ReviewItem[];
}

/** Scene spans are ordered and disjoint. Cursors in separators have no inferred owner. */
function containingScene(ranges: ReturnType<typeof sceneRanges>, start: number, end = start) {
  let low = 0,
    high = ranges.length;
  while (low < high) {
    const mid = (low + high) >>> 1;
    if (ranges[mid].end < start) low = mid + 1;
    else high = mid;
  }
  const range = ranges[low];
  return range && start >= range.start && end <= range.end ? low : -1;
}

/** One explicit expansion reads the current story, never all books on each cursor movement. */
async function loadSceneSummary(
  workspace: ProjectWorkspace,
  tab: OpenDocumentTab,
  active: () => boolean,
) {
  const owner = planningOwner(workspace);
  const story = tab.storyId!,
    chapter = tab.documentId!;
  const location = {
    path: owner.project_path,
    project: owner.project_id,
    resolvedRoot: owner.resolved_root,
    story,
  };
  const [board, plans, review] = await Promise.all([
    invokeCommand<BoardData>('read_storyboard', location),
    invokeCommand<{ data: PlanData; version: string }>('read_planning', { owner }),
    invokeCommand<ReviewData>('read_editorial', { owner }),
  ]);
  if (
    !active() ||
    board.omissions.length ||
    board.chapters.filter((c) => c.id === chapter && c.version === tab.diskVersion).length !== 1 ||
    !plans.version ||
    !review.version
  )
    throw new Error('incomplete');
  // The storyboard intentionally omits private synopses. Fetch only this chapter, after
  // checking that its saved files fit the native storyboard's size and identity limits.
  const result = await invokeCommand<{
    chapters: {
      id: string;
      body: string;
      version: string;
      records: SceneRecord[];
      error?: string;
      warning?: string;
    }[];
  }>('read_story_scenes', { ...location, ids: [chapter], catalog: false });
  const source = result.chapters[0];
  if (
    !active() ||
    result.chapters.length !== 1 ||
    source.id !== chapter ||
    source.error ||
    source.warning ||
    source.version !== tab.diskVersion ||
    source.body !== tab.content
  )
    throw new Error('changed');
  const ranges = sceneRanges(tab.content);
  const sceneIds = new Map<string, number>();
  for (const card of board.cards) {
    if (card.story_id !== story) throw new Error('owner');
    if (card.scene_id) sceneIds.set(card.scene_id, (sceneIds.get(card.scene_id) ?? 0) + 1);
  }
  const byIndex = new Map<number, SavedScene>();
  const byId = new Map<string, SavedScene>();
  const records = new Map(source.records.map((record) => [record.id, record]));
  if (records.size !== source.records.length) throw new Error('duplicate records');
  for (const card of board.cards) {
    if (card.chapter_id !== chapter || card.state !== 'written' || card.index === null) continue;
    const range = ranges[card.index];
    if (
      !range ||
      range.start !== card.start ||
      range.end !== card.end ||
      card.version !== tab.diskVersion ||
      byIndex.has(card.index)
    )
      throw new Error('range');
    const record = card.scene_id ? records.get(card.scene_id) : undefined;
    if (
      card.scene_id &&
      (sceneIds.get(card.scene_id) !== 1 || !record || record.index !== card.index)
    )
      throw new Error('ambiguous');
    const saved: SavedScene = { card, notes: record?.plan.notes ?? '', links: [], tasks: [] };
    byIndex.set(card.index, saved);
    if (card.scene_id) byId.set(card.scene_id, saved);
  }
  const planningTasks = new Map<string, ReviewItem[]>();
  const anchored: ReviewItem[] = [];
  for (const item of review.items) {
    if (item.kind !== 'task' || isReviewClosed(item)) continue;
    const target = taskTarget(workspace, item);
    if (target) {
      const key = JSON.stringify([item.story_id, target.trackId, target.beatId]);
      const items = planningTasks.get(key) ?? [];
      items.push(item);
      planningTasks.set(key, items);
    }
    if (item.story_id === story && item.document_id === chapter && item.anchor) anchored.push(item);
  }
  for (const track of plans.data.tracks) {
    if (track.story_id !== story && !track.story_ids.includes(story)) continue;
    for (const beat of track.beats) {
      for (const link of beat.scenes) {
        const saved = link.story_id === story ? byId.get(link.scene_id) : undefined;
        if (!saved) continue;
        saved.links.push({ track, beat });
      }
    }
  }
  // A historical quotation by itself cannot identify a current task location. Hash the
  // complete body only if there are open passage tasks in this specific chapter.
  if (anchored.length) {
    const digest = await globalThis.crypto.subtle.digest(
      'SHA-256',
      new globalThis.TextEncoder().encode(tab.content),
    );
    const version = Array.from(new Uint8Array(digest), (b) => b.toString(16).padStart(2, '0')).join(
      '',
    );
    for (const task of anchored) {
      const a = task.anchor!;
      if (
        a.source.project_id !== workspace.project_id ||
        a.source.kind !== 'manuscript' ||
        a.source.story_id !== story ||
        a.source.document_id !== chapter ||
        a.field !== 'body' ||
        a.version !== version ||
        !a.quote ||
        tab.content.slice(a.start, a.end) !== a.quote
      )
        continue;
      const index = containingScene(ranges, a.start, a.end);
      byIndex.get(index)?.tasks.push(task);
    }
  }
  return { byIndex, ranges, planningTasks, version: plans.version };
}

/** Resolve only explicit, unique world references. A missing viewpoint stays visible. */
function SceneMetadata({ workspace, card }: { workspace: ProjectWorkspace; card: Card }) {
  const entries = useMemo(
    () =>
      new Map(
        ownedSceneReferences(workspace.world_entries, workspace.project_id).map((item) => [
          item.id,
          item.name,
        ]),
      ),
    [workspace.world_entries, workspace.project_id],
  );
  const { plan } = card;
  const year = sceneYear(
    plan,
    ownedSceneReferences(workspace.timeline_events, workspace.project_id),
  );
  const details = [
    plan.status,
    plan.pov && 'POV · ' + (entries.get(plan.pov) ?? 'Missing entry'),
    plan.location && (entries.get(plan.location) ?? 'Missing location'),
    year !== null ? 'Year ' + year : plan.event ? 'Unresolved event' : '',
  ];
  return details.some(Boolean) ? <p>{details.filter(Boolean).join(' · ')}</p> : null;
}

/** A stale async response can never replace the current draft or a different project's context. */
function SavedSummary({
  workspace,
  tab,
  position,
  onOpenPlan,
  onOpenTask,
}: Props & { tab: OpenDocumentTab }) {
  const [snapshot, setSnapshot] = useState<Awaited<ReturnType<typeof loadSceneSummary>> | null>();
  const [limit, setLimit] = useState(5);
  // The parent keys this read by owner, tab lifetime and saved version. Cursor movement
  // and shell rerenders must not schedule more I/O or rehash the manuscript.
  const [owner] = useState(() => ({ workspace, tab }));
  useEffect(() => {
    let live = true;
    void loadSceneSummary(owner.workspace, owner.tab, () => live)
      .then((value) => {
        if (live) setSnapshot(value);
      })
      .catch(() => {
        if (live) setSnapshot(null);
      });
    return () => {
      live = false;
    };
  }, [owner]);
  const at = sourceOffset(tab.content, position);
  const index = snapshot ? containingScene(snapshot.ranges, at) : -1;
  const scene = snapshot?.byIndex.get(index);
  const tasks = useMemo(() => {
    if (!scene || !snapshot) return [];
    // A single track can occur in thousands of beats. Resolve each task group once,
    // only for the visible scene, rather than multiplying tasks by all saved links.
    const groups = new Set<string>();
    for (const { track, beat } of scene.links) {
      groups.add(JSON.stringify([track.story_id, track.id, beat.id]));
      groups.add(JSON.stringify([track.story_id, track.id, null]));
    }
    const items = new Map(scene.tasks.map((item) => [item.id, item]));
    for (const group of groups) {
      for (const item of snapshot.planningTasks.get(group) ?? []) items.set(item.id, item);
    }
    return Array.from(items.values());
  }, [scene, snapshot]);
  if (snapshot === undefined) return <p role="status">Checking saved scene…</p>;
  if (!snapshot)
    return (
      <p role="alert">
        The saved chapter or plan changed, or some sources are unavailable. Refresh before using
        these links.
      </p>
    );
  if (index === -1) return <p>Move the cursor inside a scene.</p>;
  if (!scene) return <p>This scene is ambiguous or detached. Check its links in Storyboard.</p>;
  const { card, links } = scene;
  const unresolved = new Set(
    links
      .filter(({ track }) => track.kind === 'thread' && ['open', 'partial'].includes(track.state))
      .map(({ track }) => track.id),
  );
  return (
    <>
      <strong>Saved scene · {card.label || 'Scene ' + (index + 1)}</strong>
      <SceneMetadata workspace={workspace} card={card} />
      {scene.notes && <p className="planning-synopsis">{scene.notes}</p>}
      {!card.scene_id && <p>No stable scene link. Assign one in Storyboard.</p>}
      <p>
        {links.length} linked {links.length === 1 ? 'beat' : 'beats'} · {unresolved.size} unresolved{' '}
        {unresolved.size === 1 ? 'thread' : 'threads'}
      </p>
      {links.slice(0, limit).map(({ track, beat }) => (
        <button
          type="button"
          key={beat.id}
          onClick={() =>
            onOpenPlan({
              ...rememberScene(workspace, 'studio', card.story_id, card, {
                trackId: track.id,
                beatId: beat.id,
              }),
              version: snapshot.version,
            })
          }
        >
          {track.title} · {beat.title}{' '}
          <small>
            {kinds[track.kind]} · {states[track.state]}
            {beat.role && ' · ' + beat.role}
          </small>
        </button>
      ))}
      <p>
        {tasks.length} open revision {tasks.length === 1 ? 'task' : 'tasks'}
      </p>
      {tasks.slice(0, limit).map((item) => (
        <button type="button" key={item.id} onClick={() => onOpenTask(item.id, item.story_id)}>
          {item.title}
        </button>
      ))}
      {Math.max(links.length, tasks.length) > limit && (
        <button type="button" onClick={() => setLimit(limit + 10)}>
          Show more
        </button>
      )}
      <button
        type="button"
        onClick={() => onOpenPlan(rememberScene(workspace, 'board', card.story_id, card))}
      >
        Open in Storyboard
      </button>
    </>
  );
}

/** Collapsing the author control discards its private results and cancels pending publication. */
export function PlanningContext(props: Props) {
  const { workspace, tab } = props;
  const [expanded, setExpanded] = useState(false);
  const [revision, reload] = useState(0);
  if (!tab || tab.kind !== 'manuscript' || !tab.storyId || !tab.documentId) return null;
  const key = JSON.stringify([
    workspace.project_id,
    workspace.root_path,
    workspace.resolved_root,
    tab.id,
    tab.storyId,
    tab.documentId,
    tab.undoLifetime,
    tab.reloadEpoch,
    tab.diskVersion,
    revision,
  ]);
  return (
    <details className="author-scene-context" onToggle={(e) => setExpanded(e.currentTarget.open)}>
      <summary>Scene planning</summary>
      {expanded && (
        <div>
          {tab.dirty ||
          tab.saving ||
          tab.pendingClose ||
          !tab.diskVersion ||
          tab.content !== tab.savedContent ? (
            <p>Unsaved or changing chapter. Save it to verify scene links.</p>
          ) : (
            <>
              <SavedSummary key={key} {...props} tab={tab} />
              <button type="button" onClick={() => reload((n) => n + 1)}>
                Refresh saved scene
              </button>
            </>
          )}
        </div>
      )}
    </details>
  );
}
