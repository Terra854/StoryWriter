/**
 * Defines TypeScript contracts for Context selection transparency. These shapes mirror backend
 * responses, project files, or shared UI state used by the ai code.
 */
import type { ContextAssemblyPlan } from './context-assembly-from-worldbuilding.types';

/**
 * Describes the Context Selection Transparency Input shape used by the Context selection
 * transparency workflow.
 */
export interface ContextSelectionTransparencyInput {
  contextPlan: ContextAssemblyPlan;
}

/**
 * Describes the Context Selection Transparency Response shape used by the Context selection
 * transparency workflow.
 */
export interface ContextSelectionTransparencyResponse {
  summary: string;
  included_count: number;
  truncated_count: number;
  excluded_count: number;
  context_plan: ContextAssemblyPlan;
}
