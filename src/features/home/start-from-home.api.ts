/**
 * Wraps Tauri command calls for Start from home. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';

import type {
  ManageRecentProjectsRequest,
  ManageRecentProjectsResponse,
  RemoveRecentProjectResponse,
  StartFromHomeRecentProject,
} from './start-from-home.types';

/**
 * Performs the list Recent Projects operation used by the Start from home workflow.
 */
export function listRecentProjects(): Promise<StartFromHomeRecentProject[]> {
  return invokeCommand<StartFromHomeRecentProject[]>('list_recent_projects');
}

/**
 * Performs the manage Recent Projects operation used by the Start from home workflow.
 */
export function manageRecentProjects(
  request: ManageRecentProjectsRequest = { include_missing: true },
): Promise<ManageRecentProjectsResponse> {
  return invokeCommand<ManageRecentProjectsResponse>('manage_recent_projects', { request });
}

/**
 * Performs the remove Recent Project operation used by the Start from home workflow.
 */
export function removeRecentProject(rootPath: string): Promise<StartFromHomeRecentProject[]> {
  return invokeCommand<RemoveRecentProjectResponse>('remove_recent_project_entry', {
    request: { root_path: rootPath },
  }).then((response) => response.recent_projects);
}
