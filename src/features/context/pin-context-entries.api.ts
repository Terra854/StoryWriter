/**
 * Wraps Tauri command calls for Pin context entries. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type {
  PinnedContextEntriesResult,
  SetContextEntryPinResult,
} from './pin-context-entries.types';

/**
 * Performs the list Pinned Context Entries operation used by the Pin context entries workflow.
 */
export function listPinnedContextEntries(projectPath: string): Promise<PinnedContextEntriesResult> {
  return invokeCommand<PinnedContextEntriesResult>('list_pinned_context_entries', {
    request: {
      project_path: projectPath,
    },
  });
}

/**
 * Performs the set Context Entry Pin operation used by the Pin context entries workflow.
 */
export function setContextEntryPin(
  projectPath: string,
  entryId: string,
  pinned: boolean,
): Promise<SetContextEntryPinResult> {
  return invokeCommand<SetContextEntryPinResult>('set_context_entry_pin', {
    request: {
      project_path: projectPath,
      entry_id: entryId,
      pinned,
    },
  });
}
