/**
 * Wraps Tauri command calls for Delete stories. Keeping backend invocations here makes payload
 * changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';

/**
 * Describes the Delete Story Response shape used by the Delete stories workflow.
 */
interface DeleteStoryResponse {
  workspace: ProjectWorkspace;
}

/** Calls the backend command that performs the delete story workflow. */
export async function deleteStory(projectPath: string, storyId: string): Promise<ProjectWorkspace> {
  const response = await invokeCommand<DeleteStoryResponse>('delete_story', {
    request: {
      project_path: projectPath,
      story_id: storyId,
    },
  });

  return response.workspace;
}
