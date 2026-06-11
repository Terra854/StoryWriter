/**
 * Wraps Tauri command calls for Context selection transparency. Keeping backend invocations
 * here makes payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type {
  ContextSelectionTransparencyInput,
  ContextSelectionTransparencyResponse,
} from './context-selection-transparency.types';

/**
 * Performs the summarize Context Selection operation used by the Context selection
 * transparency workflow.
 */
export function summarizeContextSelection(
  input: ContextSelectionTransparencyInput,
): Promise<ContextSelectionTransparencyResponse> {
  return invokeCommand<ContextSelectionTransparencyResponse>('summarize_context_selection', {
    request: {
      context_plan: input.contextPlan,
    },
  });
}
