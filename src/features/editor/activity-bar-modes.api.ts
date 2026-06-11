/**
 * Wraps Tauri command calls for Activity bar modes. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';

/**
 * Performs the get Activity Bar Modes operation used by the Activity bar modes workflow.
 */
export function getActivityBarModes(projectPath: string | null) {
  return invokeCommand('activity_bar_modes', {
    request: { project_path: projectPath },
  });
}
