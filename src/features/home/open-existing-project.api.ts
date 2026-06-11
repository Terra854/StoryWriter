/**
 * Wraps Tauri command calls for Open existing project. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type { Project } from '../../store';

/**
 * Performs the open Existing Project operation used by the Open existing project workflow.
 */
export function openExistingProject(rootPath: string): Promise<Project> {
  return invokeCommand<Project>('open_project', { path: rootPath });
}
