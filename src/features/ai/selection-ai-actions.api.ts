/**
 * Wraps Tauri command calls for Selection ai actions. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeReviewed } from './ai-operation';
import type {
  SelectionAiActionInput,
  SelectionAiActionResponse,
  SelectionAiWorkflow,
} from './selection-ai-actions.types';

/**
 * Performs the rewrite Selection operation used by the Selection ai actions workflow.
 */
export function rewriteSelection(
  projectPath: string,
  input: Omit<SelectionAiActionInput, 'workflow'>,
): Promise<SelectionAiActionResponse> {
  return invokeSelectionCommand('rewrite_selection', projectPath, {
    ...input,
    workflow: 'rewrite',
  });
}

/** Request a single reviewed insertion without replacing either neighboring passage. */
export function continueFromCursor(projectPath: string, input: SelectionAiActionInput) {
  return invokeSelectionCommand('continue_from_cursor', projectPath, {
    ...input,
    workflow: 'continue',
  });
}

/**
 * Performs the expand Selection operation used by the Selection ai actions workflow.
 */
export function expandSelection(
  projectPath: string,
  input: Omit<SelectionAiActionInput, 'workflow'>,
): Promise<SelectionAiActionResponse> {
  return invokeSelectionCommand('expand_selection', projectPath, {
    ...input,
    workflow: 'expand',
  });
}

/**
 * Performs the condense Selection operation used by the Selection ai actions workflow.
 */
export function condenseSelection(
  projectPath: string,
  input: Omit<SelectionAiActionInput, 'workflow'>,
): Promise<SelectionAiActionResponse> {
  return invokeSelectionCommand('condense_selection', projectPath, {
    ...input,
    workflow: 'condense',
  });
}

/**
 * Performs the invoke Selection Command operation used by the Selection ai actions workflow.
 */
function invokeSelectionCommand(
  command: string,
  projectPath: string,
  input: SelectionAiActionInput & { workflow: SelectionAiWorkflow },
): Promise<SelectionAiActionResponse> {
  return invokeReviewed<SelectionAiActionResponse>(input.aiOperation, input.workflow, command, {
    request: {
      project_path: projectPath,
      story_id: input.storyId,
      document_id: input.documentId,
      workflow: input.workflow,
      instruction: input.instruction ?? null,
      ...(input.workflow === 'continue'
        ? { max_words: input.maxWords ?? 120, include_following: input.includeFollowing ?? false }
        : {}),
      selection: {
        start: input.selection.start,
        end: input.selection.end,
        text: input.selection.text,
      },
      model_response: input.modelResponse ?? null,
      model_responses: input.modelResponses ?? [],
      loaded_document: {
        story_id: input.loadedDocument.storyId,
        document_id: input.loadedDocument.documentId,
        title: input.loadedDocument.title,
        content: input.loadedDocument.content,
        word_count: input.loadedDocument.wordCount,
        scene_count: input.loadedDocument.sceneCount,
      },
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
    },
  });
}
