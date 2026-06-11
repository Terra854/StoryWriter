/**
 * Wraps Tauri command calls for Context budget awareness. Keeping backend invocations here
 * makes payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type {
  ContextBudgetAwarenessInput,
  ContextBudgetAwarenessResult,
} from './context-budget-awareness.types';

/**
 * Performs the summarize Context Budget operation used by the Context budget awareness
 * workflow.
 */
export function summarizeContextBudget(
  projectPath: string,
  input: ContextBudgetAwarenessInput,
): Promise<ContextBudgetAwarenessResult> {
  return invokeCommand<ContextBudgetAwarenessResult>('summarize_context_budget', {
    request: {
      project_path: projectPath,
      workflow: input.workflow ?? null,
      active_document: input.activeDocument
        ? {
            story_id: input.activeDocument.storyId,
            document_id: input.activeDocument.documentId,
            title: input.activeDocument.title,
            content: input.activeDocument.content,
          }
        : null,
      context_candidates: input.contextCandidates,
      context_limit: input.contextLimit ?? null,
    },
  });
}
