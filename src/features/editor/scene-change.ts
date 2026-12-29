/** Desktop changes carry exact reviewed disk versions, including for background chapters. */
import type { OpenDocumentTab } from './multiple-document-tabs.types';
import type { ProjectWorkspace, ProjectDocumentContent } from '../workspace/projectWorkspace.types';
import { invokeCommand } from '../../shared/api/tauriClient';
import type { SceneRecord } from './scene-plan';

/** Renderer intent never includes trusted replacement files. */
export interface SceneRequest {
  project: string;
  /** Physical folder shown when the project opened. Older workspaces must be reopened. */
  resolvedRoot?: string;
  story: string;
  guards: { id: string; version: string }[];
  action: Record<string, unknown>;
}
/** Both sides of an edit are visible before applying it. */
export interface ScenePreview {
  token: string;
  changes: {
    title: string;
    id: string;
    before: string;
    after: string;
    previous: SceneRecord[] | null;
    records: SceneRecord[];
  }[];
}
/** Applying a group returns disk-backed snapshots, never a projection of a draft. */
export interface SceneResult {
  documents: ProjectDocumentContent[];
  workspace: ProjectWorkspace;
}

/** Check both before preview and once more in the root immediately before publication. */
export function checkSceneTabs(request: SceneRequest, tabs: OpenDocumentTab[]) {
  for (const { id, version } of request.guards) {
    const tab = tabs.find((t) => t.storyId === request.story && t.documentId === id);
    if (!tab) continue;
    if (tab.dirty || tab.saving || tab.pendingClose)
      throw Error('Save or resolve changes in ' + tab.title + ' before reorganizing scenes.');
    if (tab.diskVersion !== version)
      throw Error(
        'The open version of ' +
          tab.title +
          ' differs from disk. Resolve the conflict and refresh.',
      );
  }
}

/** Use the same command for dry run and commit, distinguished by the reviewed token. */
export function reviewScene(path: string, request: SceneRequest) {
  return invokeCommand<ScenePreview>('review_scene_change', { path, request, token: null });
}

/** Commit only after the shell has rechecked all affected tabs. */
export function applyScene(path: string, request: SceneRequest, token: string) {
  return invokeCommand<SceneResult>('review_scene_change', { path, request, token });
}
