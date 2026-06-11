/**
 * Defines TypeScript contracts for Context budget awareness. These shapes mirror backend
 * responses, project files, or shared UI state used by the context code.
 */
import type { PinContextCandidate } from './pin-context-entries.types';
import type { ContextAssemblyPlan } from '../ai/context-assembly-from-worldbuilding.types';

/**
 * Describes the Context Budget Document shape used by the Context budget awareness workflow.
 */
export interface ContextBudgetDocument {
  storyId: string;
  documentId: string;
  title: string;
  content: string;
}

/**
 * Describes the Context Budget Awareness Input shape used by the Context budget awareness
 * workflow.
 */
export interface ContextBudgetAwarenessInput {
  workflow?: string | null;
  activeDocument?: ContextBudgetDocument | null;
  contextCandidates: PinContextCandidate[];
  contextLimit?: number | null;
}

/**
 * Describes the Context Budget Summary shape used by the Context budget awareness workflow.
 */
export interface ContextBudgetSummary {
  included_count: number;
  excluded_count: number;
  truncated_count: number;
  estimated_input_tokens: number;
  limit: number;
  usage_ratio: number;
  severity: 'ok' | 'warning' | 'over_limit' | string;
  message: string;
}

/**
 * Describes the Context Budget Awareness Result shape used by the Context budget awareness
 * workflow.
 */
export interface ContextBudgetAwarenessResult {
  summary: ContextBudgetSummary;
  context_plan: ContextAssemblyPlan;
  warnings: string[];
}
