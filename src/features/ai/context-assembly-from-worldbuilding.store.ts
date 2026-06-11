/**
 * Owns client-side state transitions for Context assembly from worldbuilding. Views use this
 * store so loading, selection, and dirty-state decisions remain centralized.
 */
import type {
  ContextAssemblyItem,
  ContextAssemblyPlan,
} from './context-assembly-from-worldbuilding.types';

/**
 * Names the Context Selection State contract so related code can share one typed shape.
 */
export type ContextSelectionState = 'included' | 'truncated' | 'excluded';

/**
 * Describes the Context Selection Row shape used by the Context assembly from worldbuilding
 * workflow.
 */
export interface ContextSelectionRow {
  state: ContextSelectionState;
  item: ContextAssemblyItem;
}

/**
 * Performs the context Assembly Can Run operation used by the Context assembly from
 * worldbuilding workflow.
 */
export function contextAssemblyCanRun(
  projectPath: string | null | undefined,
  storyId: string | null | undefined,
  documentId: string | null | undefined,
): boolean {
  return !!projectPath?.trim() && !!storyId?.trim() && !!documentId?.trim();
}

/**
 * Performs the context Selection Rows operation used by the Context assembly from
 * worldbuilding workflow.
 */
export function contextSelectionRows(
  plan: ContextAssemblyPlan | null | undefined,
): ContextSelectionRow[] {
  if (!plan) return [];
  return [
    ...plan.included.map((item) => ({ state: 'included' as const, item })),
    ...plan.truncated.map((item) => ({ state: 'truncated' as const, item })),
    ...plan.excluded.map((item) => ({ state: 'excluded' as const, item })),
  ];
}

/**
 * Performs the context Plan Summary operation used by the Context assembly from worldbuilding
 * workflow.
 */
export function contextPlanSummary(plan: ContextAssemblyPlan | null | undefined): string {
  if (!plan) return 'No context plan prepared.';
  const parts = [
    `${plan.included.length} included`,
    `${plan.truncated.length} truncated`,
    `${plan.excluded.length} excluded`,
  ];
  return `${parts.join(' · ')} · ${plan.estimated_input_tokens} / ${plan.limit} tokens`;
}

/**
 * Performs the context Plan Has Selectable Context operation used by the Context assembly from
 * worldbuilding workflow.
 */
export function contextPlanHasSelectableContext(
  plan: ContextAssemblyPlan | null | undefined,
): boolean {
  return contextSelectionRows(plan).length > 0;
}
