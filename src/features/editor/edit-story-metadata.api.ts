/**
 * Wraps Tauri command calls for Edit story metadata. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type { ProjectWorkspace, WorkspaceStory } from '../workspace/projectWorkspace.types';

import type { EditStoryMetadataInput, EditStoryMetadataResult } from './edit-story-metadata.types';

/**
 * Describes the Update Story Metadata Response shape used by the Edit story metadata workflow.
 */
interface UpdateStoryMetadataResponse {
  story: WorkspaceStory;
  workspace: ProjectWorkspace;
}

/** Calls the backend command that performs the update story metadata workflow. */
export async function updateStoryMetadata(
  projectPath: string,
  input: EditStoryMetadataInput,
): Promise<EditStoryMetadataResult> {
  const response = await invokeCommand<UpdateStoryMetadataResponse>('update_story_metadata', {
    request: {
      project_path: projectPath,
      story_id: input.storyId,
      name: input.name,
      kind: input.kind,
      status: input.status,
      logline: input.logline,
      timeline_anchor: input.timelineAnchor,
    },
  });

  return {
    story: response.story,
    workspace: response.workspace,
  };
}
