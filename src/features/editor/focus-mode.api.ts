/**
 * Wraps Tauri command calls for Focus mode. Keeping backend invocations here makes payload
 * changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type { FocusModeState } from './focus-mode.types';

/**
 * Describes the Focus Mode Status Request shape used by the Focus mode workflow.
 */
export interface FocusModeStatusRequest {
  projectOpen: boolean;
  activeDocument: boolean;
  enabled: boolean;
  sidebarVisible: boolean;
  contextVisible: boolean;
  contextRevealMode: boolean;
}

/**
 * Performs the focus Mode Status operation used by the Focus mode workflow.
 */
export function focusModeStatus(request: FocusModeStatusRequest): Promise<FocusModeState> {
  return invokeCommand<FocusModeState>('focus_mode_status', { request });
}
