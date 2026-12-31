/**
 * Wraps Tauri command calls for Create world entries. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type { WorldLibraryGuard } from './library-guard';

import type { CreateWorldEntryInput, CreateWorldEntryResult } from './create-world-entries.types';

/**
 * Performs the create World Entry operation used by the Create world entries workflow.
 */
export function createWorldEntry(
  projectPath: string,
  input: CreateWorldEntryInput,
  guard: WorldLibraryGuard,
): Promise<CreateWorldEntryResult> {
  return invokeCommand<CreateWorldEntryResult>('create_world_entry', {
    guard,
    request: {
      project_path: projectPath,
      category_id: input.categoryId,
      name: input.name,
      status: input.status,
      summary: input.summary,
    },
  });
}
