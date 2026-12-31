/**
 * Owns client-side state transitions for Context budget awareness. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import type { ContextAssemblyPlan } from '../ai/context-assembly-from-worldbuilding.types';
import type { PinContextCandidate } from './pin-context-entries.types';
import type {
  ContextBudgetAwarenessResult,
  ContextBudgetDocument,
  ContextBudgetSummary,
} from './context-budget-awareness.types';

/**
 * Stores the DEFAULT CONTEXT TOKEN LIMIT value used by the Context budget awareness workflow.
 */
export const DEFAULT_CONTEXT_TOKEN_LIMIT = 32768;

/**
 * Performs the build Context Budget Awareness operation used by the Context budget awareness
 * workflow.
 */
export function buildContextBudgetAwareness(
  activeDocument: ContextBudgetDocument | null | undefined,
  contextCandidates: PinContextCandidate[],
  contextLimit = DEFAULT_CONTEXT_TOKEN_LIMIT,
  workflow = 'assistant_chat',
): ContextBudgetAwarenessResult {
  let estimatedInputTokens = activeDocument ? estimateContextTokens(activeDocument.content) : 0;
  const included = contextCandidates.map((candidate) => {
    estimatedInputTokens += estimateContextTokens(candidate.content);
    return {
      item_type: candidate.item_type,
      id: candidate.id,
      title: candidate.title,
      content: candidate.content,
      reason: candidate.reason,
      priority: candidate.priority,
    };
  });
  const contextPlan: ContextAssemblyPlan = {
    id: `context_budget_${activeDocument?.documentId ?? 'none'}_${workflow}`,
    workflow,
    included,
    excluded: [],
    truncated: [],
    estimated_input_tokens: estimatedInputTokens,
    limit: contextLimit,
  };
  const { summary, warnings } = summarizeBudget(
    estimatedInputTokens,
    contextLimit,
    included.length,
    !!activeDocument,
  );

  return {
    summary: {
      ...summary,
      included_count: included.length,
      excluded_count: 0,
      truncated_count: 0,
      estimated_input_tokens: estimatedInputTokens,
      limit: contextLimit,
      usage_ratio: contextLimit > 0 ? estimatedInputTokens / contextLimit : 1,
    },
    context_plan: contextPlan,
    warnings,
  };
}

/**
 * Performs the estimate Context Tokens operation used by the Context budget awareness
 * workflow.
 */
export function estimateContextTokens(content: string): number {
  return Math.floor(content.length / 4) + 1;
}

/**
 * Performs the context Budget Percent operation used by the Context budget awareness workflow.
 */
export function contextBudgetPercent(summary: ContextBudgetSummary | null | undefined): number {
  if (!summary || summary.limit <= 0) return 0;
  return Math.max(0, Math.min(100, Math.round(summary.usage_ratio * 100)));
}

/**
 * Performs the summarize Budget operation used by the Context budget awareness workflow.
 */
function summarizeBudget(
  estimatedInputTokens: number,
  contextLimit: number,
  includedCount: number,
  hasActiveDocument: boolean,
): {
  summary: Omit<
    ContextBudgetSummary,
    | 'included_count'
    | 'excluded_count'
    | 'truncated_count'
    | 'estimated_input_tokens'
    | 'limit'
    | 'usage_ratio'
  >;
  warnings: string[];
} {
  const warnings: string[] = [];
  if (!hasActiveDocument) warnings.push('Open a document to estimate active manuscript context.');
  if (includedCount === 0) warnings.push('No extra context entries are selected.');
  if (estimatedInputTokens > contextLimit) {
    warnings.push('Check the request preview to see which excerpts fit.');
    return {
      summary: {
        severity: 'over_limit',
        message: 'The source estimate exceeds the configured window.',
      },
      warnings,
    };
  }
  if (estimatedInputTokens * 100 >= contextLimit * 80) {
    return {
      summary: {
        severity: 'warning',
        message: 'The source estimate is close to the window. Review the request before sending.',
      },
      warnings,
    };
  }
  return {
    summary: {
      severity: 'ok',
      message: 'Rough source size only. Review the request for approved excerpts and instructions.',
    },
    warnings,
  };
}
