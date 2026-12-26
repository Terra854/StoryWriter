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
  diskVersion?: string | null;
  revisionSource?: string | null;
  revisionSummary?: string | null;
}

/**
 * Performs the save All Documents operation used by the Save and save all workflow.
 */
export function saveAllDocuments(projectPath: string, documents: SaveAllDocumentInput[]) {
  return invokeCommand('save_all_documents', {
    ...(documents.some((doc) => doc.diskVersion || doc.revisionSource || doc.revisionSummary)
      ? {
          guards: documents.map((doc) => ({
            expected_disk_version: doc.diskVersion ?? null,
            revision_source: doc.revisionSource ?? null,
            revision_summary: doc.revisionSummary ?? null,
          })),
        }
      : {}),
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
