/** Resolve scene policy from a clean chapter version only. No private planning text enters a request. */
import { useEffect, useMemo, useState } from 'react';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import type { OpenDocumentTab } from './multiple-document-tabs.types';
import { invokeCommand } from '../../shared/api/tauriClient';
import type { ScenePolicy } from '../search/story-memory.types';
import { sceneRanges, sourceOffset, type SceneRange } from './scene-boundaries';
import { validOrder } from '../world/chronology';
import { ownedSceneReferences, sceneOrder, sceneYear, type SceneDate } from './scene-time';

/** Local aid for the review and search controls. Only the approved policy goes over the wire. */
export interface SceneSuggestion {
  policy: ScenePolicy | null;
  label: string;
  mixed: boolean;
  selectionInside?: boolean;
  viewpoint?: string;
}
type Choice = SceneDate & { index: number; pov?: string | null };
type Cursor = { offset?: number; selectionStart?: number; selectionEnd?: number };

/** A mixed or partially dated chapter must never adopt one year for all its text. */
export function suggestScene(
  choices: Choice[],
  text: string,
  cursor: Cursor,
  workspace: ProjectWorkspace,
  spans = sceneRanges(text),
): SceneSuggestion | undefined {
  if (!choices.length) return;
  const from = sourceOffset(text, cursor.selectionStart ?? cursor.offset ?? 0);
  const to = sourceOffset(text, cursor.selectionEnd ?? cursor.offset ?? 0);
  const index = spans.findIndex((s) => from >= s.start && from <= s.end);
  const selected = choices.find((c) => c.index === index);
  const events = ownedSceneReferences(workspace.timeline_events, workspace.project_id);
  const cutoff = selected ? sceneYear(selected, events) : null;
  const order = selected ? sceneOrder(selected, events) : null;
  const viewpoint = ownedSceneReferences(workspace.world_entries, workspace.project_id).find(
    (e) => e.id === selected?.pov,
  );
  const pov = viewpoint?.id ?? null;
  const mixed =
    choices.length !== spans.length ||
    choices.some(
      (c) =>
        sceneYear(c, events) !== cutoff ||
        sceneOrder(c, events) !== order ||
        (c.pov ?? null) !== pov,
    );
  return {
    policy:
      cutoff === null || !validOrder(order) || (selected?.pov && !viewpoint)
        ? null
        : {
            mode: 'scene',
            cutoff,
            ...(order == null ? {} : { cutoff_order: order }),
            viewpoint_id: pov,
          },
    label: index < 0 ? 'Between scenes' : 'Scene ' + (index + 1),
    mixed,
    viewpoint: viewpoint?.name,
    selectionInside: index >= 0 && from < to && to <= spans[index].end,
  };
}

/** Invalidate immediately on a tab change, including a stale async result for the same filename. */
export function useSceneDefaults(
  workspace: ProjectWorkspace | null,
  tab: OpenDocumentTab | null,
  cursor: Cursor,
  spans?: SceneRange[],
) {
  const path = workspace?.root_path,
    project = workspace?.project_id,
    resolvedRoot = workspace?.resolved_root,
    story = tab?.storyId,
    id = tab?.documentId,
    version = tab?.diskVersion;
  const key = JSON.stringify([path, project, resolvedRoot, story, id, version]);
  const [state, set] = useState<{ key: string; choices: Choice[] }>();
  useEffect(() => {
    if (story === 'world-entry' || !path || !project || !story || !id || !version) return;
    let live = true;
    void invokeCommand<Choice[]>('read_scene_defaults', {
      path,
      project,
      resolvedRoot,
      story,
      id,
      version,
    })
      .then((choices) => {
        if (live && Array.isArray(choices)) set({ key, choices });
      })
      .catch(() => {
        if (live) set(undefined);
      });
    return () => {
      live = false;
    };
  }, [key, path, project, resolvedRoot, story, id, version]);
  return useMemo(() => {
    if (!workspace || !tab || state?.key !== key || !state.choices.length) return;
    if (tab.dirty) return { policy: null, label: 'Unsaved chapter', mixed: true };
    return suggestScene(state.choices, tab.content, cursor, workspace, spans);
  }, [workspace, tab, state, key, cursor, spans]);
}
