/**
 * Wraps Tauri command calls for Context assembly from worldbuilding. Keeping backend
 * invocations here makes payload changes visible and keeps React components free of command
 * names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type {
  ContextAssemblyInput,
  ContextAssemblyResponse,
} from './context-assembly-from-worldbuilding.types';

/**
 * Performs the assemble Context From Worldbuilding operation used by the Context assembly from
 * worldbuilding workflow.
 */
export function assembleContextFromWorldbuilding(
  projectPath: string,
  input: ContextAssemblyInput,
): Promise<ContextAssemblyResponse> {
  return invokeCommand<ContextAssemblyResponse>('assemble_context_from_worldbuilding', {
    request: {
      project_path: projectPath,
      workflow: input.workflow ?? null,
      story_id: input.storyId ?? null,
      document_id: input.documentId ?? null,
      question: input.question ?? null,
      loaded_document: input.loadedDocument
        ? {
            story_id: input.loadedDocument.storyId,
            document_id: input.loadedDocument.documentId,
            title: input.loadedDocument.title,
            content: input.loadedDocument.content,
            word_count: input.loadedDocument.wordCount,
            scene_count: input.loadedDocument.sceneCount,
          }
        : null,
      loaded_context_documents: (input.loadedContextDocuments ?? []).map((document) => ({
        story_id: document.storyId,
        document_id: document.documentId,
        title: document.title,
        content: document.content,
        word_count: document.wordCount,
        scene_count: document.sceneCount,
      })),
      context_documents: (input.contextDocuments ?? []).map((document) => ({
        story_id: document.storyId,
        document_id: document.documentId,
        source: document.source ?? null,
        reason: document.reason ?? null,
        priority: document.priority ?? null,
      })),
      context_limit: input.contextLimit ?? null,
    },
  });
}
