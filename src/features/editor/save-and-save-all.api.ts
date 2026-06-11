/**
 * Wraps Tauri command calls for Save and save all. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';

/**
 * Describes the Save All Document Input shape used by the Save and save all workflow.
 */
export interface SaveAllDocumentInput {
  storyId: string;
  documentId: string;
  title: string;
  content: string;
}

/**
 * Performs the save All Documents operation used by the Save and save all workflow.
 */
export function saveAllDocuments(projectPath: string, documents: SaveAllDocumentInput[]) {
  return invokeCommand('save_all_documents', {
    request: {
      project_path: projectPath,
      documents: documents.map((document) => ({
        story_id: document.storyId,
        document_id: document.documentId,
        title: document.title,
        content: document.content,
      })),
    },
  });
}
