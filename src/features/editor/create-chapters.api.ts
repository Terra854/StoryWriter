/**
 * Wraps Tauri command calls for Create chapters. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type {
  ProjectDocumentContent,
  ProjectWorkspace,
  WorkspaceDocument,
} from '../workspace/projectWorkspace.types';

import type { CreateChapterInput, CreateChapterResult } from './create-chapters.types';

/**
 * Describes the Create Chapter Response shape used by the Create chapters workflow.
 */
interface CreateChapterResponse {
  document: WorkspaceDocument;
  workspace: ProjectWorkspace;
  active_document: ProjectDocumentContent;
}

/** Calls the backend command that performs the create chapter workflow. */
export async function createChapter(
  projectPath: string,
  input: CreateChapterInput,
): Promise<CreateChapterResult> {
  const response = await invokeCommand<CreateChapterResponse>('create_chapter', {
    request: {
      project_path: projectPath,
      story_id: input.storyId,
      title: input.title,
      kind: input.kind,
      status: input.status,
    },
  });

  return {
    document: response.document,
    workspace: response.workspace,
    activeDocument: response.active_document,
  };
}
