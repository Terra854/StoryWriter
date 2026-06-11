/**
 * Wraps Tauri command calls for Create a project. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type { Project } from '../../store';

/**
 * Performs the create Project From Home operation used by the Create a project workflow.
 */
export function createProjectFromHome(name: string, parentPath: string): Promise<Project> {
  return invokeCommand<Project>('create_project', { name, path: parentPath });
}
