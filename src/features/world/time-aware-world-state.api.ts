/**
 * Wraps Tauri command calls for Time aware world state. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';

import type { TimeAwareWorldState } from './time-aware-world-state.types';

/**
 * Performs the get Time Aware World State operation used by the Time aware world state
 * workflow.
 */
export function getTimeAwareWorldState(
  projectPath: string,
  entryId: string,
  year: number,
): Promise<TimeAwareWorldState> {
  return invokeCommand<TimeAwareWorldState>('time_aware_world_state', {
    request: {
      project_path: projectPath,
      entry_id: entryId,
      year,
    },
  });
}
