/**
 * Wraps Tauri command calls for Delete documents. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';

/**
 * Describes the Delete Document Response shape used by the Delete documents workflow.
 */
interface DeleteDocumentResponse {
  workspace: ProjectWorkspace;
}

/** Calls the backend command that performs the delete document workflow. */
export async function deleteDocument(
  projectPath: string,
  storyId: string,
  documentId: string,
): Promise<ProjectWorkspace> {
  const response = await invokeCommand<DeleteDocumentResponse>('delete_document', {
    request: {
      project_path: projectPath,
      story_id: storyId,
      document_id: documentId,
    },
  });

  return response.workspace;
}
