/**
 * Wraps Tauri command calls for Edit manuscript text. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type { ProjectDocumentContent } from '../workspace/projectWorkspace.types';

import type {
  EditManuscriptTextInput,
  EditManuscriptTextResult,
} from './edit-manuscript-text.types';

/**
 * Describes the Edit Manuscript Text Response shape used by the Edit manuscript text workflow.
 */
interface EditManuscriptTextResponse {
  active_document: ProjectDocumentContent;
}

/** Calls the backend command that performs the save manuscript text workflow. */
export async function saveManuscriptText(
  projectPath: string,
  input: EditManuscriptTextInput,
): Promise<EditManuscriptTextResult> {
  const response = await invokeCommand<EditManuscriptTextResponse>('edit_manuscript_text', {
    request: {
      project_path: projectPath,
      story_id: input.storyId,
      document_id: input.documentId,
      title: input.title ?? null,
      content: input.content,
      revision_source: input.revisionSource ?? null,
      revision_summary: input.revisionSummary ?? null,
    },
  });

  return {
    activeDocument: response.active_document,
  };
}
