/** Session-only planning navigation. No plan text, draft, scene caption or task body is retained. */
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import type { OpenDocumentTab } from '../editor/multiple-document-tabs.types';
import type { ReviewItem } from '../review/library';
import type { BoardData, Card, PlanData } from './types';

/** Optional surface-specific position. Store the filter identity, never the user's search text. */
export interface PlanningPosition {
  trackId?: string;
  beatId?: string;
  axis?: 0 | 1;
  filter?: string;
}

/** A saved card position remains meaningful only in its exact chapter snapshot. */
export interface PlanningTarget extends PlanningPosition {
  owner: string;
  storyId: string;
  section: 'studio' | 'board' | 'insights';
  version?: string;
  scene?: Pick<
    Card,
    'story_id' | 'chapter_id' | 'scene_id' | 'version' | 'index' | 'start' | 'end'
  >;
}

/** A restored copy may share a manifest ID while having a different physical project root. */
export function planOwner(workspace: ProjectWorkspace) {
  return JSON.stringify([workspace.project_id, workspace.root_path, workspace.resolved_root]);
}

/** Record the source workspace, which may differ from the destination book of a linked scene. */
export function rememberScene(
  workspace: ProjectWorkspace,
  section: PlanningTarget['section'],
  storyId: string,
  card: Card,
  position: PlanningPosition = {},
): PlanningTarget {
  const { story_id, chapter_id, scene_id, version, index, start, end } = card;
  return {
    owner: planOwner(workspace),
    section,
    storyId,
    ...position,
    scene: { story_id, chapter_id, scene_id, version, index, start, end },
  };
}

/** Planning tasks contain an exact opaque pair. Legacy captions and malformed keys are not IDs. */
export function taskTarget(workspace: ProjectWorkspace, item: ReviewItem): PlanningTarget | null {
  if (item.kind !== 'task' || item.origin !== 'planning' || !item.origin_key) return null;
  try {
    const key: unknown = JSON.parse(item.origin_key);
    if (
      !Array.isArray(key) ||
      key.length !== 2 ||
      typeof key[0] !== 'string' ||
      !key[0] ||
      (key[1] !== null && (typeof key[1] !== 'string' || !key[1])) ||
      JSON.stringify(key) !== item.origin_key
    )
      return null;
    return {
      owner: planOwner(workspace),
      storyId: item.story_id,
      section: 'studio',
      trackId: key[0],
      beatId: key[1] ?? undefined,
    };
  } catch {
    return null;
  }
}

/** An invalid bookmark supplies no focus hint. Revalidate after loading the current project,
 * including the scene's physical owner, saved version and any open draft that supersedes it. */
export function resolveTarget(
  target: PlanningTarget,
  workspace: ProjectWorkspace,
  view: { data: PlanData; version: string; boards: Record<string, BoardData> },
  tabs: OpenDocumentTab[],
) {
  if (
    target.owner !== planOwner(workspace) ||
    workspace.stories.filter(
      (s) => s.id === target.storyId && s.project_id === workspace.project_id,
    ).length !== 1 ||
    (target.version !== undefined && target.version !== view.version)
  )
    return null;
  const track = view.data.tracks.find((t) => t.id === target.trackId);
  if (
    target.trackId &&
    (!track ||
      (track.story_id !== target.storyId &&
        (!target.scene || !track.story_ids.includes(target.storyId))))
  )
    return null;
  const beat = track?.beats.find((b) => b.id === target.beatId);
  if (target.beatId && !beat) return null;
  const scene = target.scene;
  if (!scene) return { target, card: undefined };
  if (!beat && target.storyId !== scene.story_id) return null;
  if (
    beat &&
    !beat.scenes.some((s) => s.story_id === scene.story_id && s.scene_id === scene.scene_id)
  )
    return null;
  const board = view.boards[scene.story_id];
  if (
    !board ||
    board.omissions.length ||
    !scene.version ||
    scene.index === null ||
    scene.start == null ||
    scene.end == null ||
    board.chapters.filter((c) => c.id === scene.chapter_id && c.version === scene.version)
      .length !== 1
  )
    return null;
  const matches = board.cards.filter(
    (c) =>
      c.story_id === scene.story_id &&
      (scene.scene_id !== null
        ? c.scene_id === scene.scene_id
        : c.chapter_id === scene.chapter_id && c.index === scene.index),
  );
  const card = matches[0];
  if (
    matches.length !== 1 ||
    card.state !== 'written' ||
    card.chapter_id !== scene.chapter_id ||
    card.scene_id !== scene.scene_id ||
    card.version !== scene.version ||
    card.index !== scene.index ||
    card.start !== scene.start ||
    card.end !== scene.end
  )
    return null;
  if (
    tabs.some(
      (t) =>
        t.kind === 'manuscript' &&
        t.storyId === scene.story_id &&
        t.documentId === scene.chapter_id &&
        (t.diskVersion !== scene.version ||
          t.saving ||
          t.dirty ||
          t.pendingClose ||
          t.content !== t.savedContent),
    )
  )
    return null;
  return { target, card };
}
