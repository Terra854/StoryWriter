/**
 * Wraps Tauri command calls for Multiple document tabs. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';

/**
 * Describes the Open Document Tab Command Input shape used by the Multiple document tabs
 * workflow.
 */
export interface OpenDocumentTabCommandInput {
  projectPath: string;
  storyId: string;
  documentId: string;
}

/**
 * Performs the open Document Tab operation used by the Multiple document tabs workflow.
 */
export function openDocumentTab(input: OpenDocumentTabCommandInput) {
  return invokeCommand('open_document_tab', {
    request: {
      project_path: input.projectPath,
      story_id: input.storyId,
      document_id: input.documentId,
    },
  });
}
