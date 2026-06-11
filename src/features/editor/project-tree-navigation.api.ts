/**
 * Wraps Tauri command calls for Project tree navigation. Keeping backend invocations here
 * makes payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';

/**
 * Performs the get Project Tree Navigation operation used by the Project tree navigation
 * workflow.
 */
export function getProjectTreeNavigation(projectPath: string) {
  return invokeCommand('project_tree_navigation', {
    request: { project_path: projectPath },
  });
}
