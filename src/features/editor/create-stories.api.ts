/**
 * Wraps Tauri command calls for Create stories. Keeping backend invocations here makes payload
 * changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type {
  ProjectDocumentContent,
  ProjectWorkspace,
  WorkspaceStory,
} from '../workspace/projectWorkspace.types';

import type { CreateStoryInput, CreateStoryResult } from './create-stories.types';

/**
 * Describes the Create Story Response shape used by the Create stories workflow.
 */
interface CreateStoryResponse {
  story: WorkspaceStory;
  workspace: ProjectWorkspace;
  active_document: ProjectDocumentContent;
}

/** Calls the backend command that performs the create story workflow. */
export async function createStory(
  projectPath: string,
  input: CreateStoryInput,
): Promise<CreateStoryResult> {
  const response = await invokeCommand<CreateStoryResponse>('create_story', {
    request: {
      project_path: projectPath,
      name: input.name,
      kind: input.kind,
      status: input.status,
      timeline_anchor: input.timelineAnchor,
      logline: input.logline,
    },
  });

  return {
    story: response.story,
    workspace: response.workspace,
    activeDocument: response.active_document,
  };
}
