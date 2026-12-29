/**
 * Wraps Tauri command calls for Pin context entries. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type { PinnedContextEntriesResult } from './pin-context-entries.types';
import type { WorldTabSnapshot } from '../world/edit-world-entries.types';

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
  guard: { projectId: string; resolvedRoot?: string; diskVersion: string | null },
): Promise<WorldTabSnapshot> {
  return invokeCommand<WorldTabSnapshot>('set_context_entry_pin', {
    guard: {
      expected_project_id: guard.projectId,
      expected_root: guard.resolvedRoot,
      expected_disk_version: guard.diskVersion,
    },
    request: {
      project_path: projectPath,
      entry_id: entryId,
      pinned,
    },
  });
}
