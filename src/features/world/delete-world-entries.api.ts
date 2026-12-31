/**
 * Wraps Tauri command calls for Delete world entries. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type { WorldLibraryGuard } from './library-guard';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';

/**
 * Describes the Delete World Entry Response shape used by the Delete world entries workflow.
 */
interface DeleteWorldEntryResponse {
  workspace: ProjectWorkspace;
}

/** Calls the backend command that performs the delete world entry workflow. */
export async function deleteWorldEntry(
  projectPath: string,
  entryId: string,
  guard: WorldLibraryGuard,
): Promise<ProjectWorkspace> {
  const response = await invokeCommand<DeleteWorldEntryResponse>('delete_world_entry', {
    guard,
    request: {
      project_path: projectPath,
      entry_id: entryId,
    },
  });

  return response.workspace;
}
