/** Own one consistent private notebook per mounted planning workspace. */
import { useCallback, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { invokeCommand } from '../../shared/api/tauriClient';
import type { ProjectWorkspace, ProjectDocumentContent } from '../workspace/projectWorkspace.types';
import { sceneRanges } from '../editor/scene-boundaries';
import type { BoardData, PlanData, Card } from './types';

export const unavailable: BoardData = {
  cards: [],
  chapters: [],
  omissions: ['The complete saved story is unavailable. Refresh planning before linking.'],
};

/** Recheck both logical and physical project identity at the desktop boundary. */
export function planningOwner(workspace: ProjectWorkspace) {
  return {
    project_path: workspace.root_path,
    project_id: workspace.project_id,
    resolved_root: workspace.resolved_root || workspace.root_path,
  };
}

interface Snapshot {
  data: PlanData;
  version: string;
}
interface View extends Snapshot {
  boards: Record<string, BoardData>;
}

/** A failed IPC read must never become a blank, writable replacement. */
function checked(snapshot: Snapshot) {
  if (
    !snapshot?.version ||
    !Array.isArray(snapshot.data?.overviews) ||
    !Array.isArray(snapshot.data?.tracks) ||
    !Array.isArray(snapshot.data?.series)
  )
    throw Error('Invalid planning data. Check the saved file before retrying.');
  return snapshot;
}

/** The native per-story budget is complemented by an aggregate window limit across series. */
export async function loadBoards(
  owner: ReturnType<typeof planningOwner>,
  stories: string[],
  active: () => boolean,
) {
  const boards: Record<string, BoardData> = Object.create(null);
  let remaining = 40000,
    bytes = 32 * 1024 * 1024;
  for (const [i, story] of stories.entries()) {
    if (!active()) break;
    if (i >= 64 || remaining <= 0 || bytes <= 0) {
      boards[story] = unavailable;
      continue;
    }
    try {
      const board = await invokeCommand<BoardData>('read_storyboard', {
        path: owner.project_path,
        project: owner.project_id,
        resolvedRoot: owner.resolved_root,
        story,
      });
      if (
        !board ||
        !Array.isArray(board.cards) ||
        !Array.isArray(board.chapters) ||
        !Array.isArray(board.omissions) ||
        board.cards.some((c) => c.story_id !== story)
      )
        throw Error('Invalid board');
      remaining -= board.cards.length;
      bytes -= new globalThis.TextEncoder().encode(JSON.stringify(board)).length;
      boards[story] = remaining < 0 || bytes < 0 ? unavailable : board;
    } catch {
      boards[story] = unavailable;
    }
  }
  return boards;
}

/** A single synchronous reservation prevents rapid clicks and stale responses from racing saves. */
export function usePlanning(workspace: ProjectWorkspace, first: string) {
  const { root_path, project_id, resolved_root } = workspace;
  const owner = useMemo(
    () => ({ project_path: root_path, project_id, resolved_root: resolved_root || root_path }),
    [root_path, project_id, resolved_root],
  );
  const catalog = JSON.stringify(workspace.stories.map((s) => s.id));
  const [view, setView] = useState<View | null>(null),
    [error, setError] = useState(''),
    [busy, setBusy] = useState(true);
  const current = useRef<View | null>(null),
    epoch = useRef(0),
    writing = useRef(false);
  const refresh = useCallback(() => {
    if (writing.current) return;
    const rev = ++epoch.current;
    const active = () => epoch.current === rev;
    setBusy(true);
    setError('');
    const read = async () => {
      const stories: string[] = JSON.parse(catalog);
      if (new Set(stories).size !== stories.length)
        throw Error('Duplicate story identities. Repair them before using planning.');
      const snapshot = checked(await invokeCommand<Snapshot>('read_planning', { owner }));
      const boards = await loadBoards(
        owner,
        stories.sort((a, b) => Number(b === first) - Number(a === first)),
        active,
      );
      if (active()) {
        current.current = { ...snapshot, boards };
        setView(current.current);
      }
    };
    void read()
      .catch((reason) => {
        if (active()) {
          current.current = null;
          setView(null);
          setError(String(reason));
        }
      })
      .finally(() => {
        if (active()) setBusy(false);
      });
  }, [catalog, owner, first]);
  useLayoutEffect(() => {
    refresh();
    const invalidate = () => {
      epoch.current += 1;
    };
    return () => {
      invalidate();
      current.current = null;
    };
  }, [refresh]);
  const save = useCallback(
    async (data: PlanData) => {
      if (!view || view !== current.current || busy || writing.current) return false;
      const rev = epoch.current;
      writing.current = true;
      setBusy(true);
      setError('');
      try {
        const next = checked(
          await invokeCommand<Snapshot>('save_planning', {
            request: { owner, version: view.version, data },
          }),
        );
        if (epoch.current !== rev) return false;
        current.current = { ...next, boards: view.boards };
        setView(current.current);
        return true;
      } catch (reason) {
        if (epoch.current === rev) setError(String(reason));
        return false;
      } finally {
        writing.current = false;
        if (epoch.current === rev) setBusy(false);
      }
    },
    [busy, view, owner],
  );
  return { view, error, busy, save, refresh };
}

/** A card is a navigation hint. Re-read the exact chapter and validate the raw span before jumping. */
export async function readCard(workspace: ProjectWorkspace, card: Card) {
  const { story_id: story, chapter_id: id, index } = card;
  if (index === null || card.state !== 'written') throw Error('Choose an attached written scene.');
  const doc = await invokeCommand<ProjectDocumentContent>('read_craft_chapter', {
    path: workspace.root_path,
    project: workspace.project_id,
    resolvedRoot: workspace.resolved_root,
    story,
    id,
  });
  if (
    !doc ||
    doc.story_id !== story ||
    doc.document_id !== id ||
    !doc.disk_version ||
    doc.disk_version !== card.version
  )
    throw Error('The chapter changed. Refresh the storyboard.');
  const range = sceneRanges(doc.content)[index];
  if (!range || range.start !== card.start || range.end !== card.end)
    throw Error('The scene moved. Refresh the storyboard.');
  return { body: doc.content, start: range.start, end: range.end };
}
